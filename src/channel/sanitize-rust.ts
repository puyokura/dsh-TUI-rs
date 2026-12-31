import { Buffer } from 'node:buffer'
import { loadSessionWasm } from '../utils/session-wasm.js'

interface SanitizeWasmExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory
  alloc(size: number): number
  dealloc(ptr: number, size: number): void
  sanitize_clean_render(ptr: number, len: number, maxCells: number): number
  sanitize_clean_render_summary(ptr: number, len: number, maxCells: number): number
  sanitize_clean_block(ptr: number, len: number, maxCells: number): number
  sanitize_cap_cells(ptr: number, len: number, maxCells: number): number
  sanitize_command_report(ptr: number, len: number, prefixTruncated: number): number
  sanitize_highlighted_snippet(rawPtr: number, rawLen: number, rangesPtr: number, rangesLen: number): number
  sanitize_clip_highlighted_snippet(rawPtr: number, rawLen: number, rangesPtr: number, rangesLen: number, maxCells: number): number
  result_ptr(): number
}

const decoder = new TextDecoder('utf-8', { ignoreBOM: true })

function hasLoneSurrogate(text: string): boolean {
  return !text.isWellFormed()
}

function load(): SanitizeWasmExports | undefined {
  const exports = loadSessionWasm<SanitizeWasmExports>()
  if (exports === undefined || typeof exports.memory !== 'object') return undefined
  return exports
}

function callText(
  invoke: (exports: SanitizeWasmExports, ptr: number, len: number) => number,
  text: string,
): string | undefined {
  if (hasLoneSurrogate(text)) return undefined
  const exports = load()
  if (exports === undefined) return undefined
  const bytes = Buffer.from(text, 'utf8')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    }
    const length = invoke(exports, ptr, bytes.byteLength)
    if (length < 0) return undefined
    const pointer = exports.result_ptr()
    return decoder.decode(new Uint8Array(exports.memory.buffer, pointer, length))
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}

function decodeLineTable(
  raw: Buffer,
  start: number,
): { lines: string[]; offset: number } | undefined {
  if (start + 4 > raw.byteLength) return undefined
  let offset = start
  const count = raw.readUInt32LE(offset)
  offset += 4
  if (count > (raw.byteLength - offset) / 4) return undefined
  const lines: string[] = []
  for (let index = 0; index < count; index += 1) {
    if (offset + 4 > raw.byteLength) return undefined
    const size = raw.readUInt32LE(offset)
    offset += 4
    if (offset + size > raw.byteLength) return undefined
    lines.push(raw.toString('utf8', offset, offset + size))
    offset += size
  }
  return { lines, offset }
}

function callBlockLines(
  invoke: (exports: SanitizeWasmExports, ptr: number, len: number) => number,
  text: string,
): string[] | undefined {
  if (hasLoneSurrogate(text)) return undefined
  const exports = load()
  if (exports === undefined) return undefined
  const bytes = Buffer.from(text, 'utf8')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    }
    const length = invoke(exports, ptr, bytes.byteLength)
    if (length < 4) return undefined
    const pointer = exports.result_ptr()
    if (pointer + length > exports.memory.buffer.byteLength) return undefined
    const raw = Buffer.from(exports.memory.buffer, pointer, length)
    const table = decodeLineTable(raw, 0)
    if (table === undefined || table.offset !== raw.byteLength) return undefined
    return table.lines
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}

function normalizeHighlightRanges(
  source: string,
  highlights: readonly { readonly start: number; readonly end: number }[] | null | undefined,
): [number, number][] | undefined {
  const list = highlights ?? []
  if (!Array.isArray(list)) return undefined
  const ranges: [number, number][] = []
  for (const highlight of list) {
    if (highlight === null || typeof highlight !== 'object') continue
    const rawStart = Number(highlight.start)
    const rawEnd = Number(highlight.end)
    if (!Number.isFinite(rawStart) || !Number.isFinite(rawEnd)) continue
    const startUnit = Math.max(0, Math.min(source.length, Math.trunc(rawStart)))
    const endUnit = Math.max(startUnit, Math.min(source.length, Math.trunc(rawEnd)))
    if (endUnit <= startUnit) continue
    ranges.push([startUnit, endUnit])
  }
  return ranges
}

function encodeRangeBytes(ranges: readonly [number, number][]): Buffer {
  const bytes = Buffer.allocUnsafe(4 + ranges.length * 8)
  bytes.writeUInt32LE(ranges.length, 0)
  for (let index = 0; index < ranges.length; index += 1) {
    const range = ranges[index]!
    bytes.writeUInt32LE(range[0], 4 + index * 8)
    bytes.writeUInt32LE(range[1], 8 + index * 8)
  }
  return bytes
}

export function cleanRenderTextRust(value: string, maxCells: number): string | undefined {
  const exports = load()
  if (exports === undefined || typeof exports.sanitize_clean_render !== 'function') return undefined
  return callText((exp, ptr, len) => exp.sanitize_clean_render(ptr, len, maxCells), value)
}

export function cleanRenderSummaryRust(
  value: string,
  maxCells: number,
): { readonly text: string; readonly truncated: boolean } | undefined {
  if (hasLoneSurrogate(value)) return undefined
  const exports = load()
  if (exports === undefined || typeof exports.sanitize_clean_render_summary !== 'function') return undefined
  const bytes = Buffer.from(value, 'utf8')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    }
    const length = exports.sanitize_clean_render_summary(ptr, bytes.byteLength, maxCells)
    if (length < 5) return undefined
    const pointer = exports.result_ptr()
    if (pointer + length > exports.memory.buffer.byteLength) return undefined
    const raw = Buffer.from(exports.memory.buffer, pointer, length)
    const flag = raw.readUInt8(0)
    const textSize = raw.readUInt32LE(1)
    if ((flag !== 0 && flag !== 1) || 5 + textSize !== raw.byteLength) return undefined
    return {
      text: raw.toString('utf8', 5, 5 + textSize),
      truncated: flag === 1,
    }
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}

export function cleanBlockLinesRust(value: string, maxCells: number): string[] | undefined {
  const exports = load()
  if (exports === undefined || typeof exports.sanitize_clean_block !== 'function') return undefined
  return callBlockLines((exp, ptr, len) => exp.sanitize_clean_block(ptr, len, maxCells), value)
}

export function capCellsRust(value: string, maxCells: number): string | undefined {
  const exports = load()
  if (exports === undefined || typeof exports.sanitize_cap_cells !== 'function') return undefined
  return callText((exp, ptr, len) => exp.sanitize_cap_cells(ptr, len, maxCells), value)
}

export function cleanCommandReportRust(
  value: string,
): { readonly lines: string[]; readonly truncated: boolean } | undefined {
  if (hasLoneSurrogate(value)) return undefined
  const exports = load()
  if (exports === undefined || typeof exports.sanitize_command_report !== 'function') return undefined
  let input = value
  let prefixTruncated = 0
  if (value.length > 65_538) {
    input = value.slice(0, 65_536)
    if (/[\uD800-\uDBFF]$/u.test(input)) input = input.slice(0, -1)
    prefixTruncated = 1
  }
  const bytes = Buffer.from(input, 'utf8')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    }
    const length = exports.sanitize_command_report(ptr, bytes.byteLength, prefixTruncated)
    if (length < 5) return undefined
    const pointer = exports.result_ptr()
    if (pointer + length > exports.memory.buffer.byteLength) return undefined
    const raw = Buffer.from(exports.memory.buffer, pointer, length)
    const flag = raw.readUInt8(0)
    if (flag !== 0 && flag !== 1) return undefined
    const table = decodeLineTable(raw, 1)
    if (table === undefined || table.offset !== raw.byteLength) return undefined
    return { lines: table.lines, truncated: flag === 1 }
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}


export function sanitizeHighlightedSnippetRust(
  raw: string,
  highlights: readonly { readonly start: number; readonly end: number }[] | null | undefined,
): { readonly text: string; readonly highlights: readonly { readonly start: number; readonly end: number }[] } | undefined {
  const exports = load()
  if (exports === undefined || typeof exports.sanitize_highlighted_snippet !== 'function') return undefined
  if (typeof raw !== 'string' || hasLoneSurrogate(raw)) return undefined
  const source = raw
  const ranges = normalizeHighlightRanges(source, highlights)
  if (ranges === undefined) return undefined
  const rawBytes = Buffer.from(source, 'utf8')
  const rangeBytes = encodeRangeBytes(ranges)
  const rawPtr = exports.alloc(rawBytes.byteLength)
  const rangePtr = exports.alloc(rangeBytes.byteLength)
  try {
    if (rawBytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, rawPtr, rawBytes.byteLength).set(rawBytes)
    }
    if (rangeBytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, rangePtr, rangeBytes.byteLength).set(rangeBytes)
    }
    const length = exports.sanitize_highlighted_snippet(rawPtr, rawBytes.byteLength, rangePtr, rangeBytes.byteLength)
    if (length < 8) return undefined
    const pointer = exports.result_ptr()
    if (pointer + length > exports.memory.buffer.byteLength) return undefined
    const decoded = Buffer.from(exports.memory.buffer, pointer, length)
    let offset = 0
    const readU32 = (): number => {
      if (offset + 4 > decoded.byteLength) throw new RangeError('truncated snippet result')
      const value = decoded.readUInt32LE(offset)
      offset += 4
      return value
    }
    try {
      const textSize = readU32()
      if (offset + textSize > decoded.byteLength) return undefined
      const text = decoded.toString('utf8', offset, offset + textSize)
      offset += textSize
      const count = readU32()
      if (count > (decoded.byteLength - offset) / 8) return undefined
      const resultHighlights: { start: number; end: number }[] = []
      for (let index = 0; index < count; index += 1) {
        const start = readU32()
        const end = readU32()
        resultHighlights.push({ start, end })
      }
      if (offset !== decoded.byteLength) return undefined
      return { text, highlights: resultHighlights }
    } catch {
      return undefined
    }
  } catch {
    return undefined
  } finally {
    exports.dealloc(rawPtr, rawBytes.byteLength)
    exports.dealloc(rangePtr, rangeBytes.byteLength)
  }
}

export function clipHighlightedSnippetRust(
  raw: string,
  highlights: readonly { readonly start: number; readonly end: number }[] | null | undefined,
  maxCells: number,
): { readonly segments: readonly { readonly text: string; readonly highlighted: boolean }[]; readonly width: number } | undefined {
  const exports = load()
  if (exports === undefined || typeof exports.sanitize_clip_highlighted_snippet !== 'function') return undefined
  if (typeof raw !== 'string' || hasLoneSurrogate(raw)) return undefined
  if (typeof maxCells !== 'number' || Number.isNaN(maxCells)) return undefined
  const source = raw
  const ranges = normalizeHighlightRanges(source, highlights)
  if (ranges === undefined) return undefined
  const rawBytes = Buffer.from(source, 'utf8')
  const rangeBytes = encodeRangeBytes(ranges)
  const limit = maxCells === Number.POSITIVE_INFINITY ? -1 : maxCells
  const rawPtr = exports.alloc(rawBytes.byteLength)
  const rangePtr = exports.alloc(rangeBytes.byteLength)
  try {
    if (rawBytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, rawPtr, rawBytes.byteLength).set(rawBytes)
    }
    if (rangeBytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, rangePtr, rangeBytes.byteLength).set(rangeBytes)
    }
    const length = exports.sanitize_clip_highlighted_snippet(
      rawPtr,
      rawBytes.byteLength,
      rangePtr,
      rangeBytes.byteLength,
      limit,
    )
    if (length < 12) return undefined
    const pointer = exports.result_ptr()
    if (pointer + length > exports.memory.buffer.byteLength) return undefined
    const decoded = Buffer.from(exports.memory.buffer, pointer, length)
    const width = decoded.readDoubleLE(0)
    if (!Number.isFinite(width) || width < 0) return undefined
    const count = decoded.readUInt32LE(8)
    let offset = 12
    if (count > (decoded.byteLength - offset) / 5) return undefined
    try {
      const segments: { text: string; highlighted: boolean }[] = []
      for (let index = 0; index < count; index += 1) {
        if (offset + 5 > decoded.byteLength) return undefined
        const flag = decoded.readUInt8(offset)
        if (flag !== 0 && flag !== 1) return undefined
        offset += 1
        const size = decoded.readUInt32LE(offset)
        offset += 4
        if (offset + size > decoded.byteLength) return undefined
        const text = decoded.toString('utf8', offset, offset + size)
        offset += size
        segments.push({ text, highlighted: flag === 1 })
      }
      if (offset !== decoded.byteLength) return undefined
      return { segments, width }
    } catch {
      return undefined
    }
  } catch {
    return undefined
  } finally {
    exports.dealloc(rawPtr, rawBytes.byteLength)
    exports.dealloc(rangePtr, rangeBytes.byteLength)
  }
}
