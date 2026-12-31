import type { SessionPreview } from './backend.js'
import type { AgentEvent } from './events.js'

/** Validate the caller's event budget once, at the catalog boundary. */
export function previewLimit(value = 200): number {
  if (!Number.isInteger(value) || value <= 0) throw new RangeError('Preview limit must be a positive integer')
  return value
}

/** Conversation content, as opposed to metadata, for `hasEarlier`. */
export function conversation(event: AgentEvent): boolean {
  switch (event.type) {
    case 'user.message':
      return event.source !== 'injected' && (event.text.trim() !== '' || (event.images?.length ?? 0) > 0
        || event.blocks.some(block => block.type === 'image' || block.type === 'localImage'))
    case 'assistant.message':
      return event.parentCallId === undefined && event.canonical && ((event.images?.length ?? 0) > 0
        || event.blocks.some(block => (block.text?.trim() ?? '') !== '' || block.type === 'image'))
    case 'tool.call':
    case 'tool.result':
      return event.parentCallId === undefined
    default:
      return false
  }
}

/** Window an already normalized mainline replay without changing identities.
 * Rewind to existing turn starts and across every intersecting call/result
 * interval. The backward scan is linear: once it passes a call, a later cut
 * can only move to that call's left, so no second scan is needed. */
export function sessionPreview(events: readonly AgentEvent[], limit: number, hasEarlier: boolean): SessionPreview {
  if (events.length === 0) return { events, hasEarlier }
  const results = new Map<string | null, Map<string, number>>()
  const calls: { index: number; turnStart: number; parent: string | null; callId: string }[] = []
  const keepFrom = Math.max(0, events.length - limit)
  let turnStart = 0
  let cut = 0
  for (let i = 0; i < events.length; i += 1) {
    const event = events[i]!
    if (event.type === 'turn.start') turnStart = i
    if (i === keepFrom) cut = turnStart
    if (event.type === 'tool.result') {
      const parent = event.parentCallId ?? null
      const byCall = results.get(parent)
      if (byCall === undefined) results.set(parent, new Map([[event.callId, i]]))
      else byCall.set(event.callId, i)
    } else if (event.type === 'tool.call') {
      calls.push({ index: i, turnStart, parent: event.parentCallId ?? null, callId: event.callId })
    }
  }
  let callIndex = calls.length - 1
  for (;;) {
    while (callIndex >= 0 && calls[callIndex]!.index >= cut) callIndex -= 1
    if (callIndex < 0) break
    const call = calls[callIndex]!
    if ((results.get(call.parent)?.get(call.callId) ?? -1) >= cut) cut = call.turnStart
    else callIndex -= 1
  }
  let earlier = hasEarlier
  if (!earlier) {
    for (let i = 0; i < cut; i += 1) {
      if (conversation(events[i]!)) {
        earlier = true
        break
      }
    }
  }
  return { events: events.slice(cut), hasEarlier: earlier }
}
