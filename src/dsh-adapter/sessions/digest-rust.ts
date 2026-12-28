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
  walk_frames(ptr: number, len: number, from: number, maxFrames: number): number
  resync_frames(ptr: number, len: number): number
  decode_storage_record(ptr: number, len: number): number
  storage_record_member_count(ptr: number, len: number): number
  filter_events(
    ptr: number,
    len: number,
    count: number,
    scanned: number,
    collected: number,
    maxEvents: number,
    maxScanned: number,
    skipBelowSeq: number,
  ): number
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
      candidates.push(join(dir, 'rust', 'wasm', 'dsh_tui_session.wasm'))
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

export function decodeStorageRecordRust(value: unknown): unknown[] | undefined {
  const exports = load()
  if (exports === undefined || typeof exports.decode_storage_record !== 'function') return undefined
  let text: string
  try {
    text = JSON.stringify(value) ?? 'null'
  } catch {
    return undefined
  }
  try {
    const raw = callJson(exports, (exp, ptr, len) => exp.decode_storage_record(ptr, len), text)
    return Array.isArray(raw) ? raw : undefined
  } catch {
    return undefined
  }
}

export function storageRecordMemberCountRust(value: unknown): number | undefined {
  const exports = load()
  if (exports === undefined || typeof exports.storage_record_member_count !== 'function') return undefined
  let text: string
  try {
    text = JSON.stringify(value) ?? 'null'
  } catch {
    return undefined
  }
  try {
    const raw = callJson(exports, (exp, ptr, len) => exp.storage_record_member_count(ptr, len), text)
    return typeof raw === 'number' && Number.isSafeInteger(raw) && raw >= 0 ? raw : undefined
  } catch {
    return undefined
  }
}

export interface FilterSessionEventsResult {
  readonly keep: readonly number[]
  readonly scanned: number
  readonly complete: boolean
}

export function filterSessionEventsRust(
  seqs: readonly number[],
  flags: readonly number[],
  scanned: number,
  collected: number,
  maxEvents: number,
  maxScanned: number,
  skipBelowSeq: number,
): FilterSessionEventsResult | undefined {
  const exports = load()
  if (exports === undefined || typeof exports.filter_events !== 'function') return undefined
  const count = seqs.length
  if (count !== flags.length || count === 0) return undefined
  const seqBytes = count * 8
  const totalBytes = seqBytes + count
  const ptr = exports.alloc(totalBytes)
  try {
    const view = new DataView(exports.memory.buffer, ptr, totalBytes)
    for (let index = 0; index < count; index += 1) {
      view.setFloat64(index * 8, seqs[index]!, true)
    }
    const flagBytes = new Uint8Array(exports.memory.buffer, ptr + seqBytes, count)
    for (let index = 0; index < count; index += 1) {
      flagBytes[index] = flags[index]! & 0xff
    }
    const length = exports.filter_events(
      ptr,
      totalBytes,
      count,
      scanned,
      collected,
      maxEvents,
      maxScanned,
      skipBelowSeq,
    )
    if (length < 13) return undefined
    const pointer = exports.result_ptr()
    const resultView = new DataView(exports.memory.buffer, pointer, length)
    const nextScanned = resultView.getFloat64(0, true)
    const keepCount = resultView.getUint32(8, true)
    const complete = resultView.getUint8(12) !== 0
    if (!Number.isFinite(nextScanned) || length < 13 + keepCount * 4) return undefined
    const keep = new Array<number>(keepCount)
    for (let index = 0; index < keepCount; index += 1) {
      const kept = resultView.getUint32(13 + index * 4, true)
      if (kept >= count) return undefined
      keep[index] = kept
    }
    return { keep, scanned: nextScanned, complete }
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, totalBytes)
  }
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

interface RustFrameRange {
  readonly start: number
  readonly end: number
}

function parseFrames(raw: unknown): RustFrameRange[] | undefined {
  if (!Array.isArray(raw)) return undefined
  const frames: RustFrameRange[] = []
  for (const item of raw) {
    if (!Array.isArray(item) || item.length !== 2) return undefined
    const start = item[0]
    const end = item[1]
    if (typeof start !== 'number' || typeof end !== 'number') return undefined
    frames.push({ start, end })
  }
  return frames
}

function callFrames(
  exports: SessionWasmExports,
  buffer: Buffer,
  invoke: (exports: SessionWasmExports, ptr: number, len: number) => number,
): RustFrameRange[] | undefined {
  const ptr = exports.alloc(buffer.length)
  try {
    if (buffer.length > 0) new Uint8Array(exports.memory.buffer, ptr, buffer.length).set(buffer)
    const length = invoke(exports, ptr, buffer.length)
    if (length < 0) return undefined
    const pointer = exports.result_ptr()
    const result = new Uint8Array(exports.memory.buffer, pointer, length)
    return parseFrames(JSON.parse(decoder.decode(result)) as unknown)
  } catch {
    return undefined
  } finally {
    exports.dealloc(ptr, buffer.length)
  }
}

export function walkFramesRust(
  buffer: Buffer,
  from = 0,
  maxFrames = Number.POSITIVE_INFINITY,
): RustFrameRange[] | undefined {
  if (!Number.isInteger(from) || from < 0) return undefined
  if (maxFrames !== Number.POSITIVE_INFINITY && (!Number.isInteger(maxFrames) || maxFrames < 0)) return undefined
  const exports = load()
  if (exports === undefined || typeof exports.walk_frames !== 'function') return undefined
  const max = maxFrames === Number.POSITIVE_INFINITY ? -1 : maxFrames
  return callFrames(exports, buffer, (exp, ptr, len) => exp.walk_frames(ptr, len, from, max))
}

export function resyncFramesRust(buffer: Buffer): RustFrameRange[] | undefined {
  const exports = load()
  if (exports === undefined || typeof exports.resync_frames !== 'function') return undefined
  return callFrames(exports, buffer, (exp, ptr, len) => exp.resync_frames(ptr, len))
}
