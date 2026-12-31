import { Buffer } from 'node:buffer'
import { loadSessionWasm } from './session-wasm.js'

interface LineSliceWasmExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory
  alloc(size: number): number
  dealloc(ptr: number, size: number): void
  slice_lines_utf8(
    ptr: number,
    len: number,
    startLine: number,
    endLine: number,
    dropTrailingEmpty: number,
  ): number
  slice_lines_utf16(
    ptr: number,
    units: number,
    startLine: number,
    endLine: number,
    dropTrailingEmpty: number,
  ): number
  result_ptr(): number
}

export interface LineSliceResult {
  readonly found: boolean
  readonly lineCount: number
  readonly endLine: number
  readonly body: string
}

export function shouldUseLineSliceRust(content: string): boolean {
  if (content.length < 8192) return false
  if (content.slice(0, 1024).indexOf('\n') === -1) return false
  return true
}

export function sliceLinesRust(
  content: string,
  startLine: number,
  endLine: number,
  dropTrailingEmpty: boolean,
): LineSliceResult | undefined {
  if (typeof content !== 'string' || !content.isWellFormed()) return undefined
  if (!Number.isInteger(startLine) || startLine < 1) return undefined
  if (!Number.isInteger(endLine) || endLine < startLine) return undefined
  if (startLine > 0xffff_ffff || endLine > 0xffff_ffff) return undefined
  const exports = loadSessionWasm<LineSliceWasmExports>()
  if (exports === undefined || typeof exports.memory !== 'object') return undefined
  const utf16 = Buffer.byteLength(content, 'utf8') > content.length
  const invoke = utf16 ? exports.slice_lines_utf16 : exports.slice_lines_utf8
  if (typeof invoke !== 'function') return undefined
  const bytes = Buffer.from(content, utf16 ? 'utf16le' : 'utf8')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    }
    const length = invoke.call(
      exports,
      ptr,
      utf16 ? content.length : bytes.byteLength,
      startLine,
      endLine,
      dropTrailingEmpty ? 1 : 0,
    )
    if (length < 13) return undefined
    const pointer = exports.result_ptr()
    if (pointer + length > exports.memory.buffer.byteLength) return undefined
    const raw = Buffer.from(exports.memory.buffer, pointer, length)
    const flag = raw.readUInt8(0)
    if (flag > 1) return undefined
    const lineCount = raw.readUInt32LE(1)
    const resolvedEnd = raw.readUInt32LE(5)
    const bodyLength = raw.readUInt32LE(9)
    if (13 + bodyLength !== raw.byteLength) return undefined
    return {
      found: flag === 1,
      lineCount,
      endLine: resolvedEnd,
      body: raw.toString(utf16 ? 'utf16le' : 'utf8', 13),
    }
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}
