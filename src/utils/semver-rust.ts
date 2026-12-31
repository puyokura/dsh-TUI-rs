import { loadSessionWasm } from './session-wasm.js'

interface SemverWasmExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory
  alloc(size: number): number
  dealloc(ptr: number, size: number): void
  semver_compare(
    leftPtr: number,
    leftLen: number,
    rightPtr: number,
    rightLen: number,
  ): number
}

const encoder = new TextEncoder()

/** Semver precedence comparison (-1, 0, 1), or undefined to use JS semver. */
export function compareSemverRust(left: string, right: string): number | undefined {
  const exports = loadSessionWasm<SemverWasmExports>()
  if (exports === undefined || typeof exports.semver_compare !== 'function') return undefined
  const leftBytes = encoder.encode(left)
  const rightBytes = encoder.encode(right)
  let leftPtr: number | undefined
  let rightPtr: number | undefined
  try {
    leftPtr = exports.alloc(leftBytes.byteLength)
    rightPtr = exports.alloc(rightBytes.byteLength)
    if (leftBytes.byteLength > 0) new Uint8Array(exports.memory.buffer, leftPtr, leftBytes.byteLength).set(leftBytes)
    if (rightBytes.byteLength > 0) new Uint8Array(exports.memory.buffer, rightPtr, rightBytes.byteLength).set(rightBytes)
    const result = exports.semver_compare(leftPtr, leftBytes.byteLength, rightPtr, rightBytes.byteLength)
    return result === -1 || result === 0 || result === 1 ? result : undefined
  } catch {
    return undefined
  } finally {
    if (leftPtr !== undefined) exports.dealloc(leftPtr, leftBytes.byteLength)
    if (rightPtr !== undefined) exports.dealloc(rightPtr, rightBytes.byteLength)
  }
}
