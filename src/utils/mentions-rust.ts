import { Buffer } from 'node:buffer'
import { loadSessionWasm } from './session-wasm.js'
import type { MentionToken } from './mentions.js'

interface MentionsWasmExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory
  alloc(size: number): number
  dealloc(ptr: number, size: number): void
  extract_mentions_utf16(ptr: number, units: number): number
  result_ptr(): number
}

const recordBytes = 32

export function extractMentionsRust(text: string): MentionToken[] | undefined {
  if (typeof text !== 'string' || !text.isWellFormed()) return undefined
  const exports = loadSessionWasm<MentionsWasmExports>()
  if (exports === undefined || typeof exports.memory !== 'object') return undefined
  if (typeof exports.extract_mentions_utf16 !== 'function') return undefined
  const bytes = Buffer.from(text, 'utf16le')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    }
    const length = exports.extract_mentions_utf16(ptr, text.length)
    if (length < 4) return undefined
    const pointer = exports.result_ptr()
    if (pointer + length > exports.memory.buffer.byteLength) return undefined
    const raw = Buffer.from(exports.memory.buffer, pointer, length)
    const count = raw.readUInt32LE(0)
    if (count > (raw.byteLength - 4) / recordBytes) return undefined
    if (4 + count * recordBytes !== raw.byteLength) return undefined
    const tokens: MentionToken[] = []
    let offset = 4
    for (let index = 0; index < count; index += 1) {
      const start = raw.readUInt32LE(offset)
      const end = raw.readUInt32LE(offset + 4)
      const pathStart = raw.readUInt32LE(offset + 8)
      const pathEnd = raw.readUInt32LE(offset + 12)
      const startLine = raw.readDoubleLE(offset + 16)
      const endLine = raw.readDoubleLE(offset + 24)
      offset += recordBytes
      if (start > end || pathStart > pathEnd || start > pathStart || pathEnd > end || end > text.length) {
        return undefined
      }
      const path = text.slice(pathStart, pathEnd)
      if (Number.isNaN(startLine) && Number.isNaN(endLine)) {
        tokens.push({ start, end, path })
        continue
      }
      if (
        !Number.isInteger(startLine) || !Number.isInteger(endLine)
        || startLine < 1 || endLine < startLine
      ) {
        return undefined
      }
      let literal: string
      if (pathStart === start + 1) {
        literal = text.slice(start + 1, end)
      } else if (pathStart === start + 2) {
        literal = `${path}${text.slice(pathEnd + 1, end)}`
      } else {
        return undefined
      }
      tokens.push({ start, end, path, literal, startLine, endLine })
    }
    return tokens
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}
