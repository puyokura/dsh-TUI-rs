import { Buffer } from 'node:buffer'
import { loadSessionWasm } from '../utils/session-wasm.js'

interface UsageWasmExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory
  alloc(size: number): number
  dealloc(ptr: number, size: number): void
  estimate_tokens_fraction(ptr: number, units: number): number
}

export function estimateTokensFractionRust(text: string): number | undefined {
  const exports = loadSessionWasm<UsageWasmExports>()
  if (exports === undefined || typeof exports.estimate_tokens_fraction !== 'function') return undefined
  const bytes = Buffer.from(text, 'utf16le')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    }
    const value = exports.estimate_tokens_fraction(ptr, text.length)
    return Number.isFinite(value) && value >= 0 ? value : undefined
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}
