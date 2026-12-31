import { Buffer } from 'node:buffer'
import { loadSessionWasm } from '../utils/session-wasm.js'

interface ActivityWasmExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory
  alloc(size: number): number
  dealloc(ptr: number, size: number): void
  activity_output_tail_lines(ptr: number, len: number, maxLines: number): number
  activity_file_tail_lines(ptr: number, len: number, maxLines: number): number
  activity_output_tail_lines_utf16(ptr: number, units: number, maxLines: number): number
  activity_file_tail_lines_utf16(ptr: number, units: number, maxLines: number): number
  activity_commit_lines(ptr: number, len: number, maxEvents: number, maxChars: number): number
  activity_commit_lines_utf16(ptr: number, units: number, maxEvents: number, maxChars: number): number
  activity_stream_split(ptr: number, len: number, maxLines: number, maxChars: number): number
  activity_stream_split_utf16(ptr: number, units: number, maxLines: number, maxChars: number): number
  result_ptr(): number
}

export interface ActivityStreamSplit {
  readonly hasNewline: boolean
  readonly first: string
  readonly totalMiddle: number
  readonly middle: readonly string[]
  readonly rest: string
}

function decodeLines(raw: Buffer, encoding: 'utf8' | 'utf16le'): string[] | undefined {
  if (raw.byteLength < 4) return undefined
  const count = raw.readUInt32LE(0)
  let offset = 4
  if (count > (raw.byteLength - offset) / 4) return undefined
  const lines: string[] = []
  for (let index = 0; index < count; index += 1) {
    if (offset + 4 > raw.byteLength) return undefined
    const size = raw.readUInt32LE(offset)
    offset += 4
    if (offset + size > raw.byteLength || (encoding === 'utf16le' && size % 2 !== 0)) return undefined
    lines.push(raw.toString(encoding, offset, offset + size))
    offset += size
  }
  return offset === raw.byteLength ? lines : undefined
}

function callLines(
  exports: ActivityWasmExports,
  invoke: (exports: ActivityWasmExports, ptr: number, len: number, maxLines: number) => number,
  text: string,
  maxLines: number,
  encoding: 'utf8' | 'utf16le',
): string[] | undefined {
  if (exports === undefined || typeof invoke !== 'function') return undefined
  if (typeof text !== 'string' || !text.isWellFormed()) return undefined
  const bytes = encoding === 'utf16le' ? Buffer.from(text, 'utf16le') : Buffer.from(text, 'utf8')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    }
    const length = invoke(exports, ptr, encoding === 'utf16le' ? text.length : bytes.byteLength, maxLines)
    if (length < 4) return undefined
    const pointer = exports.result_ptr()
    if (pointer + length > exports.memory.buffer.byteLength) return undefined
    return decodeLines(Buffer.from(exports.memory.buffer, pointer, length), encoding)
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}

export function activityOutputTailLinesRust(text: string, maxLines: number): string[] | undefined {
  const exports = loadSessionWasm<ActivityWasmExports>()
  if (exports === undefined || typeof exports.memory !== 'object') return undefined
  const utf16 = Buffer.byteLength(text, 'utf8') > text.length
    && typeof exports.activity_output_tail_lines_utf16 === 'function'
  const invoke = utf16 ? exports.activity_output_tail_lines_utf16 : exports.activity_output_tail_lines
  if (typeof invoke !== 'function') return undefined
  return callLines(
    exports,
    (exp, ptr, len, max) => invoke.call(exp, ptr, len, max),
    text,
    maxLines,
    utf16 ? 'utf16le' : 'utf8',
  )
}

export function activityFileTailLinesRust(text: string, maxLines: number): string[] | undefined {
  const exports = loadSessionWasm<ActivityWasmExports>()
  if (exports === undefined || typeof exports.memory !== 'object') return undefined
  const utf16 = Buffer.byteLength(text, 'utf8') > text.length
    && typeof exports.activity_file_tail_lines_utf16 === 'function'
  const invoke = utf16 ? exports.activity_file_tail_lines_utf16 : exports.activity_file_tail_lines
  if (typeof invoke !== 'function') return undefined
  return callLines(
    exports,
    (exp, ptr, len, max) => invoke.call(exp, ptr, len, max),
    text,
    maxLines,
    utf16 ? 'utf16le' : 'utf8',
  )
}

export function activityCommitLinesRust(
  text: string,
  maxEvents: number,
  maxChars: number,
): string[] | undefined {
  if (typeof text !== 'string' || !text.isWellFormed()) return undefined
  if (!Number.isInteger(maxEvents) || maxEvents <= 0) return undefined
  if (!Number.isInteger(maxChars) || maxChars <= 0) return undefined
  const exports = loadSessionWasm<ActivityWasmExports>()
  if (exports === undefined || typeof exports.memory !== 'object') return undefined
  const utf16 = Buffer.byteLength(text, 'utf8') > text.length
    && typeof exports.activity_commit_lines_utf16 === 'function'
  const invoke = utf16 ? exports.activity_commit_lines_utf16 : exports.activity_commit_lines
  if (typeof invoke !== 'function') return undefined
  const bytes = utf16 ? Buffer.from(text, 'utf16le') : Buffer.from(text, 'utf8')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    }
    const length = invoke.call(
      exports,
      ptr,
      utf16 ? text.length : bytes.byteLength,
      maxEvents,
      maxChars,
    )
    if (length < 4) return undefined
    const pointer = exports.result_ptr()
    if (pointer + length > exports.memory.buffer.byteLength) return undefined
    return decodeLines(Buffer.from(exports.memory.buffer, pointer, length), utf16 ? 'utf16le' : 'utf8')
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}

export function activityStreamSplitRust(
  text: string,
  maxLines: number,
  maxChars: number,
): ActivityStreamSplit | undefined {
  if (typeof text !== 'string' || !text.isWellFormed()) return undefined
  if (!Number.isInteger(maxLines) || maxLines <= 0) return undefined
  if (!Number.isInteger(maxChars) || maxChars <= 0) return undefined
  const exports = loadSessionWasm<ActivityWasmExports>()
  if (
    exports === undefined
    || typeof exports.memory !== 'object'
  ) {
    return undefined
  }
  const utf16 = Buffer.byteLength(text, 'utf8') > text.length
    && typeof exports.activity_stream_split_utf16 === 'function'
  const invoke = utf16 ? exports.activity_stream_split_utf16 : exports.activity_stream_split
  if (typeof invoke !== 'function') return undefined
  const bytes = utf16 ? Buffer.from(text, 'utf16le') : Buffer.from(text, 'utf8')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    }
    const length = invoke.call(
      exports,
      ptr,
      utf16 ? text.length : bytes.byteLength,
      maxLines,
      maxChars,
    )
    if (length < 17) return undefined
    const pointer = exports.result_ptr()
    if (pointer + length > exports.memory.buffer.byteLength) return undefined
    const raw = Buffer.from(exports.memory.buffer, pointer, length)
    let offset = 0
    const readU32 = (): number => {
      if (offset + 4 > raw.byteLength) throw new RangeError('truncated stream split')
      const value = raw.readUInt32LE(offset)
      offset += 4
      return value
    }
    const readString = (): string => {
      const size = readU32()
      if (offset + size > raw.byteLength || (utf16 && size % 2 !== 0)) {
        throw new RangeError('truncated stream line')
      }
      const value = raw.toString(utf16 ? 'utf16le' : 'utf8', offset, offset + size)
      offset += size
      return value
    }
    try {
      const flag = raw.readUInt8(0)
      offset = 1
      if (flag > 1) return undefined
      const first = readString()
      const totalMiddle = readU32()
      const count = readU32()
      if (count > maxLines || count > totalMiddle || count > (raw.byteLength - offset) / 4) {
        return undefined
      }
      const middle: string[] = []
      for (let index = 0; index < count; index += 1) middle.push(readString())
      const rest = readString()
      if (offset !== raw.byteLength) return undefined
      return { hasNewline: flag === 1, first, totalMiddle, middle, rest }
    } catch {
      return undefined
    }
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}
