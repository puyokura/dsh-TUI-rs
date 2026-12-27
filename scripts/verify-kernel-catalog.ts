/**
 * The kernel catalog with the registry behind it (P0 D1/D2/D5): the entry list
 * is the registry's, in declaration order; names come from the manifests; only a
 * backend whose detection says `stale` reads "too old"; and the two-stage parse
 * (syntax, then membership) keeps every unknown value on the dsh fallback.
 *
 * Run: node --import tsx/esm scripts/verify-kernel-catalog.ts
 */
import assert from 'node:assert/strict'
import { buildKernelCatalog, kernelEntriesOf, kernelSubtitle } from '../src/components/kernelCatalog.js'
import type { KernelOption } from '../src/components/kernelCatalog.js'
import { setLang, t } from '../src/i18n.js'
import { isBackendIdSyntax } from '../src/agent/backend-manifest.js'
import { BUILTIN_BACKEND_IDS, parseBackendId, resolveRememberedBackend, resolveResumeTarget } from '../src/kernelPrefs.js'
import { normalizeBackendChoice } from '../src/dsh-adapter/index.js'
import { isRegisteredBackend, listBackends, parseBackendChoice } from '../src/dsh-adapter/backend-registry.js'
import { installSurfaceFor } from '../src/dsh-adapter/backends.js'

setLang('en')
let passed = 0
const check = (label: string, ok: boolean, detail?: unknown): void => {
  assert.ok(ok, detail === undefined ? label : `${label}: ${JSON.stringify(detail)}`)
  passed += 1
  console.log(`PASS ${label}`)
}

// ── The registry is the single source of "which backends exist" ──────────────
const backends = listBackends()
const backendOf = (id: string) => backends.find(entry => entry.id === id)
const dsh = backendOf('dsh')
const agy = backendOf('acp-agy')
const agyLabel = agy?.manifest.label
check('the seed is dsh and every built-in manifest is registered',
  backends[0]?.id === 'dsh' && BUILTIN_BACKEND_IDS.every(id => backendOf(id) !== undefined), backends.map(entry => entry.id))
check('dsh: in-tree, always available, and not an AgentBackend (no loader)',
  dsh?.manifest.inTree === true && dsh.manifest.alwaysAvailable === true && dsh.load === undefined)
check('acp-agy: label, short name and loader come from the built-in ACP manifest',
  agyLabel?.kind === 'literal' && agyLabel.text === 'Antigravity (ACP)'
    && agy?.manifest.shortLabel === 'Antigravity' && agy?.manifest.unloadExport === undefined && agy?.load !== undefined)
const installableIds = backends.filter(entry => entry.installable).map(entry => entry.id)
const recipeIds = backends.filter(entry => entry.manifest.install !== undefined).map(entry => entry.id)
check('no in-tree backend is host-installable or declares an install recipe',
  installableIds.length === 0 && recipeIds.length === 0)
check('the host wizard has no install surface for built-in backends',
  installSurfaceFor('acp-agy') === undefined && installSurfaceFor('codex') === undefined && installSurfaceFor('claude') === undefined)

// ── The two-stage parse: syntax, then membership (D1) ────────────────────────
check('syntax gate passes a plugin-shaped id, the registry gate does not',
  isBackendIdSyntax('acme-agent') && parseBackendId(' Acme-Agent ') === 'acme-agent'
    && !isRegisteredBackend('acme-agent') && parseBackendChoice('acme-agent') === undefined)
check('acp-agy is a registered id; --backend / DSH_TUI_BACKEND accept it (case-insensitive)',
  isRegisteredBackend('acp-agy') && normalizeBackendChoice(' Acp-Agy ') === 'acp-agy' && resolveRememberedBackend({ envRaw: 'acp-agy' }) === 'acp-agy')
check('an uninstalled-but-well-formed DSH_TUI_BACKEND falls back to dsh, never the memory',
  resolveRememberedBackend({ envRaw: 'acme-agent', memory: 'acp-agy' }) === 'acme-agent'
    && resolveRememberedBackend({ envRaw: 'acme-agent', envKnown: isRegisteredBackend, memory: 'acp-agy' }) === 'dsh'
    && resolveRememberedBackend({ envRaw: 'Acme Agent', envKnown: isRegisteredBackend, memory: 'acp-agy' }) === 'dsh')

// ── A derived resume target belongs to the backend it came from ───────────────
const targetOf = (input: Parameters<typeof resolveResumeTarget>[0]) => resolveResumeTarget(input)
const usable = targetOf({ sessionId: 'acp-1', sourceBackend: 'acp-agy', backendChoice: 'acp-agy' })
check('R2: a marked target is usable when its source is the backend this boot landed on',
  usable.kind === 'usable' && usable.sessionId === 'acp-1')
const revoked = targetOf({ sessionId: 'acp-2', sourceBackend: 'acp-gemini', backendChoice: 'dsh' })
check('R2: a marked target from another backend is revoked with its source, never usable',
  revoked.kind === 'revoked' && revoked.from === 'acp-gemini' && revoked.fatal
    && targetOf({ sessionId: 'dsh-1', sourceBackend: 'dsh', backendChoice: 'acp-agy' }).kind === 'revoked')
check('R2: an unmarked target (--resume <id>, a Config row) is never revoked here',
  targetOf({ sessionId: 'typed-1', backendChoice: 'dsh' }).kind === 'usable')
check('R2: a blank target is no target, marked or not',
  targetOf({ sessionId: '   ', sourceBackend: 'acp-agy', backendChoice: 'dsh' }).kind === 'none'
    && targetOf({ backendChoice: 'dsh' }).kind === 'none')

const entries = kernelEntriesOf(backends)
const entryOf = (id: string) => entries.find(entry => entry.id === id)
check('the projection carries the manifest names the picker paints',
  entryOf('dsh')?.shortLabel === 'DSH' && entryOf('acp-agy')?.shortLabel === 'Antigravity'
    && entryOf('acp-agy')?.label.kind === 'literal' && entryOf('acp-agy')?.alwaysAvailable === false
    && entryOf('acp-agy')?.installable === false && entryOf('acp-agy')?.acp === true)

// ── Rows ─────────────────────────────────────────────────────────────────────
const rowOf = (options: readonly KernelOption[], id: string) => options.find(option => option.id === id)
const probing = buildKernelCatalog({ current: 'dsh', entries, canInstallSdk: true })
check('probing: dsh selectable, the others dim and "checking"',
  rowOf(probing, 'dsh')?.selectable === true && probing.filter(option => option.id !== 'dsh').every(option => !option.selectable && option.reasonKey === 'kernel-probing'))

const ready = buildKernelCatalog({
  current: 'acp-agy', entries, dshVersion: '0.2.0',
  statuses: { 'acp-agy': { installed: true, auth: 'ok', version: '1.2.3' } },
})
const agyRow = rowOf(ready, 'acp-agy')!
check('ready: ACP entry selectable, current, bare version', agyRow.selectable && agyRow.current && agyRow.version === '1.2.3' && kernelSubtitle(agyRow, key => t(key)) === '1.2.3')

const missing = buildKernelCatalog({ current: 'dsh', entries, canInstallSdk: true, statuses: { 'acp-agy': { installed: false } } })
check('not installed: an ACP preset stays a dead-end row with no install wizard',
  rowOf(missing, 'acp-agy')?.installable === undefined && rowOf(missing, 'acp-agy')?.reasonKey === 'kernel-unavailable-not-installed'
    && rowOf(missing, 'acp-agy')?.selectable === false && rowOf(missing, 'acp-agy')?.acp === true)

// Too old: the *detection* says so (`stale`), not an id comparison in the UI —
// a version without the flag is an ordinary install miss (D5-2).
const tooOld = buildKernelCatalog({
  current: 'dsh', entries, canInstallSdk: true,
  statuses: { 'acp-agy': { installed: false, stale: true, version: '0.100.0', hint: 'upgrade agy' } },
})
check('too old: dim, "too old" reason and the upgrade hint carried',
  rowOf(tooOld, 'acp-agy')?.selectable === false && rowOf(tooOld, 'acp-agy')?.reasonKey === 'kernel-unavailable-too-old'
    && rowOf(tooOld, 'acp-agy')?.hint === 'upgrade agy', rowOf(tooOld, 'acp-agy'))
const versionOnly = buildKernelCatalog({
  current: 'dsh', entries, canInstallSdk: true,
  statuses: { 'acp-agy': { installed: false, version: '0.100.0' } },
})
check('a version without `stale` is not "too old"', rowOf(versionOnly, 'acp-agy')?.reasonKey === 'kernel-unavailable-not-installed', rowOf(versionOnly, 'acp-agy'))

const signedOut = buildKernelCatalog({
  current: 'dsh', entries,
  statuses: { 'acp-agy': { installed: true, auth: 'missing' }, 'acp-gemini': { installed: true, auth: 'missing', loginInSession: true } },
})
check('signed out: still selectable with no dim reason',
  rowOf(signedOut, 'acp-agy')?.selectable === true && rowOf(signedOut, 'acp-agy')?.reasonKey === undefined && rowOf(signedOut, 'acp-agy')?.noteKey === undefined)
check('signed out + loginInSession: selectable with a "sign in after start" note',
  rowOf(signedOut, 'acp-gemini')?.selectable === true && rowOf(signedOut, 'acp-gemini')?.reasonKey === undefined
    && rowOf(signedOut, 'acp-gemini')?.noteKey === 'kernel-login-in-session'
    && kernelSubtitle(rowOf(signedOut, 'acp-gemini')!, key => t(key)) === t('kernel-login-in-session'))

const unknownAuth = buildKernelCatalog({ current: 'dsh', entries, statuses: { 'acp-agy': { installed: true, auth: 'unknown', version: '1.2.3' } } })
check('auth unknown (a keychain): selectable, no note', rowOf(unknownAuth, 'acp-agy')?.selectable === true && rowOf(unknownAuth, 'acp-agy')?.noteKey === undefined)

console.log(`\nverify-kernel-catalog OK (${passed} checks)`)
