/**
 * Shared loader for dsh_tui_session.wasm. Feature bridges keep their own
 * typed export validation; this module owns only path discovery and module
 * instantiation.
 */
import { existsSync, readFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

type LoaderState =
  | { readonly kind: 'unchecked' }
  | { readonly kind: 'ready'; readonly exports: WebAssembly.Exports }
  | { readonly kind: 'unavailable' }

let state: LoaderState = { kind: 'unchecked' }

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

export function loadSessionWasm<T extends WebAssembly.Exports>(): T | undefined {
  if (state.kind === 'unchecked') {
    const path = findWasm()
    if (path === undefined) {
      state = { kind: 'unavailable' }
    } else {
      try {
        const module = new WebAssembly.Module(readFileSync(path))
        const instance = new WebAssembly.Instance(module, {})
        state = { kind: 'ready', exports: instance.exports }
      } catch {
        state = { kind: 'unavailable' }
      }
    }
  }
  return state.kind === 'ready' ? state.exports as T : undefined
}
