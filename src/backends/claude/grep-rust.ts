import { Buffer } from 'node:buffer'
import { loadBackendSessionWasm } from '../shared/session-wasm.js'

interface GrepWasmExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory
  alloc(size: number): number
  dealloc(ptr: number, size: number): void
  parse_grep_matches(ptr: number, units: number): number
  result_ptr(): number
}

function load(): GrepWasmExports | undefined {
  const exports = loadBackendSessionWasm<GrepWasmExports>()
  if (exports === undefined || typeof exports.memory !== 'object') return undefined
  return exports
}

/** Parse `path:line:text` grep output via Rust metadata offsets. The Rust
 *  side returns UTF-16 ranges into the original string; the JS side slices
 *  the paths and lines without decoding a second copy of the text. */
export function parseGrepMatchesRust(
  content: string,
): { path: string; matches: { lineNumber: number; line: string }[] }[] | undefined {
  const exports = load()
  if (exports === undefined || typeof exports.parse_grep_matches !== 'function') return undefined
  const bytes = Buffer.from(content, 'utf16le')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    }
    const length = exports.parse_grep_matches(ptr, content.length)
    if (length < 4) return undefined
    const pointer = exports.result_ptr()
    if (pointer + length > exports.memory.buffer.byteLength) return undefined
    const raw = Buffer.from(exports.memory.buffer, pointer, length)
    let offset = 0
    const readU32 = (): number => {
      if (offset + 4 > raw.byteLength) throw new RangeError('truncated grep result')
      const value = raw.readUInt32LE(offset)
      offset += 4
      return value
    }
    try {
      const fileCount = readU32()
      if (fileCount > (raw.byteLength - offset) / 12) return undefined
      const files: { path: string; matches: { lineNumber: number; line: string }[] }[] = []
      for (let fileIndex = 0; fileIndex < fileCount; fileIndex += 1) {
        const pathStart = readU32()
        const pathEnd = readU32()
        if (pathStart > pathEnd || pathEnd > content.length) return undefined
        const matchCount = readU32()
        if (matchCount > (raw.byteLength - offset) / 12) return undefined
        const path = content.slice(pathStart, pathEnd)
        const matches: { lineNumber: number; line: string }[] = []
        for (let matchIndex = 0; matchIndex < matchCount; matchIndex += 1) {
          const lineNumber = readU32()
          const lineStart = readU32()
          const lineEnd = readU32()
          if (lineStart > lineEnd || lineEnd > content.length) return undefined
          matches.push({ lineNumber, line: content.slice(lineStart, lineEnd) })
        }
        files.push({ path, matches })
      }
      if (offset !== raw.byteLength) return undefined
      return files
    } catch {
      return undefined
    }
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}
