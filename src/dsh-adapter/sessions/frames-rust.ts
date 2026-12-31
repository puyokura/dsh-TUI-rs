import { Buffer } from 'node:buffer'
import { loadSessionWasm } from '../../utils/session-wasm.js'
import type { FrameRange } from './frames.js'

interface FramesWasmExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory
  alloc(size: number): number
  dealloc(ptr: number, size: number): void
  zstd_resync_frames(ptr: number, len: number): number
  result_ptr(): number
}

export function resyncFramesRust(buffer: Buffer): FrameRange[] | undefined {
  if (buffer.byteLength > 0xffff_ffff) return undefined
  const exports = loadSessionWasm<FramesWasmExports>()
  if (exports === undefined || typeof exports.memory !== 'object') return undefined
  if (typeof exports.zstd_resync_frames !== 'function') return undefined
  const ptr = exports.alloc(buffer.byteLength)
  try {
    if (buffer.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, ptr, buffer.byteLength).set(buffer)
    }
    const length = exports.zstd_resync_frames(ptr, buffer.byteLength)
    if (length < 4) return undefined
    const pointer = exports.result_ptr()
    if (pointer + length > exports.memory.buffer.byteLength) return undefined
    const raw = Buffer.from(exports.memory.buffer, pointer, length)
    const count = raw.readUInt32LE(0)
    if (count > (raw.byteLength - 4) / 8) return undefined
    if (4 + count * 8 !== raw.byteLength) return undefined
    const frames: FrameRange[] = []
    let offset = 4
    let previousEnd = 0
    for (let index = 0; index < count; index += 1) {
      const start = raw.readUInt32LE(offset)
      const end = raw.readUInt32LE(offset + 4)
      offset += 8
      if (start < previousEnd || end <= start || end > buffer.byteLength) return undefined
      frames.push({ start, end })
      previousEnd = end
    }
    return frames
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, buffer.byteLength)
  }
}
