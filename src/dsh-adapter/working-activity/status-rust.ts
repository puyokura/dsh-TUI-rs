import { Buffer } from 'node:buffer'
import { loadSessionWasm } from '../../utils/session-wasm.js'

interface ActivityTextWasmExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory
  alloc(size: number): number
  dealloc(ptr: number, size: number): void
  activity_sanitize_fragment_utf16(ptr: number, units: number): number
  activity_sanitize_fragment_shorten_utf16(ptr: number, units: number, limit: number): number
  activity_extract_narration_utf16(ptr: number, units: number): number
  activity_shorten(ptr: number, len: number, limit: number): number
  activity_cut_to_width(ptr: number, len: number, max: number): number
  activity_estimate_tokens(ptr: number, len: number): number
  result_ptr(): number
}

const decoder = new TextDecoder('utf-8', { ignoreBOM: true })

function hasLoneSurrogate(text: string): boolean {
  return !text.isWellFormed()
}

function load(): ActivityTextWasmExports | undefined {
  const exports = loadSessionWasm<ActivityTextWasmExports>()
  if (exports === undefined || typeof exports.memory !== 'object') return undefined
  return exports
}

function callText(
  invoke: (exports: ActivityTextWasmExports, ptr: number, len: number) => number,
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

export function sanitizeFragmentRust(value: string): string | undefined {
  if (hasLoneSurrogate(value)) return undefined
  const exports = load()
  if (exports === undefined || typeof exports.activity_sanitize_fragment_utf16 !== 'function') return undefined
  const bytes = Buffer.from(value, 'utf16le')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    }
    const length = exports.activity_sanitize_fragment_utf16(ptr, value.length)
    if (length === -2) return value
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

export function sanitizeFragmentShortenRust(value: string, limit: number): string | undefined {
  if (hasLoneSurrogate(value)) return undefined
  const exports = load()
  if (exports === undefined || typeof exports.activity_sanitize_fragment_shorten_utf16 !== 'function') {
    return undefined
  }
  const bytes = Buffer.from(value, 'utf16le')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    }
    const length = exports.activity_sanitize_fragment_shorten_utf16(ptr, value.length, limit)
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

export function extractNarrationRust(value: string): string | undefined {
  if (hasLoneSurrogate(value)) return undefined
  const exports = load()
  if (exports === undefined || typeof exports.activity_extract_narration_utf16 !== 'function') return undefined
  const bytes = Buffer.from(value, 'utf16le')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    }
    const length = exports.activity_extract_narration_utf16(ptr, value.length)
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

export function shortenRust(value: string, limit: number): string | undefined {
  if (!Number.isFinite(limit)) return undefined
  const exports = load()
  if (exports === undefined || typeof exports.activity_shorten !== 'function') return undefined
  return callText((exp, ptr, len) => exp.activity_shorten(ptr, len, limit), value)
}

export function cutToWidthRust(text: string, max: number): string | undefined {
  if (!Number.isFinite(max)) return undefined
  const exports = load()
  if (exports === undefined || typeof exports.activity_cut_to_width !== 'function') return undefined
  return callText((exp, ptr, len) => exp.activity_cut_to_width(ptr, len, max), text)
}

export function estimateTokensRust(text: string): number | undefined {
  if (hasLoneSurrogate(text)) return undefined
  const exports = load()
  if (exports === undefined || typeof exports.activity_estimate_tokens !== 'function') return undefined
  const bytes = Buffer.from(text, 'utf8')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    }
    const value = exports.activity_estimate_tokens(ptr, bytes.byteLength)
    return Number.isFinite(value) && value >= 0 ? value : undefined
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}
