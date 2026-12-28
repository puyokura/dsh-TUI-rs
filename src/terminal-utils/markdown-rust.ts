/**
 * Optional Rust/WebAssembly accelerator for markdown preprocessing and ANSI
 * syntax-run parsing (rust/crates/dsh-tui-markdown). Returns undefined when
 * the wasm module is unavailable or the input contains a lone UTF-16
 * surrogate, in which case callers keep the TS implementation.
 */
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
  for (let index = 0; index < text.length; index += 1) {
    const unit = text.charCodeAt(index)
    if (unit >= 0xd800 && unit <= 0xdbff) {
      const next = text.charCodeAt(index + 1)
      if (!(next >= 0xdc00 && next <= 0xdfff)) return true
      index += 1
    } else if (unit >= 0xdc00 && unit <= 0xdfff) {
      return true
    }
  }
  return false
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

export function parseAnsiRunsRust(text: string): RustSyntaxRun[] | undefined {
  if (hasLoneSurrogate(text)) return undefined
  const exports = load()
  if (exports === undefined) return undefined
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
