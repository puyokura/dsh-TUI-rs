/**
 * Optional Rust/WebAssembly accelerator for markdown preprocessing and ANSI
 * syntax-run parsing (rust/crates/dsh-tui-markdown). Returns undefined when
 * the wasm module is unavailable or the input contains a lone UTF-16
 * surrogate, in which case callers keep the TS implementation.
 */
import { Buffer } from 'node:buffer'
import { existsSync, readFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

export interface RustSyntaxRun {
  readonly text: string
  readonly color?: string
}

interface MarkdownWasmExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory
  alloc(size: number): number
  dealloc(ptr: number, size: number): void
  strip_prompt_xml_tags(ptr: number, len: number): number
  parse_ansi_runs(ptr: number, len: number): number
  parse_ansi_lines(ptr: number, len: number): number
  parse_ansi_runs_spans_utf16(ptr: number, units: number): number
  parse_ansi_lines_spans_utf16(ptr: number, units: number): number
  result_ptr(): number
}

type LoaderState =
  | { readonly kind: 'unchecked' }
  | { readonly kind: 'ready'; readonly exports: MarkdownWasmExports }
  | { readonly kind: 'unavailable' }

let state: LoaderState = { kind: 'unchecked' }
const encoder = new TextEncoder()
const decoder = new TextDecoder()

function hasLoneSurrogate(text: string): boolean {
  return !text.isWellFormed()
}

function findWasm(): string | undefined {
  if (process.env.DSH_TUI_MARKDOWN_RUST === '0') return undefined
  const env = process.env.DSH_TUI_MARKDOWN_WASM
  if (env !== undefined && env !== '' && existsSync(env)) return env
  const candidates: string[] = []
  const relative = 'rust/target/wasm32-unknown-unknown/release/dsh_tui_markdown.wasm'
  candidates.push(join(process.cwd(), relative))
  try {
    let dir = dirname(fileURLToPath(import.meta.url))
    for (let depth = 0; depth < 8; depth += 1) {
      candidates.push(join(dir, relative))
      candidates.push(join(dir, 'rust', 'wasm', 'dsh_tui_markdown.wasm'))
      const parent = dirname(dir)
      if (parent === dir) break
      dir = parent
    }
  } catch {
    // import.meta.url is unavailable in an unusual loader; cwd candidate remains.
  }
  for (const candidate of candidates) {
    if (existsSync(candidate)) return candidate
  }
  return undefined
}

function load(): MarkdownWasmExports | undefined {
  if (state.kind !== 'unchecked') {
    return state.kind === 'ready' ? state.exports : undefined
  }
  const path = findWasm()
  if (path === undefined) {
    state = { kind: 'unavailable' }
    return undefined
  }
  try {
    const module = new WebAssembly.Module(readFileSync(path))
    const instance = new WebAssembly.Instance(module, {})
    const exports = instance.exports as MarkdownWasmExports
    if (
      typeof exports.alloc !== 'function' ||
      typeof exports.dealloc !== 'function' ||
      typeof exports.strip_prompt_xml_tags !== 'function' ||
      typeof exports.parse_ansi_runs !== 'function' ||
      typeof exports.result_ptr !== 'function' ||
      exports.memory === undefined
    ) {
      state = { kind: 'unavailable' }
      return undefined
    }
    state = { kind: 'ready', exports }
    return exports
  } catch {
    state = { kind: 'unavailable' }
    return undefined
  }
}

function callBytes(
  exports: MarkdownWasmExports,
  invoke: (exports: MarkdownWasmExports, ptr: number, len: number) => number,
  text: string,
): Uint8Array | undefined {
  const bytes = encoder.encode(text)
  const ptr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    const length = invoke(exports, ptr, bytes.byteLength)
    if (length < 0) return undefined
    const pointer = exports.result_ptr()
    return new Uint8Array(exports.memory.buffer, pointer, length).slice()
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}

export function markdownRustAvailable(): boolean {
  return load() !== undefined
}

export function stripPromptXmlTagsRust(text: string): string | undefined {
  if (hasLoneSurrogate(text)) return undefined
  const exports = load()
  if (exports === undefined) return undefined
  const bytes = callBytes(exports, (exp, ptr, len) => exp.strip_prompt_xml_tags(ptr, len), text)
  if (bytes === undefined) return undefined
  return decoder.decode(bytes)
}

function parseRuns(raw: unknown): RustSyntaxRun[] | undefined {
  if (!Array.isArray(raw)) return undefined
  const runs: RustSyntaxRun[] = []
  for (const item of raw) {
    if (item === null || typeof item !== 'object' || Array.isArray(item)) return undefined
    const record = item as Record<string, unknown>
    const text = record['text']
    const color = record['color']
    if (typeof text !== 'string' || (color !== undefined && typeof color !== 'string')) return undefined
    runs.push(color === undefined ? { text } : { text, color })
  }
  return runs
}

const ANSI16_COLORS: Readonly<Record<number, string>> = {
  30: 'rgb(0,0,0)', 31: 'rgb(128,0,0)', 32: 'rgb(0,128,0)', 33: 'rgb(128,128,0)',
  34: 'rgb(0,0,128)', 35: 'rgb(128,0,128)', 36: 'rgb(0,128,128)', 37: 'rgb(192,192,192)',
  90: 'rgb(128,128,128)', 91: 'rgb(255,0,0)', 92: 'rgb(0,255,0)', 93: 'rgb(255,255,0)',
  94: 'rgb(0,0,255)', 95: 'rgb(255,0,255)', 96: 'rgb(0,255,255)', 97: 'rgb(255,255,255)',
}

/** Shared color strings for parsed runs (bounded so arbitrary SGR input cannot grow it). */
const colorCache = new Map<number, string>()

function colorOf(packed: number): string | undefined {
  if (packed === 0) return undefined
  const cached = colorCache.get(packed)
  if (cached !== undefined) return cached
  const kind = packed >>> 30
  let color: string
  if (kind === 1) {
    color = ANSI16_COLORS[packed & 0xff] ?? ''
  } else if (kind === 2) {
    color = `ansi256(${packed & 0xff})`
  } else if (kind === 3) {
    color = `rgb(${(packed >>> 16) & 0xff},${(packed >>> 8) & 0xff},${packed & 0xff})`
  } else {
    return undefined
  }
  if (color === '') return undefined
  if (colorCache.size >= 4096) colorCache.clear()
  colorCache.set(packed, color)
  return color
}

function callSpans(
  exports: MarkdownWasmExports,
  invoke: (ptr: number, units: number) => number,
  text: string,
): Buffer | undefined {
  const bytes = Buffer.from(text, 'utf16le')
  const ptr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    const length = invoke(ptr, text.length)
    if (length < 0) return undefined
    const pointer = exports.result_ptr()
    if (pointer + length > exports.memory.buffer.byteLength) return undefined
    return Buffer.from(exports.memory.buffer, pointer, length)
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}

function spansToRuns(raw: Buffer, total: number, offset: number, text: string): RustSyntaxRun[] | undefined {
  const runs: RustSyntaxRun[] = []
  for (let index = 0; index < total; index += 1) {
    const at = offset + index * 12
    const start = raw.readUInt32LE(at)
    const end = raw.readUInt32LE(at + 4)
    const packed = raw.readUInt32LE(at + 8)
    if (start > end || end > text.length) return undefined
    const color = colorOf(packed)
    if (packed !== 0 && color === undefined) return undefined
    const value = text.slice(start, end)
    runs.push(color === undefined ? { text: value } : { text: value, color })
  }
  return runs
}

function parseAnsiRunsSpans(exports: MarkdownWasmExports, text: string): RustSyntaxRun[] | undefined {
  const invoke = exports.parse_ansi_runs_spans_utf16
  if (typeof invoke !== 'function') return undefined
  const raw = callSpans(exports, invoke, text)
  if (raw === undefined || raw.byteLength < 4) return undefined
  const total = raw.readUInt32LE(0)
  if (4 + total * 12 !== raw.byteLength) return undefined
  try {
    return spansToRuns(raw, total, 4, text)
  } catch {
    return undefined
  }
}

function parseAnsiLinesSpans(exports: MarkdownWasmExports, text: string): RustSyntaxRun[][] | undefined {
  const invoke = exports.parse_ansi_lines_spans_utf16
  if (typeof invoke !== 'function') return undefined
  const raw = callSpans(exports, invoke, text)
  if (raw === undefined || raw.byteLength < 8) return undefined
  const lineCount = raw.readUInt32LE(0)
  const total = raw.readUInt32LE(4)
  if (lineCount === 0 || 8 + lineCount * 4 + total * 12 !== raw.byteLength) return undefined
  try {
    let counted = 0
    for (let index = 0; index < lineCount; index += 1) {
      counted += raw.readUInt32LE(8 + index * 4)
    }
    if (counted !== total) return undefined
    const lines: RustSyntaxRun[][] = []
    let runIndex = 0
    const spansOffset = 8 + lineCount * 4
    for (let index = 0; index < lineCount; index += 1) {
      const count = raw.readUInt32LE(8 + index * 4)
      const runs = spansToRuns(raw, count, spansOffset + runIndex * 12, text)
      if (runs === undefined) return undefined
      lines.push(runs)
      runIndex += count
    }
    return lines
  } catch {
    return undefined
  }
}

export function parseAnsiRunsRust(text: string): RustSyntaxRun[] | undefined {
  if (hasLoneSurrogate(text)) return undefined
  const exports = load()
  if (exports === undefined) return undefined
  const spans = parseAnsiRunsSpans(exports, text)
  if (spans !== undefined) return spans
  const bytes = callBytes(exports, (exp, ptr, len) => exp.parse_ansi_runs(ptr, len), text)
  if (bytes === undefined) return undefined
  try {
    return parseRuns(JSON.parse(decoder.decode(bytes)) as unknown)
  } catch {
    return undefined
  }
}

export function parseAnsiLinesRust(text: string): RustSyntaxRun[][] | undefined {
  if (hasLoneSurrogate(text)) return undefined
  const exports = load()
  if (exports === undefined) return undefined
  const spans = parseAnsiLinesSpans(exports, text)
  if (spans !== undefined) return spans
  const bytes = callBytes(exports, (exp, ptr, len) => exp.parse_ansi_lines(ptr, len), text)
  if (bytes === undefined) return undefined
  try {
    const raw: unknown = JSON.parse(decoder.decode(bytes))
    if (!Array.isArray(raw)) return undefined
    const lines: RustSyntaxRun[][] = []
    for (const line of raw) {
      const runs = parseRuns(line)
      if (runs === undefined) return undefined
      lines.push(runs)
    }
    return lines
  } catch {
    return undefined
  }
}
