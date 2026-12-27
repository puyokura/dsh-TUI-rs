/**
 * Optional Rust/WebAssembly accelerator for session digest line analysis.
 *
 * The Rust crate (rust/crates/dsh-tui-session) parses one decompressed zstd
 * frame and returns the facts the digest, recovery and preview paths need.
 * Zstandard decompression stays in Node; only JSONL parsing and field
 * extraction run in wasm. Returns undefined when the module is unavailable or
 * the frame contains an invalid line, matching the tolerant frame decoder.
 */
import { existsSync, readFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import type { PreviewEntry, SessionTitle } from './types.js'

interface SessionWasmExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory
  alloc(size: number): number
  dealloc(ptr: number, size: number): void
  analyze_head(ptr: number, len: number): number
  analyze_tail(ptr: number, len: number): number
  analyze_suffix(ptr: number, len: number): number
  analyze_latest(ptr: number, len: number): number
  analyze_first_prompt(ptr: number, len: number): number
  preview_entries(ptr: number, len: number, limit: number): number
  result_ptr(): number
}

type LoaderState =
  | { readonly kind: 'unchecked' }
  | { readonly kind: 'ready'; readonly exports: SessionWasmExports }
  | { readonly kind: 'unavailable' }

let state: LoaderState = { kind: 'unchecked' }
const encoder = new TextEncoder()
const decoder = new TextDecoder()

function findWasm(): string | undefined {
  if (process.env.DSH_TUI_SESSION_RUST === '0') return undefined
  const env = process.env.DSH_TUI_SESSION_WASM
  if (env !== undefined && env !== '' && existsSync(env)) return env
  const candidates: string[] = []
  const relative = 'rust/target/wasm32-unknown-unknown/release/dsh_tui_session.wasm'
  candidates.push(join(process.cwd(), relative))
  try {
    let dir = dirname(fileURLToPath(import.meta.url))
    for (let depth = 0; depth < 8; depth += 1) {
      candidates.push(join(dir, relative))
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

function load(): SessionWasmExports | undefined {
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
    const exports = instance.exports as SessionWasmExports
    if (
      typeof exports.alloc !== 'function' ||
      typeof exports.dealloc !== 'function' ||
      typeof exports.analyze_head !== 'function' ||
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

export function sessionRustAvailable(): boolean {
  return load() !== undefined
}

function callJson(
  exports: SessionWasmExports,
  invoke: (exports: SessionWasmExports, ptr: number, len: number) => number,
  text: string,
): unknown {
  const bytes = encoder.encode(text)
  const inputPtr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, inputPtr, bytes.byteLength).set(bytes)
    }
    const length = invoke(exports, inputPtr, bytes.byteLength)
    if (length < 0) return undefined
    const pointer = exports.result_ptr()
    const result = new Uint8Array(exports.memory.buffer, pointer, length)
    return JSON.parse(decoder.decode(result)) as unknown
  } finally {
    exports.dealloc(inputPtr, bytes.byteLength)
  }
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === 'object' && !Array.isArray(value)
}

function parseTitle(value: unknown): SessionTitle | undefined {
  if (!isRecord(value)) return undefined
  const text = value['text']
  const source = value['source']
  if (typeof text !== 'string' || (source !== 'auto' && source !== 'renamed')) return undefined
  return { text, source }
}

function optionalString(value: unknown): string | undefined {
  return typeof value === 'string' ? value : undefined
}

export interface HeadFrameFacts {
  readonly hasHuman: boolean
  readonly firstPrompt: string | undefined
  readonly firstTitle: SessionTitle | undefined
  readonly lastTitle: SessionTitle | undefined
  readonly label: string | undefined
  readonly lastModel: string | undefined
  readonly firstLineType: string | undefined
  readonly hasLines: boolean
}

export function analyzeHeadFrame(text: string): HeadFrameFacts | undefined {
  const exports = load()
  if (exports === undefined) return undefined
  const raw = callJson(exports, (exp, ptr, len) => exp.analyze_head(ptr, len), text)
  if (!isRecord(raw)) return undefined
  return {
    hasHuman: raw['hasHuman'] === true,
    firstPrompt: optionalString(raw['firstPrompt']),
    firstTitle: parseTitle(raw['firstTitle']),
    lastTitle: parseTitle(raw['lastTitle']),
    label: optionalString(raw['label']),
    lastModel: optionalString(raw['lastModel']),
    firstLineType: optionalString(raw['firstLineType']),
    hasLines: raw['hasLines'] === true,
  }
}

export interface TailFrameFacts {
  readonly lastTitle: SessionTitle | undefined
  readonly lastModel: string | undefined
}

export function analyzeTailFrame(text: string): TailFrameFacts | undefined {
  const exports = load()
  if (exports === undefined) return undefined
  const raw = callJson(exports, (exp, ptr, len) => exp.analyze_tail(ptr, len), text)
  if (!isRecord(raw)) return undefined
  return {
    lastTitle: parseTitle(raw['lastTitle']),
    lastModel: optionalString(raw['lastModel']),
  }
}

export interface SuffixFrameFacts {
  readonly title: SessionTitle | undefined
  readonly model: string | undefined
  readonly label: string | undefined
  readonly hasHumanPrompt: boolean
}

export function analyzeSuffixFrame(text: string): SuffixFrameFacts | undefined {
  const exports = load()
  if (exports === undefined) return undefined
  const raw = callJson(exports, (exp, ptr, len) => exp.analyze_suffix(ptr, len), text)
  if (!isRecord(raw)) return undefined
  return {
    title: parseTitle(raw['title']),
    model: optionalString(raw['model']),
    label: optionalString(raw['label']),
    hasHumanPrompt: raw['hasHumanPrompt'] === true,
  }
}

export interface LatestFrameFacts {
  readonly title: SessionTitle | undefined
  readonly model: string | undefined
  readonly firstLineType: string | undefined
  readonly hasLines: boolean
}

export function analyzeLatestFrame(text: string): LatestFrameFacts | undefined {
  const exports = load()
  if (exports === undefined) return undefined
  const raw = callJson(exports, (exp, ptr, len) => exp.analyze_latest(ptr, len), text)
  if (!isRecord(raw)) return undefined
  return {
    title: parseTitle(raw['title']),
    model: optionalString(raw['model']),
    firstLineType: optionalString(raw['firstLineType']),
    hasLines: raw['hasLines'] === true,
  }
}

export interface FirstPromptFrameFacts {
  readonly hasHumanPrompt: boolean
  readonly firstPrompt: string | undefined
  readonly firstLineType: string | undefined
  readonly hasLines: boolean
}

export function analyzeFirstPromptFrame(text: string): FirstPromptFrameFacts | undefined {
  const exports = load()
  if (exports === undefined) return undefined
  const raw = callJson(exports, (exp, ptr, len) => exp.analyze_first_prompt(ptr, len), text)
  if (!isRecord(raw)) return undefined
  return {
    hasHumanPrompt: raw['hasHumanPrompt'] === true,
    firstPrompt: optionalString(raw['firstPrompt']),
    firstLineType: optionalString(raw['firstLineType']),
    hasLines: raw['hasLines'] === true,
  }
}

export function previewFrameEntries(text: string, limit: number): PreviewEntry[] | undefined {
  const exports = load()
  if (exports === undefined) return undefined
  const raw = callJson(
    exports,
    (exp, ptr, len) => exp.preview_entries(ptr, len, limit),
    text,
  )
  if (!isRecord(raw) || !Array.isArray(raw['entries'])) return undefined
  const entries: PreviewEntry[] = []
  for (const item of raw['entries']) {
    if (!isRecord(item)) return undefined
    const role = item['role']
    const text = item['text']
    if ((role !== 'user' && role !== 'assistant') || typeof text !== 'string') return undefined
    const at = item['at']
    if (at !== undefined && typeof at !== 'number') return undefined
    entries.push({ role, text, at })
  }
  return entries
}
