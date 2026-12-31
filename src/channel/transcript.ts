/** Backend-neutral transcript limits and text helpers shared by the projector,
 *  the fold pass and the local-output paths. */

import { previewFlatCappedRust, previewIndentedRust, previewIndentedUtf16Rust } from '../utils/preview-rust.js'
import { previewFlatFast, previewIndentedFast } from '../utils/preview-fast.js'

export const ARGS_PREVIEW_LIMIT = 160

export const RESULT_PREVIEW_LIMIT = 240

/** Local `!`-command output cap (mirrors the result preview limit). */
export const LOCAL_OUTPUT_LIMIT = 240

/**
 * In-memory transcript window cap. Older rows beyond this count are folded:
 * their full-text fields (assistant/reasoning text, tool args/results) are
 * dropped and only the preview/status metadata kept, so a long merge/deploy
 * turn cannot grow the TUI's RAM without bound. The session log still holds
 * everything (`/export` reads it, `/resume` replays it); the
 * folded row keeps its kind/id so scrolling and selection stay stable.
 */
export const MAX_ROWS = 600

// A short V8 slice can keep its entire source alive, even when the input
// was already a short view. Copy only the displayed UTF-16 code units so
// clipping at a surrogate boundary preserves the existing text exactly.
function copyPreview(text: string, limit: number): string {
  const result = text.length <= limit ? text : `${text.slice(0, limit)}…`
  // Prefixing one ASCII unit and slicing it back off makes V8 flatten the
  // result into its own storage instead of retaining the source view.
  return (' ' + result).slice(1)
}

/** Whitespace that a flat preview must collapse or trim. */
const PREVIEW_NEEDS_FLAT = /^\s|\s$|\s\s|[^\S ]/u

function hasNonAsciiSample(text: string): boolean {
  const end = Math.min(text.length, 256)
  for (let index = 0; index < end; index += 1) {
    if (text.charCodeAt(index) > 0x7f) return true
  }
  return false
}

export function preview(text: string, limit: number): string {
  if (text.length >= 8192) {
    const fast = previewFlatFast(text, limit)
    if (fast !== undefined) return fast
  }
  if (text.length >= 512) {
    if (hasNonAsciiSample(text)) {
      const rust = previewFlatCappedRust(text, limit)
      if (rust !== undefined) return rust
    } else if (/\s/.test(text)) {
      const rust = previewFlatCappedRust(text, limit)
      if (rust !== undefined) return rust
    } else {
      return copyPreview(text, limit)
    }
  }
  if (text.length <= 128 && !PREVIEW_NEEDS_FLAT.test(text)) return copyPreview(text, limit)
  const flat = text.replace(/\s+/g, ' ').trim()
  return copyPreview(flat, limit)
}

/**
 * One report line that keeps its shape: blank rows stay blank and leading
 * indentation survives; a stray newline still cannot become a second row.
 */
export function previewIndented(text: string, limit: number): string {
  if (text.length >= 1024) {
    const fast = previewIndentedFast(text, limit)
    if (fast !== undefined) return fast
    if (!/[^\x00-\x7f]/.test(text)) {
      const rust = previewIndentedRust(text, limit)
      if (rust !== undefined) return rust
    } else {
      const rust = previewIndentedUtf16Rust(text, limit)
      if (rust !== undefined) return rust
    }
  }
  const line = text.replace(/[\r\n]+/gu, ' ').replace(/\s+$/u, '')
  // A truly empty Text node measures as zero height; one no-break space keeps
  // the blank row the report asked for without painting anything.
  if (line === '') return '\u00a0'
  return copyPreview(line, limit)
}

/**
 * Keep local rows inside the transcript budget: drop the oldest `local` block
 * (its title plus its `local-output` lines) until the incoming report fits.
 * A run of headerless `local-output` rows (a `!!` replay with no `local`
 * companion) counts as one block — nothing marks a boundary inside it.
 * Local rows cannot be restored from backend history, so nothing else bounds
 * them — `foldRows` deliberately leaves them alone. Shared by `pushLocal`
 * (channel-side reports) and the projector (backend command reports).
 */
export function trimLocalRows(rows: { kind: string }[], nextLines: number): void {
  let count = rows.reduce((sum, row) => sum + Number(row.kind === 'local' || row.kind === 'local-output'), nextLines)
  for (let i = 0; count > MAX_ROWS && i < rows.length;) {
    if (rows[i]!.kind !== 'local' && rows[i]!.kind !== 'local-output') { i++; continue }
    let end = i + 1
    while (rows[end]?.kind === 'local-output') end++
    count -= end - i
    rows.splice(i, end - i)
  }
}
