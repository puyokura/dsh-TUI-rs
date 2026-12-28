#!/usr/bin/env node
/**
 * Copy the built Rust artifacts into lib/rust so they ship inside the npm
 * package and resolve relative to the installed package root:
 *
 *   lib/rust/wasm/dsh_tui_*.wasm
 *   lib/rust/bin/dsh-tui-image-<platform>-<arch>
 *
 * When the artifacts are absent, try an incremental build first. A machine
 * without the Rust toolchain still compiles successfully and falls back to
 * the TypeScript implementations; `verify:package` rejects a tarball that
 * lacks the packaged artifacts.
 */
import { chmodSync, copyFileSync, existsSync, mkdirSync, readdirSync, statSync } from 'node:fs'
import { spawnSync } from 'node:child_process'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..')
const wasmDir = join(root, 'lib', 'rust', 'wasm')
const binDir = join(root, 'lib', 'rust', 'bin')
const wasmSourceDir = join(root, 'rust', 'target', 'wasm32-unknown-unknown', 'release')
const binarySource = join(root, 'rust', 'target', 'release', process.platform === 'win32' ? 'dsh-tui-image.exe' : 'dsh-tui-image')
const wasmNames = [
  'dsh_tui_ansi.wasm',
  'dsh_tui_bmp.wasm',
  'dsh_tui_diff.wasm',
  'dsh_tui_markdown.wasm',
  'dsh_tui_math.wasm',
  'dsh_tui_session.wasm',
  'dsh_tui_width.wasm',
  'dsh_tui_yoga.wasm',
]
const binaryName = `dsh-tui-image-${process.platform}-${process.arch}${process.platform === 'win32' ? '.exe' : ''}`

const missing = () => [
  ...wasmNames.filter(name => !existsSync(join(wasmSourceDir, name))),
  ...(existsSync(binarySource) ? [] : [process.platform === 'win32' ? 'dsh-tui-image.exe' : 'dsh-tui-image']),
]

const build = spawnSync(process.execPath, [join(root, 'scripts', 'build-rust.mjs'), '--if-needed'], {
  cwd: root,
  stdio: 'inherit',
})
if (build.status !== 0 && build.status !== null) process.exit(build.status)

const stillMissing = missing()
if (stillMissing.length > 0) {
  console.warn(
    `copy-rust-artifacts: missing ${stillMissing.join(', ')}; ` +
      'lib/rust will be incomplete and the package will use TS fallbacks',
  )
  process.exit(0)
}

mkdirSync(wasmDir, { recursive: true })
mkdirSync(binDir, { recursive: true })
for (const name of wasmNames) {
  copyFileSync(join(wasmSourceDir, name), join(wasmDir, name))
}
const binaryDest = join(binDir, binaryName)
copyFileSync(binarySource, binaryDest)
if (process.platform !== 'win32') chmodSync(binaryDest, 0o755)

const wasmBytes = readdirSync(wasmDir).reduce((total, name) => total + statSync(join(wasmDir, name)).size, 0)
console.log(`copy-rust-artifacts OK: ${wasmNames.length} wasm (${(wasmBytes / 1024 / 1024).toFixed(2)} MiB) + ${binaryName}`)
