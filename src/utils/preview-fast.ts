export function isJsWhitespaceUnit(unit: number): boolean {
  return unit === 0x09 || unit === 0x0a || unit === 0x0b || unit === 0x0c || unit === 0x0d
    || unit === 0x20 || unit === 0xa0 || unit === 0x1680
    || (unit >= 0x2000 && unit <= 0x200a) || unit === 0x2028 || unit === 0x2029
    || unit === 0x202f || unit === 0x205f || unit === 0x3000 || unit === 0xfeff
}

/** Build only the capped prefix of a flat preview; stop once a
 *  non-whitespace unit past the cap proves the trimmed result stays long. */
export function previewFlatFast(text: string, limit: number): string | undefined {
  if (!Number.isInteger(limit) || limit < 0 || limit >= text.length) return undefined
  let index = 0
  while (index < text.length && isJsWhitespaceUnit(text.charCodeAt(index))) {
    index += 1
    if (index > 4096) return undefined
  }
  if (index >= text.length) return ''
  let out = ''
  let lastNonWhitespace = 0
  while (index < text.length) {
    const code = text.charCodeAt(index)
    let emitted: string
    if (isJsWhitespaceUnit(code)) {
      let end = index + 1
      while (end < text.length && isJsWhitespaceUnit(text.charCodeAt(end))) {
        end += 1
        if (end - index > 4096) return undefined
      }
      emitted = ' '
      index = end
    } else {
      emitted = text[index]!
      index += 1
    }
    if (out.length < limit) {
      out += emitted
      if (!isJsWhitespaceUnit(emitted.charCodeAt(0))) lastNonWhitespace = out.length
    } else if (!isJsWhitespaceUnit(emitted.charCodeAt(0))) {
      return `${out}…`
    } else if (index - limit > 4096) {
      return undefined
    }
  }
  return out.slice(0, lastNonWhitespace)
}

/** Build only the capped prefix of an indented preview; stop once a
 *  non-whitespace unit past the cap proves the trimmed result stays long. */
export function previewIndentedFast(text: string, limit: number): string | undefined {
  if (!Number.isInteger(limit) || limit < 0 || limit >= text.length) return undefined
  let out = ''
  let lastNonWhitespace = 0
  let index = 0
  while (index < text.length) {
    const code = text.charCodeAt(index)
    let emitted: string
    if (code === 0x0d || code === 0x0a) {
      let end = index + 1
      while (end < text.length) {
        const next = text.charCodeAt(end)
        if (next !== 0x0d && next !== 0x0a) break
        end += 1
        if (end - index > 4096) return undefined
      }
      emitted = ' '
      index = end
    } else {
      emitted = text[index]!
      index += 1
    }
    if (out.length < limit) {
      out += emitted
      if (!isJsWhitespaceUnit(emitted.charCodeAt(0))) lastNonWhitespace = out.length
    } else if (!isJsWhitespaceUnit(emitted.charCodeAt(0))) {
      return `${out}…`
    } else if (index - limit > 4096) {
      return undefined
    }
  }
  if (lastNonWhitespace === 0) return '\u00a0'
  return out.slice(0, lastNonWhitespace)
}
