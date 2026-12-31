import { Buffer } from 'node:buffer'
import { loadSessionWasm } from './session-wasm.js'

interface TailLinesWasmExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory
  alloc(size: number): number
  dealloc(ptr: number, size: number): void
  tail_split_lines_utf8(ptr: number, len: number, maxLines: number): number
  tail_split_lines_utf16(ptr: number, units: number, maxLines: number): number
  result_ptr(): number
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

export function tailSplitLinesRust(text: string, maxLines: number): string[] | undefined {
  if (typeof text !== 'string' || !text.isWellFormed()) return undefined
  if (!Number.isInteger(maxLines) || maxLines <= 0) return undefined
  const exports = loadSessionWasm<TailLinesWasmExports>()
  if (exports === undefined || typeof exports.memory !== 'object') return undefined
  if (typeof exports.tail_split_lines_utf8 !== 'function') return undefined
  const bytes = Buffer.from(text, 'utf8')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    }
    const length = exports.tail_split_lines_utf8(ptr, bytes.byteLength, maxLines)
    if (length < 4) return undefined
    const pointer = exports.result_ptr()
    if (pointer + length > exports.memory.buffer.byteLength) return undefined
    return decodeLines(Buffer.from(exports.memory.buffer, pointer, length), 'utf8')
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}

export function tailSplitLinesUtf16Rust(text: string, maxLines: number): string[] | undefined {
  if (typeof text !== 'string' || !text.isWellFormed()) return undefined
  if (!Number.isInteger(maxLines) || maxLines <= 0) return undefined
  const exports = loadSessionWasm<TailLinesWasmExports>()
  if (exports === undefined || typeof exports.memory !== 'object') return undefined
  if (typeof exports.tail_split_lines_utf16 !== 'function') return undefined
  const bytes = Buffer.from(text, 'utf16le')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    }
    const length = exports.tail_split_lines_utf16(ptr, text.length, maxLines)
    if (length < 4) return undefined
    const pointer = exports.result_ptr()
    if (pointer + length > exports.memory.buffer.byteLength) return undefined
    return decodeLines(Buffer.from(exports.memory.buffer, pointer, length), 'utf16le')
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}
