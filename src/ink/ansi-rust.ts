/**
 * Optional Rust/WebAssembly accelerator for ANSI tokenization, style
 * reduction, grapheme segmentation and ANSI style diffs
 * (rust/crates/dsh-tui-ansi). Returns undefined when the module is
 * unavailable, the input has a lone UTF-16 surrogate, or the payload is
 * malformed, so callers keep the TypeScript implementation.
 */
import type { AnsiCode } from '@alcalzone/ansi-tokenize'
import type { Action, TextStyle } from './termio/types.js'
import type { ParsedKey } from './parse-keypress.js'
import { Buffer } from 'node:buffer'
import { existsSync, readFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

export interface RustAnsiCode {
  readonly code: string
  readonly endCode: string
}

export interface RustClusteredRun {
  readonly styles: readonly RustAnsiCode[]
  readonly graphemes: readonly string[]
}

export interface RustClusteredLine {
  readonly runs: readonly RustClusteredRun[]
  readonly trailing: readonly RustAnsiCode[]
}

interface AnsiWasmExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory
  alloc(size: number): number
  dealloc(ptr: number, size: number): void
  cluster_ansi_line(ptr: number, len: number): number
  diff_ansi_codes(ptr: number, len: number): number
  slice_ansi(ptr: number, len: number, start: number, end: number, hasEnd: number): number
  wrap_ansi(ptr: number, len: number, columns: number, hard: number, wordWrap: number, trim: number): number
  tokenize_input(ptr: number, units: number, state: number, flush: number, x10Mouse: number, splitInputControls: number): number
  parse_ansi_text(ptr: number, len: number): number
  parse_ansi_tokens(ptr: number, len: number): number
  parse_keypress(ptr: number, len: number, kittyEventTypes: number): number
  result_ptr(): number
}

type LoaderState =
  | { readonly kind: 'unchecked' }
  | { readonly kind: 'ready'; readonly exports: AnsiWasmExports }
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
  if (process.env.DSH_TUI_ANSI_RUST === '0') return undefined
  const env = process.env.DSH_TUI_ANSI_WASM
  if (env !== undefined && env !== '' && existsSync(env)) return env
  const candidates: string[] = []
  const relative = 'rust/target/wasm32-unknown-unknown/release/dsh_tui_ansi.wasm'
  candidates.push(join(process.cwd(), relative))
  try {
    let dir = dirname(fileURLToPath(import.meta.url))
    for (let depth = 0; depth < 8; depth += 1) {
      candidates.push(join(dir, relative))
      candidates.push(join(dir, 'rust', 'wasm', 'dsh_tui_ansi.wasm'))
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

function load(): AnsiWasmExports | undefined {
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
    const exports = instance.exports as AnsiWasmExports
    if (
      typeof exports.alloc !== 'function' ||
      typeof exports.dealloc !== 'function' ||
      typeof exports.cluster_ansi_line !== 'function' ||
      typeof exports.diff_ansi_codes !== 'function' ||
      typeof exports.slice_ansi !== 'function' ||
      typeof exports.wrap_ansi !== 'function' ||
      typeof exports.tokenize_input !== 'function' ||
      typeof exports.parse_ansi_text !== 'function' ||
      typeof exports.parse_ansi_tokens !== 'function' ||
      typeof exports.parse_keypress !== 'function' ||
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
  exports: AnsiWasmExports,
  invoke: (exports: AnsiWasmExports, ptr: number, len: number) => number,
  bytes: Uint8Array,
): Uint8Array | undefined {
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

function parseCodePairs(raw: unknown): RustAnsiCode[] | undefined {
  if (!Array.isArray(raw)) return undefined
  const codes: RustAnsiCode[] = []
  for (const item of raw) {
    if (!Array.isArray(item) || item.length !== 2) return undefined
    const code = item[0]
    const endCode = item[1]
    if (typeof code !== 'string' || typeof endCode !== 'string') return undefined
    codes.push({ code, endCode })
  }
  return codes
}

function parseClustered(raw: unknown): RustClusteredLine | undefined {
  if (raw === null || typeof raw !== 'object' || Array.isArray(raw)) return undefined
  const record = raw as Record<string, unknown>
  const rawRuns = record['runs']
  const trailing = parseCodePairs(record['trailing'])
  if (!Array.isArray(rawRuns) || trailing === undefined) return undefined
  const runs: RustClusteredRun[] = []
  for (const item of rawRuns) {
    if (item === null || typeof item !== 'object' || Array.isArray(item)) return undefined
    const run = item as Record<string, unknown>
    const styles = parseCodePairs(run['styles'])
    const rawGraphemes = run['graphemes']
    if (styles === undefined || !Array.isArray(rawGraphemes)) return undefined
    const graphemes: string[] = []
    for (const grapheme of rawGraphemes) {
      if (typeof grapheme !== 'string') return undefined
      graphemes.push(grapheme)
    }
    runs.push({ styles, graphemes })
  }
  return { runs, trailing }
}

function toAnsiCodes(codes: readonly RustAnsiCode[]): AnsiCode[] {
  return codes.map(code => ({ type: 'ansi', code: code.code, endCode: code.endCode }))
}

export function clusterAnsiLineRust(text: string): RustClusteredLine | undefined {
  if (hasLoneSurrogate(text)) return undefined
  const exports = load()
  if (exports === undefined) return undefined
  const bytes = callBytes(
    exports,
    (exp, ptr, len) => exp.cluster_ansi_line(ptr, len),
    encoder.encode(text),
  )
  if (bytes === undefined) return undefined
  try {
    return parseClustered(JSON.parse(decoder.decode(bytes)) as unknown)
  } catch {
    return undefined
  }
}

export function rustAnsiToCodes(codes: readonly RustAnsiCode[]): AnsiCode[] {
  return toAnsiCodes(codes)
}

export function diffAnsiCodesRust(
  from: readonly AnsiCode[],
  to: readonly AnsiCode[],
): AnsiCode[] | undefined {
  const exports = load()
  if (exports === undefined) return undefined
  const payload = JSON.stringify({
    from: from.map(code => [code.code, code.endCode]),
    to: to.map(code => [code.code, code.endCode]),
  })
  const bytes = callBytes(
    exports,
    (exp, ptr, len) => exp.diff_ansi_codes(ptr, len),
    encoder.encode(payload),
  )
  if (bytes === undefined) return undefined
  try {
    const codes = parseCodePairs(JSON.parse(decoder.decode(bytes)) as unknown)
    return codes === undefined ? undefined : toAnsiCodes(codes)
  } catch {
    return undefined
  }
}

export function sliceAnsiRust(str: string, start: number, end?: number): string | undefined {
  if (hasLoneSurrogate(str)) return undefined
  if (!Number.isInteger(start) || (end !== undefined && !Number.isInteger(end))) return undefined
  const exports = load()
  if (exports === undefined) return undefined
  const bytes = callBytes(
    exports,
    (exp, ptr, len) => exp.slice_ansi(ptr, len, start, end ?? 0, end === undefined ? 0 : 1),
    encoder.encode(str),
  )
  if (bytes === undefined) return undefined
  return decoder.decode(bytes)
}

export interface WrapAnsiRustOptions {
  readonly hard?: boolean
  readonly wordWrap?: boolean
  readonly trim?: boolean
}

export function wrapAnsiRust(
  input: string,
  columns: number,
  options?: WrapAnsiRustOptions,
): string | undefined {
  if (hasLoneSurrogate(input)) return undefined
  // npm string-width counts Indic conjunct consonants by summing their
  // visible codepoints while the renderer's stringWidth uses the first
  // visible glyph width; keep wrap-ansi for that mixed script case.
  if (input.includes('\u094d')) return undefined
  if (!Number.isInteger(columns) || columns <= 0 || columns > 2_147_483_647) return undefined
  const exports = load()
  if (exports === undefined) return undefined
  const hard = options?.hard === true ? 1 : 0
  const wordWrap = options?.wordWrap === false ? 0 : 1
  const trim = options?.trim === false ? 0 : 1
  const bytes = callBytes(
    exports,
    (exp, ptr, len) => exp.wrap_ansi(ptr, len, columns, hard, wordWrap, trim),
    encoder.encode(input),
  )
  if (bytes === undefined) return undefined
  return decoder.decode(bytes)
}

export interface InputToken {
  readonly type: 'text' | 'sequence'
  readonly value: string
}

export interface TokenizeInputResult {
  readonly tokens: readonly (InputToken & { readonly start: number; readonly end: number })[]
  readonly state: number
  readonly bufferStart: number
}

export function tokenizeRustAvailable(): boolean {
  return load() !== undefined
}

export function tokenizeInputRust(
  data: string,
  state: number,
  flush: boolean,
  x10Mouse: boolean,
  splitInputControls: boolean,
): TokenizeInputResult | undefined {
  const exports = load()
  if (exports === undefined) return undefined
  const dataBytes = Buffer.from(data, 'utf16le')
  const dataPtr = exports.alloc(dataBytes.byteLength)
  try {
    if (dataBytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, dataPtr, dataBytes.byteLength).set(dataBytes)
    }
    const length = exports.tokenize_input(
      dataPtr,
      data.length,
      state,
      flush ? 1 : 0,
      x10Mouse ? 1 : 0,
      splitInputControls ? 1 : 0,
    )
    if (length < 0) return undefined
    const pointer = exports.result_ptr()
    const raw = decoder.decode(new Uint8Array(exports.memory.buffer, pointer, length))
    const parsed: unknown = JSON.parse(raw)
    if (parsed === null || typeof parsed !== 'object' || Array.isArray(parsed)) return undefined
    const record = parsed as Record<string, unknown>
    const rawTokens = record['tokens']
    const nextState = record['state']
    const bufferStart = record['bufferStart']
    if (!Array.isArray(rawTokens) || typeof nextState !== 'number' || typeof bufferStart !== 'number') {
      return undefined
    }
    const tokens: (InputToken & { readonly start: number; readonly end: number })[] = []
    for (const item of rawTokens) {
      if (!Array.isArray(item) || item.length !== 3) return undefined
      const type = item[0]
      const start = item[1]
      const end = item[2]
      if ((type !== 0 && type !== 1) || typeof start !== 'number' || typeof end !== 'number') {
        return undefined
      }
      tokens.push({
        type: type === 1 ? 'sequence' : 'text',
        value: '',
        start,
        end,
      })
    }
    return { tokens, state: nextState, bufferStart }
  } catch {
    return undefined
  } finally {
    exports.dealloc(dataPtr, dataBytes.byteLength)
  }
}

export interface RustAnsiTextRun {
  readonly text: string
  readonly style: TextStyle
  readonly url: string | null
}

export function parseAnsiTextRust(text: string): { readonly runs: readonly RustAnsiTextRun[] } | undefined {
  if (hasLoneSurrogate(text)) return undefined
  const exports = load()
  if (exports === undefined) return undefined
  const bytes = callBytes(
    exports,
    (exp, ptr, len) => exp.parse_ansi_text(ptr, len),
    encoder.encode(text),
  )
  if (bytes === undefined) return undefined
  try {
    const parsed: unknown = JSON.parse(decoder.decode(bytes))
    if (parsed === null || typeof parsed !== 'object' || Array.isArray(parsed)) return undefined
    const rawRuns = (parsed as Record<string, unknown>)['runs']
    if (!Array.isArray(rawRuns)) return undefined
    const runs: RustAnsiTextRun[] = []
    for (const item of rawRuns) {
      if (item === null || typeof item !== 'object' || Array.isArray(item)) return undefined
      const record = item as Record<string, unknown>
      const runText = record['text']
      const style = record['style']
      const url = record['url']
      if (
        typeof runText !== 'string' ||
        style === null ||
        typeof style !== 'object' ||
        Array.isArray(style) ||
        (url !== null && typeof url !== 'string')
      ) {
        return undefined
      }
      runs.push({ text: runText, style: style as TextStyle, url })
    }
    return { runs }
  } catch {
    return undefined
  }
}

export interface RustParserState {
  readonly style: TextStyle
  readonly inLink: boolean
  readonly linkUrl: string | undefined
}

export interface RustParserResult {
  readonly actions: Action[]
  readonly state: RustParserState
}

export function parseAnsiTokensRust(
  tokens: readonly InputToken[],
  parserState: RustParserState,
): RustParserResult | undefined {
  for (const token of tokens) {
    if (hasLoneSurrogate(token.value)) return undefined
  }
  if (parserState.linkUrl !== undefined && hasLoneSurrogate(parserState.linkUrl)) return undefined
  const exports = load()
  if (exports === undefined) return undefined
  let payload: string
  try {
    payload = JSON.stringify({
      tokens: tokens.map(token => ({ type: token.type, value: token.value })),
      state: {
        style: parserState.style,
        inLink: parserState.inLink,
        linkUrl: parserState.linkUrl ?? null,
      },
    })
  } catch {
    return undefined
  }
  const bytes = callBytes(
    exports,
    (exp, ptr, len) => exp.parse_ansi_tokens(ptr, len),
    encoder.encode(payload),
  )
  if (bytes === undefined) return undefined
  try {
    const parsed: unknown = JSON.parse(decoder.decode(bytes))
    if (parsed === null || typeof parsed !== 'object' || Array.isArray(parsed)) return undefined
    const record = parsed as Record<string, unknown>
    const rawActions = record['actions']
    const rawState = record['state']
    if (
      !Array.isArray(rawActions) ||
      rawState === null ||
      typeof rawState !== 'object' ||
      Array.isArray(rawState)
    ) {
      return undefined
    }
    const actions: Action[] = []
    for (const item of rawActions) {
      if (item === null || typeof item !== 'object' || Array.isArray(item)) return undefined
      const type = (item as Record<string, unknown>)['type']
      if (typeof type !== 'string') return undefined
      if (type === 'link') {
        const linkAction = (item as Record<string, unknown>)['action']
        if (linkAction !== null && typeof linkAction === 'object' && !Array.isArray(linkAction)) {
          const linkRecord = linkAction as Record<string, unknown>
          if (linkRecord['type'] === 'start' && !('params' in linkRecord)) {
            linkRecord['params'] = undefined
          }
        }
      }
      actions.push(item as Action)
    }
    const stateRecord = rawState as Record<string, unknown>
    const style = stateRecord['style']
    const inLink = stateRecord['inLink']
    const linkUrl = stateRecord['linkUrl']
    if (
      style === null ||
      typeof style !== 'object' ||
      Array.isArray(style) ||
      typeof inLink !== 'boolean' ||
      (linkUrl !== null && typeof linkUrl !== 'string')
    ) {
      return undefined
    }
    return {
      actions,
      state: {
        style: style as TextStyle,
        inLink,
        linkUrl: linkUrl ?? undefined,
      },
    }
  } catch {
    return undefined
  }
}

export function parseKeypressRust(input: string, kittyEventTypes: boolean): ParsedKey | undefined {
  if (hasLoneSurrogate(input)) return undefined
  const exports = load()
  if (exports === undefined) return undefined
  const bytes = callBytes(
    exports,
    (exp, ptr, len) => exp.parse_keypress(ptr, len, kittyEventTypes ? 1 : 0),
    encoder.encode(input),
  )
  if (bytes === undefined) return undefined
  try {
    const parsed: unknown = JSON.parse(decoder.decode(bytes))
    if (parsed === null || typeof parsed !== 'object' || Array.isArray(parsed)) return undefined
    const record = parsed as Record<string, unknown>
    if (record['kind'] !== 'key') return undefined
    if (!('name' in record)) record['name'] = undefined
    if (!('raw' in record)) record['raw'] = undefined
    return record as unknown as ParsedKey
  } catch {
    return undefined
  }
}
