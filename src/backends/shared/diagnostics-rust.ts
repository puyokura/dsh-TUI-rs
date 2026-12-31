import { Buffer } from 'node:buffer'
import { homedir } from 'node:os'
import { loadBackendSessionWasm } from './session-wasm.js'

interface DiagnosticsWasmExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory
  alloc(size: number): number
  dealloc(ptr: number, size: number): void
  diagnostics_clean_line(linePtr: number, lineLen: number, optionsPtr: number, optionsLen: number): number
  result_ptr(): number
}

export interface DiagnosticRustOptions {
  readonly home?: string
  readonly secrets?: readonly string[]
}

function encodeOptions(options: DiagnosticRustOptions): Buffer {
  const home = options.home !== undefined ? options.home : homedir()
  const homeBytes = Buffer.from(home, 'utf8')
  const trimmedHome = home.replace(/[\\/]+$/u, '')
  const homeCaseInsensitive = process.platform === 'win32' || /^[A-Za-z]:/u.test(trimmedHome)
  const secrets: Buffer[] = []
  for (const secret of options.secrets ?? []) {
    if (secret === '') continue
    secrets.push(Buffer.from(secret, 'utf8'))
  }
  let size = 1 + 4 + homeBytes.byteLength + 4
  for (const secret of secrets) size += 4 + secret.byteLength
  const bytes = Buffer.allocUnsafe(size)
  let offset = 0
  bytes.writeUInt8(homeCaseInsensitive ? 1 : 0, offset)
  offset += 1
  bytes.writeUInt32LE(homeBytes.byteLength, offset)
  offset += 4
  homeBytes.copy(bytes, offset)
  offset += homeBytes.byteLength
  bytes.writeUInt32LE(secrets.length, offset)
  offset += 4
  for (const secret of secrets) {
    bytes.writeUInt32LE(secret.byteLength, offset)
    offset += 4
    secret.copy(bytes, offset)
    offset += secret.byteLength
  }
  return bytes
}

export function cleanAgentDiagnosticRust(
  line: string,
  options: DiagnosticRustOptions,
): string | undefined {
  const exports = loadBackendSessionWasm<DiagnosticsWasmExports>()
  if (
    exports === undefined
    || typeof exports.memory !== 'object'
    || typeof exports.diagnostics_clean_line !== 'function'
  ) {
    return undefined
  }
  const lineBytes = Buffer.from(line, 'utf8')
  let optionBytes: Buffer
  try {
    optionBytes = encodeOptions(options)
  } catch {
    return undefined
  }
  const linePtr = exports.alloc(lineBytes.byteLength)
  const optionPtr = exports.alloc(optionBytes.byteLength)
  try {
    if (lineBytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, linePtr, lineBytes.byteLength).set(lineBytes)
    }
    if (optionBytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, optionPtr, optionBytes.byteLength).set(optionBytes)
    }
    const length = exports.diagnostics_clean_line(
      linePtr,
      lineBytes.byteLength,
      optionPtr,
      optionBytes.byteLength,
    )
    if (length < 0) return undefined
    const pointer = exports.result_ptr()
    if (pointer + length > exports.memory.buffer.byteLength) return undefined
    if (length === 0) return ''
    return Buffer.from(exports.memory.buffer, pointer, length).toString('utf8')
  } catch {
    return undefined
  } finally {
    exports.dealloc(linePtr, lineBytes.byteLength)
    exports.dealloc(optionPtr, optionBytes.byteLength)
  }
}
