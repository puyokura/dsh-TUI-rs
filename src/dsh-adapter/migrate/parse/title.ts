/**
 * Title normalization shared by every migration source.
 *
 * One rule for all sources, so the same conversation shows the same title
 * whichever entry imported it: trim, collapse inner whitespace (a title is
 * one line), cap at {@link TITLE_MAX_CHARS} code points with a trailing `…`.
 *
 * @module @deepseek-harness-tui/dsh-tui/migrate/parse/title
 */

import { isJsWhitespaceUnit } from '../../../utils/preview-fast.js'

/** Longest normalized title, in code points (the ellipsis included). */
export const TITLE_MAX_CHARS = 80

const ELLIPSIS = '…'

/**
 * Normalize a candidate title.
 * @param text - Raw title or first prompt.
 * @returns The one-line title, or '' when the input is blank.
 */
export function normalizeTitle(text: string | undefined): string {
  if (text === undefined) return ''
  let index = text.search(/\S/)
  if (index < 0) return ''
  const cutAt = TITLE_MAX_CHARS - ELLIPSIS.length
  let out = ''
  let points = 0
  let cutEnd = 0
  let pendingSpace = false
  let truncated = false
  // Only the prefix needed to decide the cap is scanned: a long prompt must
  // not be flattened and split into code points in full.
  while (index < text.length) {
    const code = text.charCodeAt(index)
    if (isJsWhitespaceUnit(code)) {
      pendingSpace = true
      let end = index + 1
      while (end < text.length && isJsWhitespaceUnit(text.charCodeAt(end))) {
        end += 1
        if (end - index >= 32) {
          const probe = /\S/g
          probe.lastIndex = end
          const next = probe.exec(text)
          end = next === null ? text.length : next.index
          break
        }
      }
      index = end
      continue
    }
    if (pendingSpace) {
      if (points >= TITLE_MAX_CHARS) {
        truncated = true
        break
      }
      pendingSpace = false
      out += ' '
      points += 1
      if (points === cutAt) cutEnd = out.length
    }
    if (points >= TITLE_MAX_CHARS) {
      truncated = true
      break
    }
    // Code points, not UTF-16 units: a cut must never split a surrogate pair.
    let point: string
    if (code >= 0xd800 && code <= 0xdbff && index + 1 < text.length) {
      const next = text.charCodeAt(index + 1)
      if (next >= 0xdc00 && next <= 0xdfff) {
        point = text.slice(index, index + 2)
        index += 2
      } else {
        point = text[index]!
        index += 1
      }
    } else {
      point = text[index]!
      index += 1
    }
    out += point
    points += 1
    if (points === cutAt) cutEnd = out.length
  }
  return truncated ? `${out.slice(0, cutEnd).trimEnd()}${ELLIPSIS}` : out
}
