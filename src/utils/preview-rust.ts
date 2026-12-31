import { Buffer } from 'node:buffer'
import { loadSessionWasm } from './session-wasm.js'

interface PreviewPrefixWasmExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory
  alloc(size: number): number
  dealloc(ptr: number, size: number): void
  preview_flat_prefix_utf16(ptr: number, units: number, limit: number): number
  preview_flat_capped_utf16(ptr: number, units: number, limit: number): number
  preview_indented_utf8(ptr: number, len: number, limit: number): number
  preview_indented_utf16(ptr: number, units: number, limit: number): number
  result_ptr(): number
}

const decoder = new TextDecoder('utf-8', { ignoreBOM: true })

function hasLoneSurrogate(text: string): boolean {
  return !text.isWellFormed()
}

function previewPrefix(text: string, limit: number): string | undefined {
  if (hasLoneSurrogate(text)) return undefined
  const exports = loadSessionWasm<PreviewPrefixWasmExports>()
  if (exports === undefined || typeof exports.preview_flat_prefix_utf16 !== 'function') return undefined
  const bytes = Buffer.from(text, 'utf16le')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    }
    const length = exports.preview_flat_prefix_utf16(ptr, text.length, limit)
    if (length < 0 || length % 2 !== 0) return undefined
    const pointer = exports.result_ptr()
    if (pointer + length > exports.memory.buffer.byteLength) return undefined
    return Buffer.from(exports.memory.buffer, pointer, length).toString('utf16le')
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}

/** Collapse/trim JS whitespace but stop once the output exceeds `limit`
 *  UTF-16 units, preserving the exact value a full collapse would have. */
export function previewFlatPrefixRust(text: string, limit: number): string | undefined {
  if (!Number.isFinite(limit) || limit < 0) return undefined
  return previewPrefix(text, limit)
}

/** Collapse/trim JS whitespace across the whole text without a length cap. */
export function foldWhitespaceRust(text: string): string | undefined {
  return previewPrefix(text, Number.POSITIVE_INFINITY)
}

/** Collapsed/trimmed preview clipped to `limit` UTF-16 units with an
 *  ellipsis when longer; avoids the post-WASM Buffer copy in callers. */
export function previewFlatCappedRust(text: string, limit: number): string | undefined {
  if (!Number.isFinite(limit) || limit < 0) return undefined
  if (hasLoneSurrogate(text)) return undefined
  const exports = loadSessionWasm<PreviewPrefixWasmExports>()
  if (exports === undefined || typeof exports.preview_flat_capped_utf16 !== 'function') return undefined
  const bytes = Buffer.from(text, 'utf16le')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    }
    const length = exports.preview_flat_capped_utf16(ptr, text.length, limit)
    if (length < 0 || length % 2 !== 0) return undefined
    const pointer = exports.result_ptr()
    if (pointer + length > exports.memory.buffer.byteLength) return undefined
    return Buffer.from(exports.memory.buffer, pointer, length).toString('utf16le')
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}

/** One indented report row over UTF-8: collapse CR/LF runs, trim trailing
 *  JS whitespace, keep leading indentation, cap to `limit` UTF-16 units. */
export function previewIndentedRust(text: string, limit: number): string | undefined {
  if (!Number.isInteger(limit) || limit < 0) return undefined
  if (hasLoneSurrogate(text)) return undefined
  const exports = loadSessionWasm<PreviewPrefixWasmExports>()
  if (exports === undefined || typeof exports.preview_indented_utf8 !== 'function') return undefined
  const bytes = Buffer.from(text, 'utf8')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    }
    const length = exports.preview_indented_utf8(ptr, bytes.byteLength, limit)
    if (length < 0) return undefined
    const pointer = exports.result_ptr()
    if (pointer + length > exports.memory.buffer.byteLength) return undefined
    return decoder.decode(new Uint8Array(exports.memory.buffer, pointer, length))
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}

/** UTF-16LE indented preview for large non-ASCII rows. */
export function previewIndentedUtf16Rust(text: string, limit: number): string | undefined {
  if (!Number.isInteger(limit) || limit < 0) return undefined
  if (hasLoneSurrogate(text)) return undefined
  const exports = loadSessionWasm<PreviewPrefixWasmExports>()
  if (exports === undefined || typeof exports.preview_indented_utf16 !== 'function') return undefined
  const bytes = Buffer.from(text, 'utf16le')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    }
    const length = exports.preview_indented_utf16(ptr, text.length, limit)
    if (length < 0 || length % 2 !== 0) return undefined
    const pointer = exports.result_ptr()
    if (pointer + length > exports.memory.buffer.byteLength) return undefined
    return Buffer.from(exports.memory.buffer, pointer, length).toString('utf16le')
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}
