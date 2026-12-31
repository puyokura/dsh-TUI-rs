import { Buffer } from 'node:buffer'
import { loadBackendSessionWasm } from '../shared/session-wasm.js'

interface HandbackWasmExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory
  alloc(size: number): number
  dealloc(ptr: number, size: number): void
  claude_parse_hand_back(ptr: number, len: number): number
  claude_parse_hand_back_utf16(ptr: number, units: number): number
  result_ptr(): number
}

function load(): HandbackWasmExports | undefined {
  const exports = loadBackendSessionWasm<HandbackWasmExports>()
  if (exports === undefined || typeof exports.memory !== 'object') return undefined
  return exports
}

const CLAUDE_HAND_BACK_UTF16_MIN_CHARS = 512

export function parseHandBackRust(
  text: string,
): { readonly summary: string; readonly usage?: { readonly total?: number; readonly toolUses?: number; readonly durationMs?: number } } | undefined {
  if (!text.isWellFormed()) return undefined
  const exports = load()
  if (exports === undefined || typeof exports.memory !== 'object') return undefined
  const utf16 = Buffer.byteLength(text, 'utf8') > text.length
  if (utf16 && text.length < CLAUDE_HAND_BACK_UTF16_MIN_CHARS) return undefined
  const invoke = utf16 ? exports.claude_parse_hand_back_utf16 : exports.claude_parse_hand_back
  if (typeof invoke !== 'function') return undefined
  const bytes = Buffer.from(text, utf16 ? 'utf16le' : 'utf8')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    }
    const length = invoke.call(exports, ptr, utf16 ? text.length : bytes.byteLength)
    const pointer = exports.result_ptr()
    const raw = length >= 0 && pointer + length <= exports.memory.buffer.byteLength
      ? Buffer.from(exports.memory.buffer, pointer, length)
      : undefined
    if (length < 28 || raw === undefined) return undefined
    let offset = 0
    const readNumber = (): number => {
      const value = raw.readDoubleLE(offset)
      offset += 8
      return value
    }
    const total = readNumber()
    const toolUses = readNumber()
    const durationMs = readNumber()
    const summaryLength = raw.readUInt32LE(24)
    if (28 + summaryLength !== raw.byteLength) return undefined
    const summary = raw.toString(utf16 ? 'utf16le' : 'utf8', 28)
    const usage = Number.isNaN(total) && Number.isNaN(toolUses)
      ? undefined
      : {
          ...(Number.isNaN(total) ? {} : { total }),
          ...(Number.isNaN(toolUses) ? {} : { toolUses }),
          ...(Number.isNaN(durationMs) ? {} : { durationMs }),
        }
    return { summary, ...(usage === undefined ? {} : { usage }) }
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}
