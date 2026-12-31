import { Buffer } from 'node:buffer'
import { loadSessionWasm } from '../utils/session-wasm.js'

interface JobsWasmExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory
  alloc(size: number): number
  dealloc(ptr: number, size: number): void
  jobs_output_tail_lines(ptr: number, len: number, maxLines: number): number
  jobs_kernel_output(ptr: number, len: number, maxLines: number): number
  jobs_output_tail_lines_utf16(ptr: number, units: number, maxLines: number): number
  jobs_kernel_output_utf16(ptr: number, units: number, maxLines: number): number
  result_ptr(): number
}

function validInput(text: string, maxLines: number): boolean {
  return typeof text === 'string'
    && text.isWellFormed()
    && Number.isInteger(maxLines)
    && maxLines > 0
}

function decodeLines(
  raw: Buffer,
  start: number,
  encoding: 'utf8' | 'utf16le',
): { readonly lines: string[]; readonly offset: number } | undefined {
  if (start + 4 > raw.byteLength) return undefined
  let offset = start
  const count = raw.readUInt32LE(offset)
  offset += 4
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
  return { lines, offset }
}

function invoke(
  name: 'jobs_output_tail_lines' | 'jobs_kernel_output',
  utf16Name: 'jobs_output_tail_lines_utf16' | 'jobs_kernel_output_utf16',
  text: string,
  maxLines: number,
): { readonly raw: Buffer; readonly encoding: 'utf8' | 'utf16le' } | undefined {
  if (!validInput(text, maxLines)) return undefined
  const exports = loadSessionWasm<JobsWasmExports>()
  if (exports === undefined || typeof exports.memory !== 'object') {
    return undefined
  }
  const encoding = Buffer.byteLength(text, 'utf8') > text.length && typeof exports[utf16Name] === 'function'
    ? 'utf16le'
    : 'utf8'
  const fn = encoding === 'utf16le' ? exports[utf16Name] : exports[name]
  if (typeof fn !== 'function') return undefined
  const bytes = encoding === 'utf16le' ? Buffer.from(text, 'utf16le') : Buffer.from(text, 'utf8')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    }
    const length = fn.call(exports, ptr, encoding === 'utf16le' ? text.length : bytes.byteLength, maxLines)
    if (length < 4) return undefined
    const pointer = exports.result_ptr()
    if (pointer + length > exports.memory.buffer.byteLength) return undefined
    return { raw: Buffer.from(exports.memory.buffer, pointer, length), encoding }
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}

export function jobsOutputTailLinesRust(text: string, maxLines: number): string[] | undefined {
  const result = invoke('jobs_output_tail_lines', 'jobs_output_tail_lines_utf16', text, maxLines)
  if (result === undefined) return undefined
  const table = decodeLines(result.raw, 0, result.encoding)
  return table === undefined || table.offset !== result.raw.byteLength ? undefined : table.lines
}

export function jobsKernelOutputRust(
  text: string,
  maxLines: number,
): { readonly lines: string[]; readonly firstKeptIsFirst: boolean; readonly partial: string } | undefined {
  const result = invoke('jobs_kernel_output', 'jobs_kernel_output_utf16', text, maxLines)
  if (result === undefined) return undefined
  const raw = result.raw
  const table = decodeLines(raw, 0, result.encoding)
  if (table === undefined || table.offset + 5 > raw.byteLength) return undefined
  let offset = table.offset
  const flag = raw.readUInt8(offset)
  offset += 1
  if (flag > 1) return undefined
  const partialSize = raw.readUInt32LE(offset)
  offset += 4
  if (offset + partialSize !== raw.byteLength || (result.encoding === 'utf16le' && partialSize % 2 !== 0)) {
    return undefined
  }
  return {
    lines: table.lines,
    firstKeptIsFirst: flag === 1,
    partial: raw.toString(result.encoding, offset, offset + partialSize),
  }
}
