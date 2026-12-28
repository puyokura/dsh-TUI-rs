import { spawnSync } from 'node:child_process'
import { existsSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { FINALIZER, fromRGBA8888, introducer, PALETTE_ANSI_256, sixelEncode } from 'sixel'
import { loadSharp } from '../dsh-adapter/sharp.js'
import { isTerminalImageSource, TERMINAL_IMAGE_MAX_EDGE, TERMINAL_IMAGE_MAX_BYTES,
  TERMINAL_IMAGE_PREVIEW_MAX_EDGE, TERMINAL_IMAGE_PREVIEW_MAX_BYTES,
  SIXEL_MAX_ENCODED_BYTES, SIXEL_CACHE_BYTES, SIXEL_CACHE_ENTRIES } from './terminal-image.js'
import type { TerminalImageSource } from './terminal-image.js'

/**
 * Coverage a transparent raster needs before a pixel is painted. Sixel alpha
 * is binary, so this encoder promotes coverage to a hard mask — with an
 * ordered dither for the intermediate band: coverage below 25% never paints,
 * 62.5%+ always paints, and the band between checkers over a 2×2 Bayer matrix
 * so the eye averages it into apparent translucency (soft anti-aliased edges
 * instead of a hard 25% cutoff). Pure 1-bit sources (alpha only 0/255) get
 * exactly the old single-threshold mask: 255 always painted, 0 never did.
 */
const TRANSPARENT_COVERAGE_THRESHOLD = 64

/** 2×2 Bayer matrix (values 0..3) for ordered dithering of the coverage band. */
const BAYER_2X2: readonly (readonly [number, number])[] = [[0, 2], [3, 1]]
/** Dither band: thresholds 25% / 37.5% / 50% / 62.5% at the four matrix cells. */
const DITHER_BASE = 0.25
const DITHER_STEP = 0.125

/**
 * Paint decision for one transparent-raster pixel: 0.25·255 = 63.75 keeps the
 * historical "below 25% never paints" bias, 160 (= 62.5%·255 + 1) makes
 * everything above the band solid (≥75% always paints by contract), and the
 * band between resolves by position so constant mid coverage alternates in a
 * checkerboard. Exported for the mask regression (gradient/const fills).
 */
export function sixelCoveragePaints(alpha: number, x: number, y: number): boolean {
  if (alpha >= 160) return true
  if (alpha < TRANSPARENT_COVERAGE_THRESHOLD) return false
  const bayer = BAYER_2X2[y & 1]![x & 1]!
  return alpha > (DITHER_BASE + bayer * DITHER_STEP) * 255
}

/** The pre-dither decision (single 25% threshold), kept for the mask
 * regression's before/after comparison. It doubles as the line-art policy:
 * rasters that mark themselves `lineArt` paint every pixel at or above the
 * same 25% coverage solid, with no positional dither — thin strokes (fraction
 * bars, radical overlines, superscripts) live in the 25%–62.5% band, and the
 * Bayer checkerboard there reads as speckled, faded ink. */
export function sixelCoveragePaintsThreshold(alpha: number): boolean {
  return alpha >= TRANSPARENT_COVERAGE_THRESHOLD
}

export interface SixelCrop {
  readonly left: number
  readonly top: number
  readonly width: number
  readonly height: number
}

export interface SixelEncodeRequest {
  readonly source: TerminalImageSource
  readonly width: number
  readonly height: number
  /**
   * Colour the transparent pixels composite onto. Required unless {@link ink}
   * is set: Sixel has no alpha of its own, so anything that is not a
   * single-colour ink mask has to be blended onto a real colour first.
   */
  readonly background?: string
  /**
   * Emit the raster transparent (the DCS background select already means "no
   * action") and promote coverage to a hard mask, so only covered pixels are
   * painted and whatever the terminal shows behind them stays visible.
   */
  readonly transparent?: boolean
  /**
   * Line art (typeset formulas, diagrams): with {@link transparent} the mask
   * uses the plain 25% coverage threshold — no ordered dither — so hairline
   * strokes stay solid. Photographs and sprites keep the dithered mask.
   */
  readonly lineArt?: boolean
  readonly presentation?: 'preview' | 'transcript'
  readonly crop?: SixelCrop
}

export interface SixelWorkerRequest {
  readonly assetKey: string
  readonly request: Omit<SixelEncodeRequest, 'source'> & { readonly source?: TerminalImageSource }
}

export interface SixelWorkerResponse {
  readonly raster?: SixelRaster
  readonly missing?: boolean
  readonly preparedKeys?: string[]
  readonly quantized?: boolean
}

interface PreparedSixel {
  readonly width: number
  readonly height: number
  readonly colors: [number, number, number][]
  /** RGBA used by the sharp/libvips fallback path. */
  readonly data?: Uint8Array
  /** Compact representation returned by the Rust accelerator. */
  readonly indices?: Uint8Array
  readonly alphaBits?: Uint8Array
}

let rustBinaryChecked = false
let rustBinaryPath: string | undefined

/** Optional Rust accelerator for palette quantization (`dsh-tui-image`). */
function findRustQuantizer(): string | undefined {
  if (rustBinaryChecked) return rustBinaryPath
  rustBinaryChecked = true
  if (process.env.DSH_TUI_IMAGE_RUST === '0') return undefined
  const env = process.env.DSH_TUI_IMAGE_BIN
  if (env !== undefined && env !== '' && existsSync(env)) return (rustBinaryPath = env)
  const candidates: string[] = []
  const cwd = process.cwd()
  candidates.push(join(cwd, 'rust/target/release/dsh-tui-image'))
  candidates.push(join(cwd, 'rust/target/debug/dsh-tui-image'))
  const packagedBinary = `dsh-tui-image-${process.platform}-${process.arch}${process.platform === 'win32' ? '.exe' : ''}`
  try {
    let dir = dirname(fileURLToPath(import.meta.url))
    for (let depth = 0; depth < 8; depth += 1) {
      candidates.push(join(dir, 'rust/target/release/dsh-tui-image'))
      if (process.platform === 'win32') candidates.push(join(dir, 'rust/target/release/dsh-tui-image.exe'))
      candidates.push(join(dir, 'rust/target/debug/dsh-tui-image'))
      if (process.platform === 'win32') candidates.push(join(dir, 'rust/target/debug/dsh-tui-image.exe'))
      candidates.push(join(dir, 'rust', 'bin', packagedBinary))
      candidates.push(join(dir, 'rust', 'bin', 'dsh-tui-image'))
      const parent = dirname(dir)
      if (parent === dir) break
      dir = parent
    }
  } catch {
    // import.meta.url is unavailable in an unusual loader; cwd candidates remain.
  }
  for (const candidate of candidates) {
    if (existsSync(candidate)) return (rustBinaryPath = candidate)
  }
  return undefined
}

function quantizeWithRust(
  rgba: Uint8Array,
  width: number,
  height: number,
  transparent: boolean,
  lineArt: boolean,
): PreparedSixel | undefined {
  const binary = findRustQuantizer()
  if (binary === undefined) return undefined
  const args = ['quantize', '--width', String(width), '--height', String(height)]
  if (transparent) args.push('--transparent')
  if (lineArt) args.push('--lineart')
  const result = spawnSync(binary, args, {
    input: Buffer.from(rgba.buffer, rgba.byteOffset, rgba.byteLength),
    maxBuffer: 128 * 1024 * 1024,
    encoding: 'buffer',
  })
  if (result.error !== undefined || result.status !== 0) return undefined
  const out = result.stdout
  if (!Buffer.isBuffer(out) || out.length < 14 || out.subarray(0, 4).toString('ascii') !== 'DSQ2') return undefined
  const outWidth = out.readUInt32LE(4)
  const outHeight = out.readUInt32LE(8)
  const paletteCount = out.readUInt16LE(12)
  if (outWidth !== width || outHeight !== height || paletteCount === 0 || paletteCount > 256) return undefined
  const paletteBytes = paletteCount * 3
  const pixelCount = width * height
  const alphaBytes = Math.ceil(pixelCount / 8)
  if (out.length !== 14 + paletteBytes + pixelCount + alphaBytes) return undefined
  const colors: [number, number, number][] = []
  for (let index = 0; index < paletteCount; index += 1) {
    const offset = 14 + index * 3
    colors.push([out[offset]!, out[offset + 1]!, out[offset + 2]!])
  }
  const indices = new Uint8Array(out.subarray(14 + paletteBytes, 14 + paletteBytes + pixelCount))
  const alphaBits = new Uint8Array(out.subarray(14 + paletteBytes + pixelCount))
  return { width, height, colors, indices, alphaBits }
}

function encodeWithRust(
  image: PreparedSixel,
  left: number,
  top: number,
  width: number,
  height: number,
): SixelRaster | undefined {
  const binary = findRustQuantizer()
  if (binary === undefined || image.indices === undefined || image.alphaBits === undefined) return undefined
  const paletteBytes = image.colors.length * 3
  const indicesBytes = image.indices.length
  const alphaBytes = image.alphaBits.length
  const header = 30
  const request = Buffer.allocUnsafe(header + paletteBytes + indicesBytes + alphaBytes)
  request.write('DSQE', 0, 'ascii')
  request.writeUInt32LE(image.width, 4)
  request.writeUInt32LE(image.height, 8)
  request.writeUInt32LE(left, 12)
  request.writeUInt32LE(top, 16)
  request.writeUInt32LE(width, 20)
  request.writeUInt32LE(height, 24)
  request.writeUInt16LE(image.colors.length, 28)
  let offset = header
  for (const [r, g, b] of image.colors) {
    request[offset] = r
    request[offset + 1] = g
    request[offset + 2] = b
    offset += 3
  }
  request.set(image.indices, offset)
  offset += indicesBytes
  request.set(image.alphaBits, offset)
  const result = spawnSync(binary, ['encode'], {
    input: request,
    maxBuffer: 64 * 1024 * 1024,
    encoding: 'buffer',
  })
  if (result.error !== undefined || result.status !== 0) return undefined
  const out = result.stdout
  if (!Buffer.isBuffer(out) || out.length === 0) return undefined
  const data = out.toString('utf8')
  if (data.length > SIXEL_MAX_ENCODED_BYTES) throw new Error('Sixel output budget exceeded')
  return { width, height, data }
}

function preparedBytes(image: PreparedSixel): number {
  if (image.indices !== undefined) return image.indices.length + (image.alphaBits?.length ?? 0)
  return image.data?.byteLength ?? 0
}

function preparedRegionRgba(
  image: PreparedSixel,
  left: number,
  top: number,
  width: number,
  height: number,
): Uint8Array {
  if (image.indices === undefined || image.alphaBits === undefined) return new Uint8Array(0)
  const pixels = new Uint8Array(width * height * 4)
  for (let y = 0; y < height; y += 1) {
    for (let x = 0; x < width; x += 1) {
      const source = (top + y) * image.width + (left + x)
      if ((image.alphaBits[source >> 3]! & (1 << (source & 7))) === 0) continue
      const color = image.colors[image.indices[source]!]
      if (color === undefined) continue
      const target = (y * width + x) * 4
      pixels[target] = color[0]
      pixels[target + 1] = color[1]
      pixels[target + 2] = color[2]
      pixels[target + 3] = 255
    }
  }
  return pixels
}

export interface SixelRaster {
  readonly width: number
  readonly height: number
  readonly data: string
}

/** CPU-heavy work: called in the image worker, never in the frame painter. */
export async function encodeSixel(request: SixelEncodeRequest): Promise<SixelRaster> {
  return encodeRegion(await prepareSixel(request), request.crop)
}

function validateRasterBounds(request: Omit<SixelEncodeRequest, 'source'>): void {
  const { width, height, background } = request
  const maxEdge = request.presentation === 'preview' ? TERMINAL_IMAGE_PREVIEW_MAX_EDGE : TERMINAL_IMAGE_MAX_EDGE
  const maxBytes = request.presentation === 'preview' ? TERMINAL_IMAGE_PREVIEW_MAX_BYTES : TERMINAL_IMAGE_MAX_BYTES
  if (!Number.isSafeInteger(width) || !Number.isSafeInteger(height) ||
      width < 1 || height < 1 || width > maxEdge || height > maxEdge ||
      width * height * 4 > maxBytes || (background !== undefined && background.length > 64)) {
    throw new Error('Invalid Sixel raster bounds')
  }
}

async function prepareSixel(request: SixelEncodeRequest): Promise<PreparedSixel> {
  const { source, width, height, background } = request
  validateRasterBounds(request)
  if (!isTerminalImageSource(source, request.presentation)) throw new Error('Invalid Sixel source')
  const sharp = await loadSharp()
  if (sharp === undefined) throw new Error('Image decoder unavailable')
  // An ink mask is emitted transparent; every other raster composites onto a
  // colour first, because Sixel cannot express partial alpha and blending is
  // what keeps soft edges (shadows, translucent panels) smooth.
  const transparent = request.transparent === true
  const fill = transparent ? undefined : resolveBackground(background ?? '#000000')
  // The manager already fits the source aspect for large previews, so 'fill'
  // avoids a one-pixel letterbox stripe there.
  const highResolution = width > TERMINAL_IMAGE_MAX_EDGE || height > TERMINAL_IMAGE_MAX_EDGE
  // Optional Rust fast path: sharp only resizes/flattens to raw RGBA and the
  // Rust helper performs the palette quantisation. Falls back to libvips's
  // palette PNG when the binary is absent or fails.
  if (findRustQuantizer() !== undefined) {
    try {
      const sized = sharp(source.data, {
        raw: { width: source.width, height: source.height, channels: 4 },
      })
      const raw = await (fill === undefined ? sized : sized.flatten({ background: fill }))
        .resize({
          width,
          height,
          fit: highResolution ? 'fill' : 'contain',
          background: fill ?? { r: 0, g: 0, b: 0, alpha: 0 },
        })
        .toColourspace('srgb')
        .ensureAlpha()
        .raw()
        .toBuffer()
      if (raw.byteLength === width * height * 4) {
        const prepared = quantizeWithRust(
          new Uint8Array(raw.buffer, raw.byteOffset, raw.byteLength),
          width,
          height,
          transparent,
          request.lineArt === true,
        )
        if (prepared !== undefined) return prepared
      }
    } catch {
      // Fall through to the libvips palette path below.
    }
  }
  // Native libimagequant for every size. A JS Wu quantizer pays a fixed 33³
  // histogram-moment cost (about 250 ms even for a 384 px thumbnail) and builds
  // millions of point objects for large previews; libvips does the same work
  // in 11–133 ms. The indexed PNG round trip is how sharp exposes its palette.
  // effort 1 keeps every colour within one level of the source, while effort
  // 10 costs seconds on noisy images.
  const sized = sharp(source.data, {
    raw: { width: source.width, height: source.height, channels: 4 },
  })
  const indexed = await (fill === undefined ? sized : sized.flatten({ background: fill }))
    .resize({
      width,
      height,
      fit: highResolution ? 'fill' : 'contain',
      background: fill ?? { r: 0, g: 0, b: 0, alpha: 0 },
    })
    .toColourspace('srgb')
    .ensureAlpha()
    .png({ palette: true, colours: 256, dither: 0, effort: 1, compressionLevel: 1 })
    .toBuffer()
  const data = await sharp(indexed).ensureAlpha().raw().toBuffer()
  if (data.byteLength !== width * height * 4) throw new Error('Invalid quantized raster size')
  if (transparent) {
    // Binary ink with an ordered-dithered coverage band (see
    // sixelCoveragePaints): <25% transparent, ≥62.5% solid, in between by
    // 2×2 Bayer position. Only sources that actually carry intermediate
    // alpha change their mask; pure 0/255 rasters are byte-identical to the
    // old single-threshold promotion. Line art opts out of the dither: its
    // thin strokes sit inside the band, so the plain 25% threshold keeps them
    // continuous (see sixelCoveragePaintsThreshold).
    let index = 3
    for (let y = 0; y < height; y += 1) {
      for (let x = 0; x < width; x += 1) {
        const alpha = data[index]!
        data[index] = (request.lineArt === true ? alpha >= TRANSPARENT_COVERAGE_THRESHOLD : sixelCoveragePaints(alpha, x, y)) ? 255 : 0
        index += 4
      }
    }
  }
  const palette = new Set<number>()
  for (let index = 0; index < data.length; index += 4) {
    palette.add((data[index]! << 16) | (data[index + 1]! << 8) | data[index + 2]!)
  }
  if (palette.size > 256) throw new Error('Native palette budget exceeded')
  const colors = [...palette].map(color => [color >>> 16, (color >>> 8) & 255, color & 255] as [number, number, number])
  return { width, height, data, colors }
}

function encodeRegion(image: PreparedSixel, crop?: SixelCrop): SixelRaster {
  const { left, top, width, height } = crop ?? { left: 0, top: 0, width: image.width, height: image.height }
  if (![left, top, width, height].every(Number.isSafeInteger) || left < 0 || top < 0 ||
      width < 1 || height < 1 || left + width > image.width || top + height > image.height) {
    throw new Error('Invalid Sixel crop')
  }
  if (image.indices !== undefined && image.alphaBits !== undefined) {
    const rust = encodeWithRust(image, left, top, width, height)
    if (rust !== undefined) return rust
  }
  let pixels: Uint8Array
  if (image.data !== undefined) {
    if (left === 0 && width === image.width) {
      const view = image.data.subarray(top * width * 4, (top + height) * width * 4)
      // sixel 0.16 reads new Uint32Array(data.buffer), ignoring byteOffset.
      // A clipped view must start at buffer offset zero or it encodes old rows.
      pixels = view.byteOffset === 0 ? view : new Uint8Array(view)
    } else {
      pixels = new Uint8Array(width * height * 4)
      for (let y = 0; y < height; y++) {
        const start = ((top + y) * image.width + left) * 4
        pixels.set(image.data.subarray(start, start + width * 4), y * width * 4)
      }
    }
  } else {
    pixels = preparedRegionRgba(image, left, top, width, height)
  }
  // Re-encode the clipped rows using the SAME palette. Cropping must not change
  // quantization or stretch the source, including non-six-pixel-aligned offsets.
  const data = introducer(1) + sixelEncode(pixels, width, height, image.colors) + FINALIZER
  if (data.length > SIXEL_MAX_ENCODED_BYTES) throw new Error('Sixel output budget exceeded')
  return { width, height, data }
}

/** Worker-local LRU: scrolling reuses resized/quantized pixels, not just sources. */
export class SixelEncoderCache {
  private readonly images = new Map<string, PreparedSixel>()
  private bytes = 0

  async render({ assetKey, request }: SixelWorkerRequest): Promise<SixelWorkerResponse> {
    validateRasterBounds(request)
    let image = this.images.get(assetKey)
    const quantized = image === undefined
    if (!image) {
      if (!request.source) return { missing: true }
      image = await prepareSixel({ ...request, source: request.source })
      this.bytes += preparedBytes(image)
    } else {
      this.images.delete(assetKey)
    }
    this.images.set(assetKey, image)
    while (this.bytes > SIXEL_CACHE_BYTES || this.images.size > SIXEL_CACHE_ENTRIES) {
      const oldest = this.images.keys().next().value!
      this.bytes -= preparedBytes(this.images.get(oldest)!)
      this.images.delete(oldest)
    }
    if (image.width !== request.width || image.height !== request.height) throw new Error('Sixel cache geometry mismatch')
    return { raster: encodeRegion(image, request.crop), preparedKeys: [...this.images.keys()], quantized }
  }
}

/** ANSI themes use terminal color names which sharp does not understand. */
function resolveBackground(color: string): string | { r: number; g: number; b: number } {
  const ansi = /^ansi256\((\d+)\)$/u.exec(color)
  let index = ansi ? Number(ansi[1]) : -1
  if (color.startsWith('ansi:')) {
    const name = color.slice(5)
    const base = ['black', 'red', 'green', 'yellow', 'blue', 'magenta', 'cyan', 'white'].indexOf(name.replace(/Bright$/u, ''))
    if (base >= 0) index = base + (name.endsWith('Bright') ? 8 : 0)
    else if (name === 'gray' || name === 'grey') index = 8
  }
  if (index < 0 || index > 255) return color
  const [r, g, b] = fromRGBA8888(PALETTE_ANSI_256[index])
  return { r, g, b }
}
