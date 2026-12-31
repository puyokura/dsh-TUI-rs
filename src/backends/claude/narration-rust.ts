import { Buffer } from 'node:buffer'
import { loadBackendSessionWasm } from '../shared/session-wasm.js'

interface NarrationWasmExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory
  alloc(size: number): number
  dealloc(ptr: number, size: number): void
  claude_narration_prefix_utf16(ptr: number, units: number, fullLine: number): number
  result_ptr(): number
}

export function narrationPrefixRust(
  prefix: string,
  fullLine: boolean,
): string | null | undefined {
  if (!prefix.isWellFormed()) return undefined
  const exports = loadBackendSessionWasm<NarrationWasmExports>()
  if (
    exports === undefined
    || typeof exports.memory !== 'object'
    || typeof exports.claude_narration_prefix_utf16 !== 'function'
  ) {
    return undefined
  }
  const bytes = Buffer.from(prefix, 'utf16le')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    }
    const length = exports.claude_narration_prefix_utf16(ptr, prefix.length, fullLine ? 1 : 0)
    if (length < 5) return undefined
    const pointer = exports.result_ptr()
    if (pointer + length > exports.memory.buffer.byteLength) return undefined
    const raw = Buffer.from(exports.memory.buffer, pointer, length)
    const status = raw.readUInt8(0)
    const textLength = raw.readUInt32LE(1)
    if (5 + textLength !== raw.byteLength || textLength % 2 !== 0) return undefined
    if (status === 0) return null
    if (status === 2) return undefined
    if (status !== 1) return undefined
    return raw.toString('utf16le', 5)
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}
