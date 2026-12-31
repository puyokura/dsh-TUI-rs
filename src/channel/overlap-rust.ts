import { Buffer } from 'node:buffer'
import { loadSessionWasm } from '../utils/session-wasm.js'

interface OverlapWasmExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory
  alloc(size: number): number
  dealloc(ptr: number, size: number): void
  text_overlap_suffix_prefix16(
    basePtr: number,
    baseUnits: number,
    deltaPtr: number,
    deltaUnits: number,
  ): number
}

/** Maximum UTF-16 suffix/prefix overlap between `base` and `delta`, capped at
 *  `maxUnits`. The caller passes only the bounded tail/head so a long row is
 *  never copied across the boundary. */
export function overlapSuffixPrefixRust(base: string, delta: string, maxUnits: number): number | undefined {
  if (!Number.isSafeInteger(maxUnits) || maxUnits <= 0) return undefined
  const exports = loadSessionWasm<OverlapWasmExports>()
  if (exports === undefined || typeof exports.text_overlap_suffix_prefix16 !== 'function') return undefined
  const baseTail = base.length > maxUnits ? base.slice(base.length - maxUnits) : base
  const deltaHead = delta.length > maxUnits ? delta.slice(0, maxUnits) : delta
  const baseBytes = Buffer.from(baseTail, 'utf16le')
  const deltaBytes = Buffer.from(deltaHead, 'utf16le')
  const basePtr = exports.alloc(baseBytes.byteLength)
  const deltaPtr = exports.alloc(deltaBytes.byteLength)
  try {
    if (baseBytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, basePtr, baseBytes.byteLength).set(baseBytes)
    }
    if (deltaBytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, deltaPtr, deltaBytes.byteLength).set(deltaBytes)
    }
    const result = exports.text_overlap_suffix_prefix16(basePtr, baseTail.length, deltaPtr, deltaHead.length)
    return result >= 0 && result <= maxUnits ? result : undefined
  } catch {
    return undefined
  } finally {
    exports.dealloc(basePtr, baseBytes.byteLength)
    exports.dealloc(deltaPtr, deltaBytes.byteLength)
  }
}
