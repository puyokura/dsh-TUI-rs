import type { Context } from '@deepseek-ai/cordis'
import type { Agent } from '@deepseek-ai/dsh-agent'
import { assembleContextFor } from '@deepseek-ai/dsh-agent'
import { loadBaselineInstructions } from '@deepseek-ai/dsh-agent-instructions'
import { isModelInvocable, type SkillSummary } from '@deepseek-ai/dsh-skill'
import { renderContextSections, renderPrompt } from '@deepseek-ai/dsh-system-prompt'
import type { AssembleContext, PromptAssembly } from '@deepseek-ai/dsh-system-prompt'
import type { LoadedContextEntry, LoadedContextFile, LoadedContextSkill, LoadedContextTool } from './types.js'
import type { ChannelOwner } from './owner.js'

export type SkillRegistry = {
  snapshot(options?: { scope?: unknown; cwd?: string }): Promise<{
    skills: readonly SkillSummary[]
    complete: boolean
  }>
  get(name: string, options?: { scope?: unknown; cwd?: string; signal?: AbortSignal }): Promise<unknown>
}

interface PromptServiceLike {
  assemble(context: AssembleContext): Promise<PromptAssembly>
  refreshContext?(assembly: PromptAssembly, context: AssembleContext): PromptAssembly
}

interface CachedSnapshot {
  readonly agent: Agent
  readonly sequence: number
  readonly assembly: PromptAssembly
  readonly sections: readonly LoadedContextEntry[]
  readonly contexts: readonly LoadedContextEntry[]
  readonly files: readonly LoadedContextFile[]
  readonly skills: readonly LoadedContextSkill[]
  readonly tools: readonly LoadedContextTool[]
}

function sameContexts(left: readonly LoadedContextEntry[], right: readonly LoadedContextEntry[]): boolean {
  return left.length === right.length && left.every((entry, index) => {
    const other = right[index]
    return other !== undefined && entry.name === other.name && entry.text === other.text
  })
}

/** Assembles the loaded-context panel. A result belongs only to its origin Agent. */
export function createLoadedContextRefresher(
  ctx: Context,
  deps: {
    owner: Pick<ChannelOwner, 'current'>
    agent(): Agent
    /** Binding generation of the current session; a rebind invalidates an in-flight snapshot. */
    bindingGeneration?(): number
    cwd(): string
    publish(context: { sections: LoadedContextEntry[]; contexts: LoadedContextEntry[]; files: LoadedContextFile[]; skills: LoadedContextSkill[]; tools: LoadedContextTool[] }): void
    skillRegistryFor(agent: Agent): SkillRegistry | undefined
    skillViewOptions(agent: Agent): { scope: Agent; cwd: string }
  },
) {
  // Every refresh takes a new sequence number; only the latest one may
  // publish. A newer refresh (e.g. the first-step pre-step refresh after the
  // session-environment changed) therefore cannot be overwritten by an older
  // startup snapshot that was paused on disk I/O. `reset` advances the
  // sequence on `/clear`/conversation reset, and the binding generation plus
  // agent identity guard session rebinds.
  let sequence = 0
  let lastAgent: Agent | undefined
  let cached: CachedSnapshot | undefined
  const reset = (): void => { sequence += 1 }
  const refresh = async (options?: { readonly reuseAssembly?: boolean }): Promise<void> => {
    if (!deps.owner.current()) return
    const target = deps.agent()
    if (lastAgent !== target) {
      lastAgent = target
      sequence += 1
      cached = undefined
    }
    const bindingGeneration = deps.bindingGeneration?.()
    const run = ++sequence
    const current = (): boolean =>
      run === sequence
      && deps.owner.current()
      && target === deps.agent()
      && (bindingGeneration === undefined || deps.bindingGeneration?.() === bindingGeneration)
    const sections: LoadedContextEntry[] = []
    const contexts: LoadedContextEntry[] = []
    const files: LoadedContextFile[] = []
    const skills: LoadedContextSkill[] = []
    const tools: LoadedContextTool[] = []
    let assembly: PromptAssembly | undefined
    try {
      const systemPrompt = ctx.get('systemPrompt') as PromptServiceLike | undefined
      // A pre-step refresh only needs the updated runtime-context providers
      // (e.g. session-environment directories registered by an earlier
      // pre-step transform). Reuse the accepted sections/tools and refresh
      // contexts without running the full prompt assembly a second time on
      // every user send. Providers without refreshContext keep the full path.
      if (options?.reuseAssembly === true && cached !== undefined && cached.agent === target
        && cached.sequence === run - 1
        && systemPrompt !== undefined && typeof systemPrompt.refreshContext === 'function') {
        try {
          const refreshed = systemPrompt.refreshContext(cached.assembly, assembleContextFor(target))
          if (!current()) return
          const refreshedContexts = renderContextSections(refreshed)
          if (!current()) return
          if (sameContexts(refreshedContexts, cached.contexts)) {
            cached = { ...cached, sequence: run, assembly: refreshed }
            return
          }
          cached = { ...cached, sequence: run, assembly: refreshed, contexts: refreshedContexts }
          deps.publish({
            sections: [...cached.sections],
            contexts: refreshedContexts,
            files: [...cached.files],
            skills: [...cached.skills],
            tools: [...cached.tools],
          })
          return
        } catch {
          // Fall back to the full assembly below on an older or failing host.
        }
      }
      if (systemPrompt !== undefined) {
        assembly = await systemPrompt.assemble(assembleContextFor(target))
        if (!current()) return
        for (const section of assembly.sections) {
          // One section rendered alone; 0.2.3+ assemblies also carry Session writes,
          // which a display render never commits. Bound first: older assembly types
          // name no `systemUpdates`, and a literal argument would fail their excess-property check.
          const single = { sections: [section], contexts: [], tools: [], variables: assembly.variables, systemUpdates: () => [] }
          const text = renderPrompt(single)
          if (text.length > 0) sections.push({ name: section.name, text })
        }
        contexts.push(...renderContextSections(assembly))
        for (const tool of assembly.tools) tools.push({ name: tool.name, description: tool.description ?? '' })
      }
      const renderedInstructions = await loadBaselineInstructions({
        cwd: deps.cwd(), maxBytes: 1024 * 1024, maxSourceBytes: 1024 * 1024,
      }, ctx.get('fs'))
      if (!current()) return
      const sources = renderedInstructions as (typeof renderedInstructions & { represented?: readonly { displayPath: string }[] })
      const paths = new Set([
        ...(sources?.represented ?? []).map(file => file.displayPath),
        ...(renderedInstructions?.omitted ?? []).map(file => file.displayPath),
        ...(renderedInstructions?.truncated ?? []).map(file => file.displayPath),
      ])
      files.push(...[...paths].map(displayPath => ({ displayPath })))
      const registry = tools.some(tool => tool.name === 'skill') ? deps.skillRegistryFor(target) : undefined
      if (registry !== undefined) {
        const observation = await registry.snapshot(deps.skillViewOptions(target))
        if (!current()) return
        if (observation.complete) {
          skills.push(...observation.skills.filter(isModelInvocable).map(skill => ({ name: skill.name, description: skill.description })))
        }
      }
    } catch (error) {
      ctx.logger.warn('loaded-context snapshot failed: %o', error)
      return
    }
    if (!current()) return
    if (assembly !== undefined) {
      cached = { agent: target, sequence: run, assembly, sections, contexts, files, skills, tools }
    }
    deps.publish({ sections, contexts, files, skills, tools })
  }
  return { refresh, reset }
}
