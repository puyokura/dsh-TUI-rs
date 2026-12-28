/**
 * Optional Rust/WebAssembly accelerator for offline Codex rollout projection.
 *
 * The Rust crate (rust/crates/dsh-tui-session) parses the whole JSONL rollout,
 * validates the session metadata and materializes the active turns/items;
 * Node still selects the file and decompresses `.zst`. Returns undefined when
 * the wasm module is unavailable, null when the rollout is unsupported, or
 * the projected turns and cwd.
 */
import { existsSync, readFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

interface SessionWasmExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory
  alloc(size: number): number
  dealloc(ptr: number, size: number): void
  codex_preview(ptr: number, len: number, sessionPtr: number, sessionLen: number): number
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
      typeof exports.codex_preview !== 'function' ||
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

export interface CodexRustProjection {
  readonly cwd: string
  readonly turns: readonly unknown[]
}

export function codexTurnsFromRust(raw: string, sessionId: string): CodexRustProjection | null | undefined {
  const exports = load()
  if (exports === undefined) return undefined
  const text = encoder.encode(raw)
  const sid = encoder.encode(sessionId)
  const textPtr = exports.alloc(text.byteLength)
  const sidPtr = exports.alloc(sid.byteLength)
  try {
    if (text.byteLength > 0) new Uint8Array(exports.memory.buffer, textPtr, text.byteLength).set(text)
    if (sid.byteLength > 0) new Uint8Array(exports.memory.buffer, sidPtr, sid.byteLength).set(sid)
    const length = exports.codex_preview(textPtr, text.byteLength, sidPtr, sid.byteLength)
    if (length < 0) return undefined
    const pointer = exports.result_ptr()
    const result = new Uint8Array(exports.memory.buffer, pointer, length)
    const parsed: unknown = JSON.parse(decoder.decode(result))
    if (parsed === null) return null
    if (typeof parsed !== 'object' || Array.isArray(parsed)) return undefined
    const record = parsed as Record<string, unknown>
    if (typeof record['cwd'] !== 'string' || !Array.isArray(record['turns'])) return undefined
    return { cwd: record['cwd'], turns: record['turns'] }
  } catch {
    return undefined
  } finally {
    exports.dealloc(textPtr, text.byteLength)
    exports.dealloc(sidPtr, sid.byteLength)
  }
}
