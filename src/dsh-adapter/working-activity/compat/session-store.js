/**
 * Forward-compatible lookup of `appendPluginRecord` / `pluginRecordOf`.
 *
 * On DSH 0.2.0–0.2.2 both live on `@deepseek-ai/dsh-session`. On DSH 0.2.3+
 * the runtime store splits out into `@deepseek-ai/dsh-session-store` and both
 * helpers move there. Probing `@deepseek-ai/dsh-session` first and falling back
 * to `@deepseek-ai/dsh-session-store` via `createRequire` keeps one build
 * writing and validating ignorable plugin records across every host corridor.
 * @module dsh-working-activity/compat/session-store
 */
import { createRequire } from 'node:module';
import * as dshSession from '@deepseek-ai/dsh-session';
const SESSION_PACKAGE = '@deepseek-ai/dsh-session';
const SESSION_PACKAGE_JSON = '@deepseek-ai/dsh-session/package.json';
const SESSION_STORE_PACKAGE = '@deepseek-ai/dsh-session-store';
/**
 * Collect resolution anchors for probing `@deepseek-ai/dsh-session-store`:
 * this module, `process.argv[1]`, and the host's resolved
 * `@deepseek-ai/dsh-session/package.json` (falling back to `@deepseek-ai/dsh-session`)
 * so pnpm strict layouts and Windows shims resolve cleanly inside the host's
 * dependency tree.
 */
export function sessionStoreResolutionAnchors(baseAnchors = [import.meta.url, process.argv[1]]) {
    const anchors = new Set();
    const validBase = baseAnchors.filter((anchor) => typeof anchor === 'string' && anchor.length > 0);
    for (const anchor of validBase)
        anchors.add(anchor);
    for (const anchor of validBase) {
        let req;
        try {
            req = createRequire(anchor);
        }
        catch {
            continue;
        }
        for (const target of [SESSION_PACKAGE_JSON, SESSION_PACKAGE]) {
            try {
                const resolved = req.resolve(target);
                if (resolved.length > 0) {
                    anchors.add(resolved);
                    break;
                }
            }
            catch {
                // Target not exported or unreachable from this anchor — try next.
            }
        }
    }
    return [...anchors];
}
function loadSessionStoreExports() {
    for (const anchor of sessionStoreResolutionAnchors()) {
        try {
            const req = createRequire(anchor);
            const mod = req(SESSION_STORE_PACKAGE);
            if (mod !== undefined && (typeof mod.appendPluginRecord === 'function' || typeof mod.pluginRecordOf === 'function')) {
                return mod;
            }
        }
        catch {
            // Package absent on <= 0.2.2 hosts or anchor unresolvable — try next anchor.
        }
    }
    return undefined;
}
/**
 * Resolve `appendPluginRecord` and `pluginRecordOf` from `@deepseek-ai/dsh-session`,
 * falling back to `@deepseek-ai/dsh-session-store` when absent (DSH 0.2.3+).
 */
export function resolvePluginRecordHelpers(primary = dshSession, fallbackLoader = loadSessionStoreExports) {
    let appendPluginRecord = typeof primary.appendPluginRecord === 'function'
        ? primary.appendPluginRecord
        : undefined;
    let pluginRecordOf = typeof primary.pluginRecordOf === 'function'
        ? primary.pluginRecordOf
        : undefined;
    if (appendPluginRecord === undefined || pluginRecordOf === undefined) {
        const fallback = fallbackLoader();
        if (fallback !== undefined) {
            if (appendPluginRecord === undefined && typeof fallback.appendPluginRecord === 'function') {
                appendPluginRecord = fallback.appendPluginRecord;
            }
            if (pluginRecordOf === undefined && typeof fallback.pluginRecordOf === 'function') {
                pluginRecordOf = fallback.pluginRecordOf;
            }
        }
    }
    return { appendPluginRecord, pluginRecordOf };
}
