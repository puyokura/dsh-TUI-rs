/**
 * Optional Rust/WebAssembly accelerator for the LaTeX renderer.
 *
 * The Rust crate (rust/crates/dsh-tui-math) exports a small linear-memory ABI:
 * `alloc`, `dealloc`, `render_latex(ptr, len, display) -> length | -1`, and
 * `result_ptr`. Returns undefined when the wasm module is unavailable, null
 * when the expression is unsupported, or the rendered string.
 */
import { existsSync, readFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

interface MathWasmExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory
  alloc(size: number): number
  dealloc(ptr: number, size: number): void
  render_latex(ptr: number, len: number, display: number): number
  result_ptr(): number
}

type LoaderState =
  | { readonly kind: 'unchecked' }
  | { readonly kind: 'ready'; readonly exports: MathWasmExports }
  | { readonly kind: 'unavailable' }

let state: LoaderState = { kind: 'unchecked' }
const encoder = new TextEncoder()
const decoder = new TextDecoder()

function findWasm(): string | undefined {
  if (process.env.DSH_TUI_MATH_RUST === '0') return undefined
  const env = process.env.DSH_TUI_MATH_WASM
  if (env !== undefined && env !== '' && existsSync(env)) return env
  const candidates: string[] = []
  const relative = 'rust/target/wasm32-unknown-unknown/release/dsh_tui_math.wasm'
  candidates.push(join(process.cwd(), relative))
  try {
    let dir = dirname(fileURLToPath(import.meta.url))
    for (let depth = 0; depth < 8; depth += 1) {
      candidates.push(join(dir, relative))
      candidates.push(join(dir, 'rust', 'wasm', 'dsh_tui_math.wasm'))
      candidates.push(join(dir, 'dsh_tui_math.wasm'))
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

function load(): MathWasmExports | undefined {
  if (state.kind === 'ready') return state.exports
  if (state.kind === 'unavailable') return undefined
  const path = findWasm()
  if (path === undefined) {
    state = { kind: 'unavailable' }
    return undefined
  }
  try {
    const bytes = readFileSync(path)
    const module = new WebAssembly.Module(bytes)
    const instance = new WebAssembly.Instance(module, {})
    const exports = instance.exports as unknown as MathWasmExports
    if (typeof exports.alloc !== 'function' || typeof exports.render_latex !== 'function') {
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

export function renderLatexWasm(source: string, display: boolean): string | null | undefined {
  const exports = load()
  if (exports === undefined) return undefined
  const input = encoder.encode(source)
  const ptr = exports.alloc(input.length)
  new Uint8Array(exports.memory.buffer).set(input, ptr)
  const length = exports.render_latex(ptr, input.length, display ? 1 : 0)
  exports.dealloc(ptr, input.length)
  if (length < 0) return null
  const result = exports.result_ptr()
  const out = new Uint8Array(exports.memory.buffer, result, length)
  return decoder.decode(out)
}
