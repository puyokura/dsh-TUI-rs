/**
 * Optional Rust/WebAssembly accelerator for the jsdiff-compatible operations
 * used by the diff cards (rust/crates/dsh-tui-diff). Falls back to the `diff`
 * package when the wasm module is unavailable or the payload is malformed.
 */
import * as JsDiff from 'diff'
import type { ChangeObject, StructuredPatch as JsStructuredPatch } from 'diff'
import { existsSync, readFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

interface DiffWasmExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory
  alloc(size: number): number
  dealloc(ptr: number, size: number): void
  diff_lines(ptr: number, len: number): number
  diff_words(ptr: number, len: number): number
  structured_patch(ptr: number, len: number): number
  parse_patch(ptr: number, len: number): number
  result_ptr(): number
}

type LoaderState =
  | { readonly kind: 'unchecked' }
  | { readonly kind: 'ready'; readonly exports: DiffWasmExports }
  | { readonly kind: 'unavailable' }

let state: LoaderState = { kind: 'unchecked' }
const encoder = new TextEncoder()
const decoder = new TextDecoder()

function findWasm(): string | undefined {
  if (process.env.DSH_TUI_DIFF_RUST === '0') return undefined
  const env = process.env.DSH_TUI_DIFF_WASM
  if (env !== undefined && env !== '' && existsSync(env)) return env
  const candidates: string[] = []
  const relative = 'rust/target/wasm32-unknown-unknown/release/dsh_tui_diff.wasm'
  candidates.push(join(process.cwd(), relative))
  try {
    let dir = dirname(fileURLToPath(import.meta.url))
    for (let depth = 0; depth < 8; depth += 1) {
      candidates.push(join(dir, relative))
      candidates.push(join(dir, 'rust', 'wasm', 'dsh_tui_diff.wasm'))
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

function load(): DiffWasmExports | undefined {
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
    const exports = instance.exports as DiffWasmExports
    if (
      typeof exports.alloc !== 'function' ||
      typeof exports.dealloc !== 'function' ||
      typeof exports.diff_lines !== 'function' ||
      typeof exports.diff_words !== 'function' ||
      typeof exports.structured_patch !== 'function' ||
      typeof exports.parse_patch !== 'function' ||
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
  exports: DiffWasmExports,
  invoke: (exports: DiffWasmExports, ptr: number, len: number) => number,
  text: string,
): unknown {
  const bytes = encoder.encode(text)
  const ptr = exports.alloc(bytes.byteLength)
  try {
    if (bytes.byteLength > 0) {
      new Uint8Array(exports.memory.buffer, ptr, bytes.byteLength).set(bytes)
    }
    const length = invoke(exports, ptr, bytes.byteLength)
    if (length < 0) return undefined
    const pointer = exports.result_ptr()
    return JSON.parse(
      decoder.decode(new Uint8Array(exports.memory.buffer, pointer, length)),
    ) as unknown
  } finally {
    exports.dealloc(ptr, bytes.byteLength)
  }
}

function parseChanges(raw: unknown): ChangeObject<string>[] | undefined {
  if (!Array.isArray(raw)) return undefined
  const changes: ChangeObject<string>[] = []
  for (const item of raw) {
    if (item === null || typeof item !== 'object' || Array.isArray(item)) return undefined
    const record = item as Record<string, unknown>
    const count = record['count']
    const added = record['added']
    const removed = record['removed']
    const value = record['value']
    if (
      typeof count !== 'number' ||
      typeof added !== 'boolean' ||
      typeof removed !== 'boolean' ||
      typeof value !== 'string'
    ) {
      return undefined
    }
    changes.push({ count, added, removed, value })
  }
  return changes
}

function parseChangesPayload(raw: unknown): ChangeObject<string>[] | undefined {
  if (raw === null || typeof raw !== 'object' || Array.isArray(raw)) return undefined
  const record = raw as Record<string, unknown>
  if (record['aborted'] === true) return undefined
  return parseChanges(record['changes'])
}

function diffWithRust(kind: 'lines' | 'words', oldStr: string, newStr: string): ChangeObject<string>[] | undefined {
  const exports = load()
  if (exports === undefined) return undefined
  try {
    const raw = callBytes(
      exports,
      kind === 'lines'
        ? (exp, ptr, len) => exp.diff_lines(ptr, len)
        : (exp, ptr, len) => exp.diff_words(ptr, len),
      JSON.stringify({ old: oldStr, new: newStr }),
    )
    return parseChangesPayload(raw)
  } catch {
    return undefined
  }
}

export function diffLines(oldStr: string, newStr: string): ChangeObject<string>[] {
  return diffWithRust('lines', oldStr, newStr) ?? JsDiff.diffLines(oldStr, newStr)
}

export function diffWords(oldStr: string, newStr: string): ChangeObject<string>[] {
  return diffWithRust('words', oldStr, newStr) ?? JsDiff.diffWords(oldStr, newStr)
}

export interface StructuredPatchOptions {
  readonly context?: number
  readonly maxEditLength?: number
  readonly timeout?: number
}

function parseStructuredPatch(raw: unknown): JsStructuredPatch | undefined {
  if (raw === null || typeof raw !== 'object' || Array.isArray(raw)) return undefined
  const record = raw as Record<string, unknown>
  const oldFileName = record['oldFileName']
  const newFileName = record['newFileName']
  const oldHeader = record['oldHeader']
  const newHeader = record['newHeader']
  const rawHunks = record['hunks']
  if (
    typeof oldFileName !== 'string' ||
    typeof newFileName !== 'string' ||
    (oldHeader !== undefined && typeof oldHeader !== 'string') ||
    (newHeader !== undefined && typeof newHeader !== 'string') ||
    !Array.isArray(rawHunks)
  ) {
    return undefined
  }
  const hunks: JsStructuredPatch['hunks'] = []
  for (const item of rawHunks) {
    if (item === null || typeof item !== 'object' || Array.isArray(item)) return undefined
    const hunk = item as Record<string, unknown>
    const oldStart = hunk['oldStart']
    const oldLines = hunk['oldLines']
    const newStart = hunk['newStart']
    const newLines = hunk['newLines']
    const rawLines = hunk['lines']
    if (
      typeof oldStart !== 'number' ||
      typeof oldLines !== 'number' ||
      typeof newStart !== 'number' ||
      typeof newLines !== 'number' ||
      !Array.isArray(rawLines) ||
      !rawLines.every(line => typeof line === 'string')
    ) {
      return undefined
    }
    hunks.push({
      oldStart,
      oldLines,
      newStart,
      newLines,
      lines: rawLines as string[],
    })
  }
  return {
    oldFileName,
    newFileName,
    oldHeader: oldHeader as string | undefined,
    newHeader: newHeader as string | undefined,
    hunks,
  }
}

export function structuredPatch(
  oldFileName: string,
  newFileName: string,
  oldStr: string,
  newStr: string,
  oldHeader?: string,
  newHeader?: string,
  options?: StructuredPatchOptions,
): JsStructuredPatch | undefined {
  const exports = load()
  if (exports !== undefined) {
    try {
      const raw = callBytes(
        exports,
        (exp, ptr, len) => exp.structured_patch(ptr, len),
        JSON.stringify({
          oldFileName,
          newFileName,
          oldStr,
          newStr,
          oldHeader,
          newHeader,
          context: options?.context,
          maxEditLength: options?.maxEditLength,
          timeout: options?.timeout,
        }),
      )
      if (raw !== null && typeof raw === 'object' && !Array.isArray(raw)) {
        const record = raw as Record<string, unknown>
        if (record['aborted'] === true) return undefined
        const patch = parseStructuredPatch(record['patch'])
        if (patch !== undefined) return patch
      }
    } catch {
      // Fall through to the jsdiff implementation.
    }
  }
  return JsDiff.structuredPatch(
    oldFileName,
    newFileName,
    oldStr,
    newStr,
    oldHeader,
    newHeader,
    options,
  )
}

function parseParsedPatch(raw: unknown): JsStructuredPatch[] | undefined {
  if (!Array.isArray(raw)) return undefined
  const files: JsStructuredPatch[] = []
  for (const item of raw) {
    const patch = parseStructuredPatch(item)
    if (patch === undefined) return undefined
    const record = item as Record<string, unknown>
    if (typeof record['index'] === 'string') {
      (patch as JsStructuredPatch & { index?: string }).index = record['index']
    }
    files.push(patch)
  }
  return files
}

export function parsePatch(uniDiff: string): JsStructuredPatch[] {
  const exports = load()
  if (exports !== undefined) {
    try {
      const raw = callBytes(
        exports,
        (exp, ptr, len) => exp.parse_patch(ptr, len),
        uniDiff,
      )
      const parsed = parseParsedPatch(raw)
      if (parsed !== undefined) return parsed
    } catch {
      // Fall through to the jsdiff implementation, which reports parse errors.
    }
  }
  return JsDiff.parsePatch(uniDiff)
}
