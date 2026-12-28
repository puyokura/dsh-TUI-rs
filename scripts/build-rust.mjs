#!/usr/bin/env node
/**
 * Build the Rust backends used by the TUI.
 *
 * Produces the WASM modules under rust/target/wasm32-unknown-unknown/release
 * and the native Sixel helper at rust/target/release/dsh-tui-image. The copy
 * step (`copy-rust-artifacts.mjs`) packages them into lib/rust for npm.
 *
 * Flags:
 *   --if-needed   Skip when every artifact already exists (used by compile);
 *                 also exit 0 when the Rust toolchain/target is unavailable.
 */
import { spawnSync } from 'node:child_process'
import { existsSync, readdirSync, statSync, writeFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..')
const manifest = join(root, 'rust', 'Cargo.toml')
const target = 'wasm32-unknown-unknown'
const wasmCrates = [
  'dsh-tui-math',
  'dsh-tui-session',
  'dsh-tui-markdown',
  'dsh-tui-ansi',
  'dsh-tui-diff',
  'dsh-tui-yoga',
  'dsh-tui-width',
  'dsh-tui-bmp',
]
const wasmArtifacts = [
  'dsh_tui_math.wasm',
  'dsh_tui_session.wasm',
  'dsh_tui_markdown.wasm',
  'dsh_tui_ansi.wasm',
  'dsh_tui_diff.wasm',
  'dsh_tui_yoga.wasm',
  'dsh_tui_width.wasm',
  'dsh_tui_bmp.wasm',
].map(name => join(root, 'rust', 'target', target, 'release', name))
const binaryArtifact = join(root, 'rust', 'target', 'release', process.platform === 'win32' ? 'dsh-tui-image.exe' : 'dsh-tui-image')
const buildStamp = join(root, 'rust', 'target', '.dsh-tui-build-stamp')
const ifNeeded = process.argv.includes('--if-needed')

function run(command, args, options = {}) {
  return spawnSync(command, args, {
    cwd: root,
    stdio: options.capture ? ['ignore', 'pipe', 'pipe'] : 'inherit',
    encoding: 'utf8',
    ...options,
  })
}

function hasCommand(command, args) {
  return run(command, args, { capture: true }).status === 0
}

function skip(message) {
  if (ifNeeded) {
    console.warn(`build-rust: ${message} (skipping; Rust backends will use the TS fallback)`)
    process.exit(0)
  }
  console.error(`build-rust: ${message}`)
  process.exit(1)
}

function newestSourceMtime(path) {
  const stats = statSync(path)
  if (!stats.isDirectory()) return stats.mtimeMs
  let newest = stats.mtimeMs
  for (const name of readdirSync(path)) {
    newest = Math.max(newest, newestSourceMtime(join(path, name)))
  }
  return newest
}

const artifacts = [...wasmArtifacts, binaryArtifact]
if (ifNeeded && artifacts.every(path => existsSync(path))) {
  const newestSource = Math.max(
    newestSourceMtime(manifest),
    newestSourceMtime(join(root, 'rust', 'Cargo.lock')),
    newestSourceMtime(join(root, 'rust', 'src')),
    newestSourceMtime(join(root, 'rust', 'crates')),
    newestSourceMtime(join(root, 'rust', 'vendor')),
  )
  if (existsSync(buildStamp) && newestSource <= statSync(buildStamp).mtimeMs) process.exit(0)
}

if (!hasCommand('cargo', ['--version'])) {
  skip('cargo was not found; install the Rust toolchain to build the native backends')
}

if (hasCommand('rustup', ['--version'])) {
  const installed = run('rustup', ['target', 'list', '--installed'], { capture: true })
  const targets = `${installed.stdout ?? ''}\n${installed.stderr ?? ''}`
  if (!targets.split(/\r?\n/u).some(line => line.trim() === target)) {
    skip(`Rust target ${target} is not installed; run \`rustup target add ${target}\``)
  }
}

const wasm = run('cargo', [
  'build',
  '--release',
  '--manifest-path',
  manifest,
  '--target',
  target,
  ...wasmCrates.flatMap(crate => ['-p', crate]),
])
if (wasm.status !== 0) process.exit(wasm.status ?? 1)

const binary = run('cargo', [
  'build',
  '--release',
  '--manifest-path',
  manifest,
  '--bin',
  'dsh-tui-image',
])
if (binary.status !== 0) process.exit(binary.status ?? 1)

const missing = artifacts.filter(path => !existsSync(path))
if (missing.length > 0) {
  console.error(`build-rust: build finished but artifacts are missing:\n${missing.map(path => `  ${path}`).join('\n')}`)
  process.exit(1)
}
writeFileSync(buildStamp, `${new Date().toISOString()}\n`)
console.log(`build-rust OK: ${wasmArtifacts.length} wasm + dsh-tui-image`)
