/** Translate main-lane assistant blocks, user echoes and tool results. */
import type { AgentEvent, AgentEventOf, ContentBlockView, UsageDelta } from '../../../agent/events.js'
import { claudeText } from '../text.js'
import { arr, rec, str, type Rec } from '../narrow.js'
import { parseSendMessageInput, sendMessageCallView, sendMessageResultState, sendMessageResultView } from '../send-message.js'
import { claudeToolRole, presentClaudeToolCall, presentClaudeToolResult } from '../tools.js'
import { COMMAND_TAG, INTERRUPT_ECHO, LOCAL_COMMAND_TAG, questionRecordText, toolResultText, usageOf, userText } from './content.js'
import { backgroundOutputPath } from './lanes.js'
import type { createTaskTools } from './tasks.js'
import type { ClaudeTranslatorOptions, ClaudeUserRows, OpenAttempt, RegisteredInput } from './types.js'

type Mutable<T> = { -readonly [K in keyof T]: T[K] }

export function createMessageTranslator(context: {
  readonly options: ClaudeTranslatorOptions
  userRows: ClaudeUserRows
  seq: number
  turn: number
  step: number
  currentMode: string | undefined
  toolResults: number
  summaryExpected: boolean
  readonly inputs: Map<string, RegisteredInput>
  readonly openCalls: Map<string, { readonly name: string; readonly input: unknown; readonly turn: number; readonly lane?: string }>
  readonly deniedReasons: Map<string, string>
  readonly outputFiles: Map<string, string>
  readonly tasks: ReturnType<typeof createTaskTools>
  now(): number
  nextSeq(): number
  debug(message: string): void
  ensureAttempt(out: AgentEvent[], id: string, model: string | undefined, usage: UsageDelta | undefined): OpenAttempt | undefined
  settleAttempt(out: AgentEvent[]): void
  confirmInput(out: AgentEvent[], uuid: string): void
  delegation(callId: string, input: unknown): AgentEvent
}) {
  const { options, inputs, openCalls, deniedReasons, outputFiles, tasks, now, nextSeq, debug, ensureAttempt, settleAttempt, confirmInput, delegation } = context
  const translateAssistantBody = (body: Rec | undefined, aborted: unknown, errorValue: unknown, events: AgentEvent[] = []): AgentEvent[] => {
    const id = str(body?.id)
    if (body === undefined || id === undefined) return events
    const out = events
    const open = ensureAttempt(out, id, str(body.model), undefined)
    if (open === undefined) {
      debug(`claude: late block of settled message ${id} ignored`)
      return out
    }
    open.usage ??= usageOf(body.usage)
    if (aborted === true) open.aborted = true
    const error = str(errorValue)
    if (error !== undefined) out.push({ type: 'notice', level: 'error', text: claudeText('claude-assistant-error', { error }) })
    for (const raw of arr(body.content)) {
      const block = rec(raw)
      if (block === undefined) continue
      open.blocks += 1
      switch (str(block.type)) {
        case 'thinking':
          open.reasoning += str(block.thinking) ?? ''
          break
        case 'redacted_thinking':
          break
        case 'text':
          open.text += str(block.text) ?? ''
          break
        case 'tool_use': {
          const callId = str(block.id)
          const name = str(block.name)
          if (callId === undefined || name === undefined) break
          const input = block.input
          openCalls.set(callId, { name, input, turn: context.turn })
          // Plan-mode tools render as a mode change and the plan-review
          // panel, never as a card: no call, and their result below only
          // reports the outcome.
          if (claudeToolRole(name) === 'plan') break
          const presentation = presentClaudeToolCall(name, input, options.cwd)
          const callEvent: Mutable<AgentEventOf<'tool.call'>> = {
            type: 'tool.call',
            seq: nextSeq(),
            anchor: callId,
            turn: context.turn,
            step: open.step,
            callId,
            name,
            argsJson: JSON.stringify(input ?? {}),
            time: now(),
          }
          if (presentation !== undefined) callEvent.presentation = presentation
          out.push(callEvent)
          if (claudeToolRole(name) === 'subagent') out.push(delegation(callId, input))
          // The session's own SendMessage is a relay from the parent (no
          // sender id).
          if (name === 'SendMessage') {
            const parsed = parseSendMessageInput(input)
            if (parsed !== undefined) out.push({ type: 'agent.message', message: sendMessageCallView({ callId, input: parsed, observedAt: now() }) })
          }
          tasks.applyTaskInput(out, name, input)
          break
        }
        default:
          break
      }
    }
    // An aborted response gets no message_stop: it settles here with the
    // prefix it streamed.
    if (open.aborted) settleAttempt(out)
    return out
  }

  const translateAssistant = (message: Rec): AgentEvent[] =>
    translateAssistantBody(rec(message.message), message.aborted, message.error)

  /** What a settled plan-mode tool means for the transcript and the mode. */
  const planOutcome = (name: string, isError: boolean): AgentEvent[] => {
    if (name === 'EnterPlanMode') {
      if (isError || context.currentMode === 'plan') return []
      context.currentMode = 'plan'
      return [{ type: 'mode.changed', modeId: 'plan' }]
    }
    return [{ type: 'notice', level: 'info', text: claudeText(isError ? 'claude-plan-kept' : 'claude-plan-approved') }]
  }

  const translateUserWith = (
    body: Rec | undefined,
    uuid: string | undefined,
    isReplay: boolean,
    isSynthetic: boolean,
    toolUseResult: unknown,
    originSource: unknown,
    events: AgentEvent[] = [],
  ): AgentEvent[] => {
    const content = body?.content
    const out = events
    // Our own message echoed back (`--replay-user-messages` fallback).
    if (isReplay && uuid !== undefined && inputs.has(uuid)) {
      if (context.userRows === 'replay') confirmInput(out, uuid)
      return out
    }
    let results: Rec[] | undefined
    for (const raw of arr(content)) {
      const block = rec(raw)
      if (block?.type === 'tool_result') (results ??= []).push(block)
    }
    if (results !== undefined) {
      // The open attempt is not settled here: the CLI drains finished tool
      // results while the same API message is still streaming (parallel
      // calls), so a later block of that message — another tool_use, more
      // text, the closing usage — still belongs to it. It settles on
      // `message_stop`, a new message id, an abort, `result` or a forced
      // close.
      // `tool_use_result` is message-level: it describes the one result of a
      // single-result message and nothing when several share the message.
      const structured = results.length === 1 ? toolUseResult : undefined
      for (const block of results) {
        const callId = str(block.tool_use_id)
        if (callId === undefined) continue
        const call = openCalls.get(callId)
        openCalls.delete(callId)
        // A TaskUpdate the CLI refused may say so only in its structured
        // result (`success:false`, no `is_error`): it failed all the same,
        // so its failure still gets a card.
        const isError = block.is_error === true || (call !== undefined && call.name === 'TaskUpdate' && rec(structured)?.success === false)
        const rawText = toolResultText(block.content)
        if (call !== undefined && claudeToolRole(call.name) === 'plan') {
          out.push(...planOutcome(call.name, isError))
          continue
        }
        // An auto-denied call: its card names the deciding component's reason.
        const denied = deniedReasons.get(callId)
        deniedReasons.delete(callId)
        const text = isError && denied !== undefined && !rawText.includes(denied)
          ? `${rawText}${rawText === '' ? '' : '\n'}${claudeText('claude-denied-reason', { reason: denied })}`
          : call !== undefined && claudeToolRole(call.name) === 'question' && !isError
            ? questionRecordText(call.input, structured, rawText)
            : rawText
        const presentation = call === undefined ? undefined : presentClaudeToolResult(call.name, call.input, { isError, text, structured }, options.cwd)
        const resultEvent: Mutable<AgentEventOf<'tool.result'>> = {
          type: 'tool.result',
          seq: nextSeq(),
          turn: context.turn,
          step: context.step,
          callId,
          isError,
          time: now(),
          content: typeof block.content === 'string' ? [{ type: 'text', text }] : arr(block.content) as ContentBlockView[],
          text: isError ? '' : text,
        }
        if (isError) resultEvent.errorText = text
        if (structured !== undefined) resultEvent.structured = structured
        if (presentation !== undefined) resultEvent.presentation = presentation
        out.push(resultEvent)
        // Settle the parent's SendMessage from its result: only an explicit
        // structured field or an error says more than 'unknown'.
        if (call?.name === 'SendMessage') {
          out.push({ type: 'agent.message', message: sendMessageResultView({ callId, observedAt: now(), state: sendMessageResultState({ isError, structured }) }) })
        }
        // Every settled main-lane result is one tool done this turn (the
        // working line's toolCount; plan-mode tools continue'd above).
        context.toolResults += 1
        tasks.applyTaskResult(out, call, isError, structured, openCalls)
        // A backgrounded command's acknowledgement names its output file
        // (`task_started` does not): the job's output tail is read from it.
        const backgroundTask = str(rec(structured)?.backgroundTaskId)
        const outputFile = backgroundTask === undefined || isError ? undefined : backgroundOutputPath(rawText, backgroundTask)
        if (backgroundTask !== undefined && outputFile !== undefined) {
          outputFiles.set(backgroundTask, outputFile)
          out.push({ type: 'task.update', taskId: backgroundTask, patch: { outputFile } })
        }
      }
      return out
    }
    const text = userText(content)?.trim()
    if (text === undefined || text === '') return out
    // Abort echoes and local-command transcript records are not bubbles.
    if (text.startsWith(INTERRUPT_ECHO) || LOCAL_COMMAND_TAG.test(text) || COMMAND_TAG.test(text)) return out
    if (isSynthetic && context.summaryExpected) {
      context.summaryExpected = false
      out.push({ type: 'user.message', id: uuid ?? `summary-${context.seq + 1}`, anchor: uuid ?? '', seq: nextSeq(), turn: context.turn, time: now(), source: 'compaction', text, blocks: [{ type: 'text', text }] })
      return out
    }
    const origin = str(rec(originSource)?.kind)
    if (origin !== undefined && origin !== 'human') {
      // A system-originated prompt (task notification, peer, channel): not
      // a human bubble; the turn start already says what happened.
      debug(`claude: ${origin} prompt not projected as a bubble`)
      return out
    }
    debug(`claude: unconfirmed user text not projected (${text.slice(0, 40)})`)
    return out
  }
  const translateUser = (message: Rec): AgentEvent[] =>
    translateUserWith(
      rec(message.message),
      str(message.uuid),
      message.isReplay === true,
      message.isSynthetic === true,
      message.tool_use_result,
      message.origin,
    )

  const translateUserRecord = (body: unknown, uuid: string | undefined, structured: unknown, out: AgentEvent[] = []): AgentEvent[] =>
    translateUserWith(rec(body), uuid, false, false, structured, undefined, out)

  return { translateAssistant, translateAssistantBody, translateUser, translateUserRecord }
}
