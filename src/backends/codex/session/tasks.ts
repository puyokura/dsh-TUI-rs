/** Background terminals have no exit notifications: poll their native inventory. */
import { Buffer } from 'node:buffer'
import type { SessionCapabilities } from '../../../agent/capabilities.js'
import type { AgentEvent } from '../../../agent/events.js'
import { codexText } from '../text.js'
import { arr, errorText, rec, str, type Rec } from '../narrow.js'
import { CLIENT, NOTIFY } from '../protocol/index.js'
import { REAL_CLOCK, rpcCode, RPC_ERROR, type RpcClock } from '../rpc/client.js'
import type { CodexHub } from '../rpc/hub.js'

export const CODEX_TASK_POLL_MS = 2000
export const CODEX_TASK_OUTPUT_BYTES = 64 * 1024
const MAX_TERMINALS = 64 // Codex's native unified-exec inventory bound.
type Terminal = { id: string; itemId: string; command: string; live: boolean; announced: boolean; stopped: boolean; output: BoundedTail; pending: BoundedTail }
function boundedFromBuffer(text: string, bytes: Buffer): { readonly text: string; readonly bytes: number; readonly decoded: boolean } {
  if (bytes.length <= CODEX_TASK_OUTPUT_BYTES) return { text, bytes: bytes.length, decoded: false }
  let offset = bytes.length - CODEX_TASK_OUTPUT_BYTES
  while ((bytes[offset]! & 0xc0) === 0x80) offset += 1
  return { text: bytes.subarray(offset).toString('utf8'), bytes: bytes.length - offset, decoded: true }
}

function tailOf(text: string): { readonly text: string; readonly bytes: number; readonly decoded: boolean } {
  if (text === '') return { text: '', bytes: 0, decoded: false }
  return boundedFromBuffer(text, Buffer.from(text))
}

/** Incremental tail: append small deltas without re-encoding the whole tail. */
class BoundedTail {
  private chunks: { text: string; bytes: number; lone: number }[] = []
  /** First live chunk; trimming advances this instead of shifting every chunk. */
  private head = 0
  private total = 0
  private loneTotal = 0

  clear(): void {
    this.chunks = []
    this.head = 0
    this.total = 0
    this.loneTotal = 0
  }

  isEmpty(): boolean {
    return this.total === 0
  }

  set(text: string): void {
    this.clear()
    if (text === '') return
    const bounded = tailOf(text)
    if (bounded.text === '') return
    const lone = bounded.decoded || bounded.bytes === bounded.text.length || bounded.text.isWellFormed()
      ? 0
      : loneSurrogateCount(bounded.text)
    this.chunks.push({ text: bounded.text, bytes: bounded.bytes, lone })
    this.total = bounded.bytes
    this.loneTotal = lone
  }

  append(text: string): void {
    if (text === '') return
    // A high surrogate at the end of the previous chunk and a low surrogate
    // starting this delta form one 4-byte pair in the concatenated JS string,
    // not two 3-byte replacements. Move the high code unit across the
    // boundary so per-chunk UTF-8 sizes stay exact.
    const last = this.chunks.length > this.head ? this.chunks[this.chunks.length - 1] : undefined
    if (last !== undefined) {
      const low = text.charCodeAt(0)
      const tailEnd = last.text.charCodeAt(last.text.length - 1)
      if (low >= 0xdc00 && low <= 0xdfff && tailEnd >= 0xd800 && tailEnd <= 0xdbff) {
        const high = last.text[last.text.length - 1]!
        last.text = last.text.slice(0, -1)
        last.bytes -= 3
        this.total -= 3
        last.lone -= 1
        this.loneTotal -= 1
        if (last.text === '') {
          this.chunks.pop()
          if (this.chunks.length === this.head) {
            this.chunks = []
            this.head = 0
          }
        }
        text = high + text
      }
    }
    if (text.length > CODEX_TASK_OUTPUT_BYTES) {
      // UTF-8 bytes are never fewer than UTF-16 code units, so this single
      // encode both proves the tail is full and cuts it at a UTF-8 boundary.
      const bounded = boundedFromBuffer(text, Buffer.from(text))
      this.chunks = bounded.text === '' ? [] : [{ text: bounded.text, bytes: bounded.bytes, lone: 0 }]
      this.head = 0
      this.total = bounded.bytes
      this.loneTotal = 0
      return
    }
    const bytes = Buffer.byteLength(text, 'utf8')
    if (bytes > CODEX_TASK_OUTPUT_BYTES) {
      // The new delta alone fills the tail: the previous chunks are displaced
      // and the UTF-8 tail is a fresh flat string (no reference to `text`).
      const bounded = tailOf(text)
      this.chunks = bounded.text === '' ? [] : [{ text: bounded.text, bytes: bounded.bytes, lone: 0 }]
      this.head = 0
      this.total = bounded.bytes
      this.loneTotal = 0
      return
    }
    const lone = bytes === text.length || text.isWellFormed() ? 0 : loneSurrogateCount(text)
    this.chunks.push({ text, bytes, lone })
    this.total += bytes
    this.loneTotal += lone
    if (this.total > CODEX_TASK_OUTPUT_BYTES) this.trim()
  }

  toString(): string {
    const count = this.chunks.length - this.head
    if (count <= 0) return ''
    if (count === 1) return this.chunks[this.head]!.text
    return this.chunks.slice(this.head).map(chunk => chunk.text).join('')
  }

  private trim(): void {
    let excess = this.total - CODEX_TASK_OUTPUT_BYTES
    let index = this.head
    while (excess > 0 && index < this.chunks.length) {
      const chunk = this.chunks[index]!
      if (chunk.bytes <= excess) {
        excess -= chunk.bytes
        this.total -= chunk.bytes
        this.loneTotal -= chunk.lone
        index += 1
        continue
      }
      // Advance by whole UTF-8 characters until at least `excess` bytes are
      // dropped, mirroring `tail`'s continuation-byte skip without encoding
      // the whole remaining chunk.
      const text = chunk.text
      let at = 0
      let dropped = 0
      let droppedLone = 0
      while (at < text.length && dropped < excess) {
        const code = text.charCodeAt(at)
        if (code < 0x80) {
          dropped += 1
          at += 1
          continue
        }
        if (code < 0x800) {
          dropped += 2
          at += 1
          continue
        }
        if (code >= 0xd800 && code <= 0xdfff) {
          if (code <= 0xdbff) {
            const next = at + 1 < text.length ? text.charCodeAt(at + 1) : 0
            if (next >= 0xdc00 && next <= 0xdfff) {
              dropped += 4
              at += 2
              continue
            }
          }
          dropped += 3
          droppedLone += 1
          at += 1
          continue
        }
        dropped += 3
        at += 1
      }
      const remainder = text.slice(at)
      this.total -= dropped
      this.loneTotal -= droppedLone
      if (remainder === '') {
        index += 1
      } else {
        this.chunks[index] = {
          text: remainder,
          bytes: chunk.bytes - dropped,
          lone: chunk.lone - droppedLone,
        }
      }
      excess = 0
    }
    this.head = index
    if (this.head >= this.chunks.length) {
      this.chunks = []
      this.head = 0
      this.total = 0
      this.loneTotal = 0
    } else if (this.head >= 32) {
      this.chunks = this.chunks.slice(this.head)
      this.head = 0
    }
    // `tail` decodes the retained bytes, so lone surrogates in the old string
    // became U+FFFD. Normalize only chunks that actually contain one.
    if (this.loneTotal > 0) {
      for (let at = this.head; at < this.chunks.length; at += 1) {
        const chunk = this.chunks[at]!
        if (chunk.lone > 0) {
          chunk.text = Buffer.from(chunk.text, 'utf8').toString('utf8')
          chunk.lone = 0
        }
      }
      this.loneTotal = 0
    }
    if (this.chunks.length - this.head > 512) {
      this.chunks = [{ text: this.chunks.slice(this.head).map(chunk => chunk.text).join(''), bytes: this.total, lone: 0 }]
      this.head = 0
    }
  }
}

function loneSurrogateCount(text: string): number {
  let count = 0
  for (let index = 0; index < text.length; index += 1) {
    const code = text.charCodeAt(index)
    if (code >= 0xd800 && code <= 0xdbff) {
      const next = index + 1 < text.length ? text.charCodeAt(index + 1) : 0
      if (next >= 0xdc00 && next <= 0xdfff) {
        index += 1
        continue
      }
      count += 1
    } else if (code >= 0xdc00 && code <= 0xdfff) {
      count += 1
    }
  }
  return count
}

export function createCodexTasks(deps: {
  readonly hub: Pick<CodexHub, 'call'>
  threadId(): string
  emit(events: readonly AgentEvent[]): void
  readonly now?: () => number
  readonly clock?: RpcClock
  debug?(message: string): void
}) {
  const clock = deps.clock ?? REAL_CLOCK
  const now = deps.now ?? Date.now
  const terminals = new Map<string, Terminal>()
  let enabled = true
  let closed = false
  let generation = 0
  let timer: unknown
  let outputTimer: unknown
  let inFlight: Promise<void> | undefined
  const byItemId = new Map<string, Terminal>()
  const indexItem = (entry: Terminal): void => {
    if (entry.itemId !== '' && !byItemId.has(entry.itemId)) byItemId.set(entry.itemId, entry)
  }
  const unindexItem = (entry: Terminal): void => {
    const itemId = entry.itemId
    if (itemId === '' || byItemId.get(itemId) !== entry) return
    byItemId.delete(itemId)
    for (const other of terminals.values()) {
      if (other !== entry && other.itemId === itemId) { byItemId.set(itemId, other); return }
    }
  }
  const cancelTimer = (): void => { if (timer !== undefined) clock.clearTimeout(timer); timer = undefined }
  const flushOutput = (): void => {
    if (outputTimer !== undefined) clock.clearTimeout(outputTimer)
    outputTimer = undefined
    const events: AgentEvent[] = []
    for (const entry of terminals.values()) if (entry.announced && !entry.pending.isEmpty()) {
      events.push({ type: 'task.output', taskId: entry.id, text: entry.pending.toString(), time: now() })
      entry.pending.clear()
    }
    if (!closed && events.length > 0) deps.emit(events)
  }
  const unsupported = (error: unknown): boolean => {
    if (rpcCode(error) !== RPC_ERROR.methodNotFound && rpcCode(error) !== RPC_ERROR.invalidParams) return false
    if (enabled) deps.emit([{ type: 'notice', level: 'warning', key: 'codex-tasks-unsupported', text: codexText('codex-tasks-unsupported') }])
    enabled = false
    cancelTimer()
    return true
  }
  const remember = (id: string, itemId: string, command: string): Terminal => {
    let entry = terminals.get(id)
    if (entry === undefined) {
      entry = { id, itemId, command, live: false, announced: false, stopped: false, output: new BoundedTail(), pending: new BoundedTail() }
      terminals.set(id, entry)
      if (terminals.size > MAX_TERMINALS * 2) {
        const stale = [...terminals.values()].find(item => !item.live && item.id !== id)
        if (stale !== undefined) {
          terminals.delete(stale.id)
          unindexItem(stale)
        }
      }
    } else {
      if (entry.itemId !== itemId) {
        unindexItem(entry)
        entry.itemId = itemId
      }
      entry.command = command
    }
    indexItem(entry)
    return entry
  }
  const schedule = (): void => {
    cancelTimer()
    if (closed || !enabled || ![...terminals.values()].some(entry => entry.live)) return
    timer = clock.setTimeout(() => { timer = undefined; void refresh() }, CODEX_TASK_POLL_MS)
  }
  const refresh = (): Promise<void> => {
    if (closed || !enabled) return Promise.resolve()
    if (inFlight !== undefined) return inFlight
    const root = deps.threadId()
    const epoch = generation
    const request = (async () => {
      try {
        const found = new Map<string, Rec>()
        let cursor: string | undefined
        let pages = 0
        do {
          pages += 1
          const result = rec(await deps.hub.call(CLIENT.backgroundTerminalsList, { threadId: root, limit: MAX_TERMINALS, ...(cursor === undefined ? {} : { cursor }) }))
          for (const raw of arr(result?.data)) {
            const entry = rec(raw)
            const id = str(entry?.processId)
            if (entry !== undefined && id !== undefined) found.set(id, entry)
          }
          cursor = str(result?.nextCursor)
        } while (cursor !== undefined && found.size < MAX_TERMINALS && pages < 4)
        if (closed || epoch !== generation || root !== deps.threadId()) return
        const events: AgentEvent[] = []
        for (const [id, data] of found) {
          const entry = remember(id, str(data.itemId) ?? '', str(data.command) ?? '')
          entry.live = true
          if (!entry.announced) {
            entry.announced = true
            events.push({ type: 'task.start', taskId: id, kind: 'shell', description: entry.command, command: entry.command, ...(entry.itemId === '' ? {} : { callId: entry.itemId }), background: true, time: now() })
            if (!entry.output.isEmpty()) events.push({ type: 'task.output', taskId: id, text: entry.output.toString(), time: now() })
          }
        }
        // Only a complete inventory can prove a process disappeared.
        if (cursor === undefined) for (const entry of terminals.values()) {
          if (!entry.live || found.has(entry.id)) continue
          flushOutput()
          entry.live = false
          events.push({ type: 'task.end', taskId: entry.id, status: entry.stopped ? 'stopped' : 'completed', summary: codexText(entry.stopped ? 'codex-terminal-stopped' : 'codex-terminal-ended'), time: now() })
        }
        events.push({ type: 'tasks.snapshot', taskIds: [...terminals.values()].filter(entry => entry.live).map(entry => entry.id) })
        if (events.length > 0) deps.emit(events)
      } catch (error) {
        if (!closed && epoch === generation && root === deps.threadId() && !unsupported(error)) deps.debug?.('codex: terminal inventory failed (' + errorText(error) + ')')
      }
    })()
    inFlight = request
    void request.finally(() => { if (inFlight === request) inFlight = undefined; if (epoch === generation) schedule() })
    return request
  }
  const capability: NonNullable<SessionCapabilities['tasks']> = {
    async stop(id) {
      const entry = terminals.get(id)
      if (!enabled || closed || entry?.live !== true) return false
      const root = deps.threadId()
      const epoch = generation
      try {
        const response = rec(await deps.hub.call(CLIENT.backgroundTerminalsTerminate, { threadId: root, processId: id }))
        if (closed || epoch !== generation || root !== deps.threadId() || response?.terminated !== true) return false
        entry.stopped = true
        await refresh()
        return true
      } catch (error) {
        if (closed || epoch !== generation || root !== deps.threadId() || unsupported(error)) return false
        throw error
      }
    },
    get readOutput() {
      if (![...terminals.values()].some(entry => !entry.output.isEmpty())) return undefined
      return async (id: string): Promise<string> => {
        const output = terminals.get(id)?.output
        if (output === undefined || output.isEmpty()) throw new Error(codexText('codex-terminal-no-output'))
        return output.toString()
      }
    },
  }
  return {
    get capability() { return enabled && !closed ? capability : undefined },
    initialize: refresh,
    refresh,
    flushOutput,
    notification(method: string, params: Rec): boolean {
      if (closed || !enabled || str(params.threadId) !== deps.threadId()) return false
      if (method === NOTIFY.turnStarted || method === NOTIFY.turnCompleted) { void refresh(); return false }
      if (method === NOTIFY.itemStarted || method === NOTIFY.itemCompleted) {
        const item = rec(params.item)
        const id = item?.type === 'commandExecution' ? str(item.processId) : undefined
        if (id !== undefined) {
          const entry = remember(id, str(item?.id) ?? '', str(item?.command) ?? '')
          const output = str(item?.aggregatedOutput)
          if (output !== undefined && output !== '') entry.output.set(output)
        }
      } else if (method === NOTIFY.commandOutputDelta) {
        const itemId = str(params.itemId)
        const entry = itemId === undefined ? undefined : byItemId.get(itemId)
        const text = str(params.delta)
        if (entry !== undefined && text !== undefined && text !== '') {
          entry.output.append(text)
          if (entry.announced) {
            entry.pending.append(text)
            outputTimer ??= clock.setTimeout(flushOutput, 100)
          }
        }
      }
      return false
    },
    reset(): void { generation += 1; cancelTimer(); if (outputTimer !== undefined) clock.clearTimeout(outputTimer); outputTimer = undefined; terminals.clear(); byItemId.clear(); inFlight = undefined },
    close(): void { closed = true; generation += 1; cancelTimer(); if (outputTimer !== undefined) clock.clearTimeout(outputTimer); outputTimer = undefined },
  }
}
