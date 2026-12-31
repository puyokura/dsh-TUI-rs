import { Buffer } from 'node:buffer'
import { loadSessionWasm } from '../utils/session-wasm.js'
import type { LiveOutputTail } from './live-output.js'

interface LiveOutputWasmExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory
  alloc(size: number): number
  dealloc(ptr: number, size: number): void
  append_live_output(
    ptr: number,
    len: number,
    tailLen: number,
    tailBreaks: number,
    tailDropped: number,
    maxLines: number,
    maxChars: number,
  ): number
  result_ptr(): number
}

export function appendLiveOutputRust(
  tail: LiveOutputTail | undefined,
  chunk: string,
  maxLines: number,
  maxChars: number,
): LiveOutputTail | undefined {
  if (typeof chunk !== 'string' || !chunk.isWellFormed()) return undefined
  if (!Number.isInteger(maxLines) || maxLines <= 0) return undefined
  if (!Number.isInteger(maxChars) || maxChars <= 0) return undefined
  let tailText = ''
  let tailBreaks = 0
  let tailDropped = 0
  if (tail !== undefined) {
    if (typeof tail.text !== 'string' || !tail.text.isWellFormed()) return undefined
    if (!Number.isInteger(tail.breaks) || tail.breaks < 0) return undefined
    if (!Number.isInteger(tail.dropped) || tail.dropped < 0) return undefined
    tailText = tail.text
    tailBreaks = tail.breaks
    tailDropped = tail.dropped
  }
  const exports = loadSessionWasm<LiveOutputWasmExports>()
  if (exports === undefined || typeof exports.memory !== 'object') return undefined
  if (typeof exports.append_live_output !== 'function') return undefined
  const tailBytes = Buffer.from(tailText, 'utf8')
  const chunkBytes = Buffer.from(chunk, 'utf8')
  const total = tailBytes.byteLength + chunkBytes.byteLength
  const ptr = exports.alloc(total)
  try {
    const memory = new Uint8Array(exports.memory.buffer)
    if (tailBytes.byteLength > 0) memory.set(tailBytes, ptr)
    if (chunkBytes.byteLength > 0) memory.set(chunkBytes, ptr + tailBytes.byteLength)
    const length = exports.append_live_output(
      ptr,
      total,
      tailBytes.byteLength,
      tailBreaks,
      tailDropped,
      maxLines,
      maxChars,
    )
    if (length < 16) return undefined
    const pointer = exports.result_ptr()
    if (pointer + length > exports.memory.buffer.byteLength) return undefined
    const raw = Buffer.from(exports.memory.buffer, pointer, length)
    const breaks = raw.readUInt32LE(0)
    const textLength = raw.readUInt32LE(4)
    const dropped = raw.readDoubleLE(8)
    if (16 + textLength !== raw.byteLength) return undefined
    if (!Number.isInteger(dropped) || dropped < 0) return undefined
    return { text: raw.toString('utf8', 16), breaks, dropped }
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, total)
  }
}
