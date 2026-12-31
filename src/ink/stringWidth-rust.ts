/**
 * Optional Rust/WebAssembly accelerator for the simple (non-segmentation)
 * display-width path of src/ink/stringWidth.ts (rust/crates/dsh-tui-width).
 * Input is passed as UTF-16 code units so lone surrogates keep their JS
 * semantics. Returns undefined when the wasm module is unavailable or when
 * the text contains a segmentation trigger, in which case the caller keeps
 * the TS grapheme-segmentation path.
 */
import { Buffer } from 'node:buffer'
import { existsSync, readFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

interface WidthWasmExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory
  alloc(size: number): number
  dealloc(ptr: number, size: number): void
  string_width_simple(ptr: number, units: number, start: number): number
  truncate_to_width_simple(ptr: number, units: number, maxWidth: number): number
  truncate_plain(ptr: number, units: number, columns: number, position: number): number
  truncate_end_safe_utf16(ptr: number, units: number, maxWidth: number): number
  truncate_start_safe_utf16(ptr: number, units: number, maxWidth: number): number
  truncate_middle_safe_utf16(ptr: number, units: number, maxWidth: number): number
  wrap_width_safe_utf16(ptr: number, units: number, width: number): number
  wrap_path_width_safe_utf16(ptr: number, units: number, width: number): number
  truncate_relative_safe_utf16(ptr: number, units: number, maxCells: number): number
  result_ptr(): number
  code_point_simple_width(cp: number): number
  string_width_full(ptr: number, len: number): number
  truncate_to_width_full(ptr: number, len: number, maxWidth: number): number
}

type LoaderState =
  | { readonly kind: 'unchecked' }
  | { readonly kind: 'ready'; readonly exports: WidthWasmExports }
  | { readonly kind: 'unavailable' }

let state: LoaderState = { kind: 'unchecked' }

function hasLoneSurrogate(text: string): boolean {
  return !text.isWellFormed()
}

function findWasm(): string | undefined {
  if (process.env.DSH_TUI_WIDTH_RUST === '0') return undefined
  const env = process.env.DSH_TUI_WIDTH_WASM
  if (env !== undefined && env !== '' && existsSync(env)) return env
  const candidates: string[] = []
  const relative = 'rust/target/wasm32-unknown-unknown/release/dsh_tui_width.wasm'
  candidates.push(join(process.cwd(), relative))
  try {
    let dir = dirname(fileURLToPath(import.meta.url))
    for (let depth = 0; depth < 8; depth += 1) {
      candidates.push(join(dir, relative))
      candidates.push(join(dir, 'rust', 'wasm', 'dsh_tui_width.wasm'))
      const parent = dirname(dir)
      if (parent === dir) break
      dir = parent
    }
  } catch {
    // import.meta.url is unavailable in an unusual loader; cwd candidate remains.
  }
  for (const candidate of candidates) {
    if (existsSync(candidate)) return candidate
  }
  return undefined
}

function load(): WidthWasmExports | undefined {
  if (state.kind !== 'unchecked') {
    return state.kind === 'ready' ? state.exports : undefined
  }
  const path = findWasm()
  if (path === undefined) {
    state = { kind: 'unavailable' }
    return undefined
  }
  try {
    const module = new WebAssembly.Module(readFileSync(path))
    const instance = new WebAssembly.Instance(module, {})
    const exports = instance.exports as WidthWasmExports
    if (
      typeof exports.alloc !== 'function' ||
      typeof exports.dealloc !== 'function' ||
      typeof exports.string_width_simple !== 'function' ||
      exports.memory === undefined
    ) {
      state = { kind: 'unavailable' }
      return undefined
    }
    state = { kind: 'ready', exports }
    return exports
  } catch {
    state = { kind: 'unavailable' }
    return undefined
  }
}

export function widthRustAvailable(): boolean {
  return load() !== undefined
}

export function truncateToWidthSimpleRust(str: string, maxWidth: number): number | undefined {
  const exports = load()
  if (exports === undefined || typeof exports.truncate_to_width_simple !== 'function') return undefined
  const units = str.length
  if (units === 0 || maxWidth < 0) return 0
  if (!Number.isFinite(maxWidth)) return undefined
  if (maxWidth === Number.POSITIVE_INFINITY || maxWidth > units * 2 + 1) return undefined
  const bytes = Buffer.from(str, 'utf16le')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    const kept = exports.truncate_to_width_simple(ptr, units, maxWidth)
    return kept < 0 ? undefined : kept
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}

export function truncatePlainRust(
  text: string,
  columns: number,
  position: 'start' | 'middle' | 'end',
): string | undefined {
  if (!Number.isInteger(columns) || !Number.isFinite(columns)) return undefined
  const exports = load()
  if (exports === undefined || typeof exports.truncate_plain !== 'function') return undefined
  const units = text.length
  if (units === 0) return undefined
  const bytes = Buffer.from(text, 'utf16le')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    const code = position === 'start' ? 1 : position === 'middle' ? 2 : 0
    const length = exports.truncate_plain(ptr, units, columns, code)
    if (length < 0) return undefined
    if (length === 0) return ''
    const pointer = exports.result_ptr()
    const result = new Uint8Array(exports.memory.buffer, pointer, length)
    return Buffer.from(result).toString('utf16le')
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}

function callSafeTruncate(
  kind: 'end' | 'start' | 'middle' | 'relative',
  text: string,
  maxWidth: number,
): string | undefined {
  if (!Number.isFinite(maxWidth) || maxWidth <= 0) return undefined
  if (text.length === 0) return text
  const exports = load()
  if (exports === undefined) return undefined
  let invoke: (ptr: number, units: number, limit: number) => number
  if (kind === 'end') {
    if (typeof exports.truncate_end_safe_utf16 !== 'function') return undefined
    invoke = (ptr, units, limit) => exports.truncate_end_safe_utf16(ptr, units, limit)
  } else if (kind === 'start') {
    if (typeof exports.truncate_start_safe_utf16 !== 'function') return undefined
    invoke = (ptr, units, limit) => exports.truncate_start_safe_utf16(ptr, units, limit)
  } else if (kind === 'middle') {
    if (typeof exports.truncate_middle_safe_utf16 !== 'function') return undefined
    invoke = (ptr, units, limit) => exports.truncate_middle_safe_utf16(ptr, units, limit)
  } else {
    if (typeof exports.truncate_relative_safe_utf16 !== 'function') return undefined
    invoke = (ptr, units, limit) => exports.truncate_relative_safe_utf16(ptr, units, limit)
  }
  const units = text.length
  const bytes = Buffer.from(text, 'utf16le')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    }
    const length = invoke(ptr, units, maxWidth)
    if (length === -2) return text
    if (length < 0 || length % 2 !== 0) return undefined
    if (length === 0) return ''
    const pointer = exports.result_ptr()
    if (pointer + length > exports.memory.buffer.byteLength) return undefined
    return Buffer.from(new Uint8Array(exports.memory.buffer, pointer, length)).toString('utf16le')
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}

export function truncateEndSafeRust(text: string, maxWidth: number): string | undefined {
  return callSafeTruncate('end', text, maxWidth)
}

export function truncateStartSafeRust(text: string, maxWidth: number): string | undefined {
  return callSafeTruncate('start', text, maxWidth)
}

export function truncateMiddleSafeRust(text: string, maxWidth: number): string | undefined {
  return callSafeTruncate('middle', text, maxWidth)
}

export function truncateRelativeSafeRust(text: string, maxCells: number): string | undefined {
  return callSafeTruncate('relative', text, maxCells)
}

function decodeWireLines(raw: Buffer): string[] | undefined {
  const lines: string[] = []
  let offset = 0
  while (offset < raw.byteLength) {
    if (offset + 4 > raw.byteLength) return undefined
    const lineUnits = raw.readUInt32LE(offset)
    offset += 4
    const lineBytes = lineUnits * 2
    if (offset + lineBytes > raw.byteLength) return undefined
    lines.push(raw.subarray(offset, offset + lineBytes).toString('utf16le'))
    offset += lineBytes
  }
  return lines
}

function callWrapWire(
  kind: 'wrap' | 'path',
  text: string,
  width: number,
): string[] | undefined {
  if (!Number.isFinite(width) || width <= 0) return undefined
  const exports = load()
  if (exports === undefined) return undefined
  let invoke: (ptr: number, units: number, limit: number) => number
  if (kind === 'wrap') {
    if (typeof exports.wrap_width_safe_utf16 !== 'function') return undefined
    invoke = (ptr, units, limit) => exports.wrap_width_safe_utf16(ptr, units, limit)
  } else {
    if (typeof exports.wrap_path_width_safe_utf16 !== 'function') return undefined
    invoke = (ptr, units, limit) => exports.wrap_path_width_safe_utf16(ptr, units, limit)
  }
  const units = text.length
  const bytes = Buffer.from(text, 'utf16le')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    }
    const length = invoke(ptr, units, width)
    if (length < 0) return undefined
    const pointer = exports.result_ptr()
    if (pointer + length > exports.memory.buffer.byteLength) return undefined
    const raw = Buffer.from(new Uint8Array(exports.memory.buffer, pointer, length))
    return decodeWireLines(raw)
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}

export function wrapWidthSafeRust(text: string, width: number): string[] | undefined {
  return callWrapWire('wrap', text, width)
}

export function wrapPathWidthSafeRust(text: string, width: number): string[] | undefined {
  return callWrapWire('path', text, width)
}

export function stringWidthSimpleRust(str: string, start: number): number | undefined {
  const exports = load()
  if (exports === undefined) return undefined
  const units = str.length
  if (start >= units) return 0
  const bytes = Buffer.from(str, 'utf16le')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    const width = exports.string_width_simple(ptr, units, start)
    return width < 0 ? undefined : width
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}

export function stringWidthFullRust(str: string): number | undefined {
  if (hasLoneSurrogate(str)) return undefined
  const exports = load()
  if (exports === undefined || typeof exports.string_width_full !== 'function') return undefined
  if (str.length === 0) return 0
  const bytes = Buffer.from(str, 'utf8')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    const width = exports.string_width_full(ptr, bytes.byteLength)
    return width < 0 ? undefined : width
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}

export function truncateToWidthFullRust(str: string, maxWidth: number): number | undefined {
  if (hasLoneSurrogate(str)) return undefined
  if (!Number.isFinite(maxWidth) || maxWidth < 0) return undefined
  const exports = load()
  if (exports === undefined || typeof exports.truncate_to_width_full !== 'function') return undefined
  if (str.length === 0) return 0
  const bytes = Buffer.from(str, 'utf8')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    const kept = exports.truncate_to_width_full(ptr, bytes.byteLength, Math.floor(maxWidth))
    return kept < 0 ? undefined : kept
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}
