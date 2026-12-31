import type { SessionEvent } from '@deepseek-ai/dsh-session'
import { PERMISSION_PRESET_AUTO } from '../../permissionPresetLabels.js'

/**
 * Last-wins session-mode projections combined into one pass.
 *
 * The live Session returns the same frozen snapshot array until the log
 * appends, so caching one summary per snapshot turns repeated mode/permission
 * reads into O(1) while each new snapshot is scanned once.
 */
export interface ModeEventFolds {
  readonly planActive: boolean
  readonly sandbox: string | undefined
  readonly approval: string | undefined
  readonly permissionPreset: string | undefined
  readonly previousPermissionPreset: string | undefined
  readonly autoPresetConfirmed: boolean
  /** Last raw sandbox/mode value, even when non-string or undefined. */
  readonly rawSandbox: unknown
  /** Last raw approval/policy value, even when non-string or undefined. */
  readonly rawApproval: unknown
  readonly touchesPlanes: boolean
  readonly hasTurnStart: boolean
}

const foldsCache = new WeakMap<readonly SessionEvent[], {
  readonly length: number
  readonly first: SessionEvent | undefined
  readonly last: SessionEvent | undefined
  readonly folds: ModeEventFolds
}>()

export function foldModeEvents(events: readonly SessionEvent[]): ModeEventFolds {
  const cached = foldsCache.get(events)
  if (
    cached !== undefined
    && cached.length === events.length
    && cached.first === events[0]
    && cached.last === events[events.length - 1]
  ) {
    return cached.folds
  }
  let planActive = false
  let sandbox: string | undefined
  let approval: string | undefined
  let permissionPreset: string | undefined
  let previousPermissionPreset: string | undefined
  let autoPresetConfirmed = false
  let rawSandbox: unknown
  let rawApproval: unknown
  let touchesPlanes = false
  let hasTurnStart = false
  for (const event of events) {
    const type = (event as { type: string }).type
    switch (type) {
      case 'plan/mode':
        planActive = (event.data as unknown as { active?: boolean }).active === true
        break
      case 'sandbox/mode': {
        const mode = (event.data as unknown as { mode?: unknown }).mode
        rawSandbox = mode
        touchesPlanes = true
        if (typeof mode === 'string') sandbox = mode
        break
      }
      case 'approval/policy': {
        const policy = (event.data as unknown as { policy?: unknown }).policy
        rawApproval = policy
        touchesPlanes = true
        if (typeof policy === 'string') approval = policy
        break
      }
      case 'permission/preset': {
        touchesPlanes = true
        const preset = (event.data as unknown as { preset?: unknown }).preset
        if (typeof preset === 'string') {
          previousPermissionPreset = permissionPreset
          permissionPreset = preset
          if (preset === PERMISSION_PRESET_AUTO) autoPresetConfirmed = true
        }
        break
      }
      case 'turn/start':
        hasTurnStart = true
        break
      default:
        break
    }
  }
  const result: ModeEventFolds = Object.freeze({
    planActive,
    sandbox,
    approval,
    permissionPreset,
    previousPermissionPreset,
    autoPresetConfirmed,
    rawSandbox,
    rawApproval,
    touchesPlanes,
    hasTurnStart,
  })
  foldsCache.set(events, {
    length: events.length,
    first: events[0],
    last: events[events.length - 1],
    folds: result,
  })
  return result
}

export const foldPlanActive = (events: readonly SessionEvent[]): boolean =>
  foldModeEvents(events).planActive

export const foldSandboxMode = (events: readonly SessionEvent[]): string | undefined =>
  foldModeEvents(events).sandbox

export const foldApprovalPolicy = (events: readonly SessionEvent[]): string | undefined =>
  foldModeEvents(events).approval

export const foldPermissionPreset = (events: readonly SessionEvent[]): string | undefined =>
  foldModeEvents(events).permissionPreset

export const previousPermissionPreset = (events: readonly SessionEvent[]): string | undefined =>
  foldModeEvents(events).previousPermissionPreset

export const autoPresetConfirmed = (events: readonly SessionEvent[]): boolean =>
  foldModeEvents(events).autoPresetConfirmed
