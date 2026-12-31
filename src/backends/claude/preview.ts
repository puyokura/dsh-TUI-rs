/** Conservative local history preview; never starts the SDK or an agent. */
import { closeSync, fstatSync, openSync, readdirSync, readSync, statSync } from 'node:fs'
import { isAbsolute, join } from 'node:path'
import type { SessionPreview } from '../../agent/backend.js'
import { sessionPreview } from '../../agent/session-preview.js'
import { parseJsonl, type JsonRecord } from '../shared/jsonl.js'
import { rec, str } from './narrow.js'
import { claudeTranscriptHasConversation, replayClaudeTranscript } from './replay.js'
import { claudeConfigDir, isCompactBoundary, MAX_TRANSCRIPT_BYTES, olderSlice, preservedUuids } from './transcript-file.js'

/** A duplicate or uninspectable candidate cannot establish a unique file. */
function uniqueTranscript(sessionId: string): string | undefined {
  if (!/^[A-Za-z0-9][A-Za-z0-9._-]*$/u.test(sessionId)) return undefined
  const configDir = claudeConfigDir(process.env)
  if (!isAbsolute(configDir)) return undefined
  const projects = join(configDir, 'projects')
  let directories: string[]
  try {
    directories = readdirSync(projects, { withFileTypes: true }).filter(entry => entry.isDirectory()).map(entry => entry.name)
  } catch {
    return undefined
  }
  let found: string | undefined
  for (const directory of directories) {
    const path = join(projects, directory, `${sessionId}.jsonl`)
    let stats
    try {
      stats = statSync(path, { throwIfNoEntry: false })
    } catch (error) {
      return undefined
    }
    if (stats === undefined || !stats.isFile()) continue
    if (found !== undefined) return undefined
    found = path
  }
  return found
}

/** Selected-file I/O errors propagate. A size change or partial JSONL declines
 * the snapshot. The extra byte detects growth without an unbounded read. */
function readPreviewRaw(path: string): string | undefined {
  const fd = openSync(path, 'r')
  try {
    const size = fstatSync(fd).size
    if (size > MAX_TRANSCRIPT_BYTES) return undefined
    const bytes = Buffer.alloc(size + 1)
    let used = 0
    while (used < bytes.length) {
      const count = readSync(fd, bytes, used, bytes.length - used, used)
      if (count === 0) break
      used += count
    }
    if (used !== size) return undefined
    return bytes.subarray(0, used).toString('utf8')
  } finally {
    closeSync(fd)
  }
}

const main = (entry: JsonRecord): boolean => (entry.type === 'user' || entry.type === 'assistant')
  && entry.isSidechain !== true && entry.parent_tool_use_id == null

/** Require one complete mainline. Unknown forks, missing links and cycles are
 * unavailable; file order or timestamps do not choose between branch leaves. */
function visibleChain(entries: readonly JsonRecord[]): { entries: readonly JsonRecord[]; omitted: readonly JsonRecord[] } | undefined {
  const byUuid = new Map<string, JsonRecord>()
  const mainEntries: JsonRecord[] = []
  let previousUuid: string | null = null
  let linear = true
  for (const entry of entries) {
    const uuid = str(entry.uuid)
    const isMain = main(entry)
    if (isMain && (uuid === undefined || uuid === '' || (entry.type === 'assistant' && !str(rec(entry.message)?.id)))) return undefined
    if (uuid === undefined || uuid === '') continue
    const size = byUuid.size
    byUuid.set(uuid, entry)
    if (byUuid.size === size) return undefined
    if (isMain) {
      if (linear) {
        if (entry.parentUuid !== previousUuid) linear = false
        else previousUuid = uuid
      }
      mainEntries.push(entry)
    }
  }
  if (mainEntries.length === 0) return entries.length === 0 ? { entries: [], omitted: [] } : undefined

  // A straight main chain in file order needs none of the branch, bridge or
  // cycle index: every message except the first points at its predecessor.
  if (linear && !isCompactBoundary(mainEntries[0]!)) {
    return { entries: mainEntries, omitted: [] }
  }
  const messages = new Map<string, JsonRecord>()
  for (const entry of mainEntries) messages.set(str(entry.uuid)!, entry)

  const parents = new Map<string, string | null>()
  const referenced = new Set<string>()
  const bridges = new Map<string, string | null>()
  for (const [uuid, entry] of messages) {
    let parent: unknown = entry.parentUuid
    let preceding: string | null
    if (typeof parent === 'string' && parent !== uuid && messages.has(parent)) {
      preceding = parent
    } else if (parent === null) {
      preceding = null
    } else {
      const visited = new Set<string>([uuid])
      const path: string[] = []
      while (parent !== null) {
        if (typeof parent !== 'string' || visited.has(parent)) return undefined
        visited.add(parent)
        const ancestor = byUuid.get(parent)
        if (ancestor === undefined || ancestor.isSidechain === true || ancestor.parent_tool_use_id != null) return undefined
        if (messages.has(parent)) break
        if (bridges.has(parent)) { parent = bridges.get(parent)!; break }
        path.push(parent)
        parent = isCompactBoundary(ancestor) && ancestor.parentUuid === null
          ? ancestor.logicalParentUuid ?? null : ancestor.parentUuid
      }
      preceding = parent as string | null
      for (const bridge of path) bridges.set(bridge, preceding)
    }
    parents.set(uuid, preceding)
    if (preceding !== null) referenced.add(preceding)
  }
  let tail: string | undefined
  for (const uuid of messages.keys()) {
    if (referenced.has(uuid)) continue
    if (tail !== undefined) return undefined
    tail = uuid
  }
  if (tail === undefined) return undefined
  let steps = 0
  let cursor: string | null = tail
  while (cursor !== null) {
    steps += 1
    if (steps > messages.size) return undefined
    cursor = parents.get(cursor) ?? null
  }
  if (steps !== messages.size) return undefined

  if (bridges.size > 0) {
    const current = new Set<string>()
    let entry: JsonRecord | undefined = byUuid.get(tail)
    while (entry !== undefined) {
      const uuid = str(entry.uuid)!
      if (current.has(uuid)) return undefined
      current.add(uuid)
      if (entry.parentUuid === null) break
      if (typeof entry.parentUuid !== 'string') return undefined
      entry = byUuid.get(entry.parentUuid)
    }
    if (entry === undefined) return undefined
    if (isCompactBoundary(entry)) {
      const meta = rec(entry.compactMetadata)
      if (entry.compactMetadata === undefined && entry.compact_metadata !== undefined) return undefined
      const listed = rec(meta?.preservedMessages)
      const segment = rec(meta?.preservedSegment)
      if (meta?.preservedMessages !== undefined && (!Array.isArray(listed?.uuids) || !listed.uuids.every(id => typeof id === 'string'))) return undefined
      const preserved = preservedUuids(entry, byUuid)
      if (meta?.preservedSegment !== undefined && (segment === undefined || !str(segment.headUuid) || !str(segment.tailUuid) || preserved.length === 0)) return undefined
      if (new Set(preserved).size !== preserved.length || preserved.some(uuid => !messages.has(uuid) || current.has(uuid))) return undefined
      if (preserved.length > 0) {
        // olderSlice's anchor contract is the recorded camel-case metadata.
        if (meta === undefined) return undefined
        const anchor = str(listed?.anchorUuid) ?? str(segment?.anchorUuid)
        if (anchor !== undefined ? !current.has(anchor) || !messages.has(anchor)
          : ![...current].some(uuid => byUuid.get(uuid)?.isCompactSummary === true)) return undefined
      }
    }
  }
  // Never apply the older-history default 1000-entry cut before event replay.
  const visible = olderSlice(byUuid, { end: tail, exclude: new Set() }, Number.MAX_SAFE_INTEGER).entries
  const omitted: JsonRecord[] = []
  if (bridges.size > 0) {
    const shown = new Set<string>()
    for (const item of visible) {
      const uuid = str(item.uuid)
      if (uuid !== undefined) shown.add(uuid)
    }
    for (const [uuid, value] of messages) {
      if (!shown.has(uuid)) omitted.push(value)
    }
  }
  return { entries: visible, omitted }
}

export function previewClaudeSession(sessionId: string, cwd: string, limit: number): SessionPreview | undefined {
  const path = uniqueTranscript(sessionId)
  if (path === undefined) return undefined
  const raw = readPreviewRaw(path)
  if (raw === undefined) return undefined
  const empty = !/\S/.test(raw)
  const parsed = empty ? { records: [] as readonly JsonRecord[], badLines: 0 } : parseJsonl(raw)
  if (parsed.badLines !== 0 || (parsed.records.length === 0 && !empty)) return undefined
  const chain = visibleChain(parsed.records)
  if (chain === undefined) return undefined
  const directory = str(chain.entries.at(-1)?.cwd) || cwd
  const replay = replayClaudeTranscript(chain.entries, { cwd: directory })
  const calls = new Set<string>()
  const settled = new Set<string>()
  for (const event of replay.events) {
    if (event.type === 'tool.call') {
      if (calls.has(event.callId)) return undefined
      calls.add(event.callId)
    } else if (event.type === 'tool.result') {
      // Compaction can retain a result whose call is no longer present.
      if (!calls.has(event.callId) || settled.has(event.callId)) return undefined
      settled.add(event.callId)
    }
  }
  const hasEarlier = claudeTranscriptHasConversation(chain.omitted, { cwd: directory })
  return sessionPreview(replay.events, limit, hasEarlier)
}
