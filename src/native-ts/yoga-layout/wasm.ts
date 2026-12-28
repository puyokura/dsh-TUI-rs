/**
 * WebAssembly-backed implementation of the Yoga node API.
 *
 * The layout algorithm and node tree live in rust/crates/dsh-tui-yoga, which
 * wraps the pure-Rust Yoga port in rust/vendor/yoga-layout-rs. This module
 * keeps the same Node surface used by src/ink/layout/yoga.ts and the existing
 * Yoga enum values. When the wasm module is unavailable, createYogaNode falls
 * back to the TypeScript implementation in ./index.ts.
 */
import { existsSync, readFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import LegacyYoga, { getYogaCounters as legacyGetYogaCounters } from './index.js'
import type { Config, MeasureFunction } from './index.js'
import {
  Align,
  BoxSizing,
  Direction,
  Display,
  Edge,
  FlexDirection,
  Gutter,
  Justify,
  MeasureMode,
  Overflow,
  PositionType,
  Unit,
  Wrap,
} from './enums.js'

export * from './enums.js'
export type { Config, MeasureFunction } from './index.js'

type Value = { unit: number; value: number }
type Style = {
  direction: Direction
  flexDirection: FlexDirection
  justifyContent: Justify
  alignItems: Align
  alignSelf: Align
  alignContent: Align
  flexWrap: Wrap
  overflow: Overflow
  display: Display
  positionType: PositionType
  flexGrow: number
  flexShrink: number
  flexBasis: Value
  margin: Value[]
  padding: Value[]
  border: Value[]
  position: Value[]
  gap: Value[]
  width: Value
  height: Value
  minWidth: Value
  minHeight: Value
  maxWidth: Value
  maxHeight: Value
}
type Layout = {
  left: number
  top: number
  width: number
  height: number
  measuredWidth: number
  border: [number, number, number, number]
  padding: [number, number, number, number]
  margin: [number, number, number, number]
}

const UNDEFINED_VALUE: Value = { unit: Unit.Undefined, value: NaN }
const AUTO_VALUE: Value = { unit: Unit.Auto, value: NaN }

function pointValue(v: number): Value {
  return { unit: Unit.Point, value: v }
}
function percentValue(v: number): Value {
  return { unit: Unit.Percent, value: v }
}
function parseDimension(v: number | string | undefined): Value {
  if (v === undefined) return UNDEFINED_VALUE
  if (v === 'auto') return AUTO_VALUE
  if (typeof v === 'number') {
    return Number.isFinite(v) ? pointValue(v) : UNDEFINED_VALUE
  }
  if (typeof v === 'string' && v.endsWith('%')) {
    return percentValue(parseFloat(v))
  }
  const n = parseFloat(v)
  return Number.isNaN(n) ? UNDEFINED_VALUE : pointValue(n)
}
function defaultStyle(): Style {
  return {
    direction: Direction.Inherit,
    flexDirection: FlexDirection.Column,
    justifyContent: Justify.FlexStart,
    alignItems: Align.Stretch,
    alignSelf: Align.Auto,
    alignContent: Align.FlexStart,
    flexWrap: Wrap.NoWrap,
    overflow: Overflow.Visible,
    display: Display.Flex,
    positionType: PositionType.Relative,
    flexGrow: 0,
    flexShrink: 0,
    flexBasis: AUTO_VALUE,
    margin: new Array(9).fill(UNDEFINED_VALUE),
    padding: new Array(9).fill(UNDEFINED_VALUE),
    border: new Array(9).fill(UNDEFINED_VALUE),
    position: new Array(9).fill(UNDEFINED_VALUE),
    gap: new Array(3).fill(UNDEFINED_VALUE),
    width: AUTO_VALUE,
    height: AUTO_VALUE,
    minWidth: UNDEFINED_VALUE,
    minHeight: UNDEFINED_VALUE,
    maxWidth: UNDEFINED_VALUE,
    maxHeight: UNDEFINED_VALUE,
  }
}
function defaultLayout(): Layout {
  return {
    left: 0,
    top: 0,
    width: 0,
    height: 0,
    measuredWidth: NaN,
    border: [0, 0, 0, 0],
    padding: [0, 0, 0, 0],
    margin: [0, 0, 0, 0],
  }
}
function physicalEdge(edge: Edge): number {
  switch (edge) {
    case Edge.Left:
    case Edge.Start:
      return 0
    case Edge.Top:
      return 1
    case Edge.Right:
    case Edge.End:
      return 2
    case Edge.Bottom:
      return 3
    default:
      return 0
  }
}

interface YogaWasmExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory
  alloc(size: number): number
  dealloc(ptr: number, size: number): void
  result_ptr(): number
  node_create(): number
  node_free_recursive(handle: number): void
  node_insert_child(parent: number, child: number, index: number): void
  node_remove_child(parent: number, child: number): void
  node_mark_dirty(handle: number): void
  node_is_dirty(handle: number): number
  node_set_measured(handle: number, measured: number): void
  node_set_reference_baseline(handle: number, value: number): void
  node_set_always_forms_containing_block(handle: number, value: number): void
  node_set_style_enum(handle: number, property: number, value: number): void
  node_set_dimension(handle: number, which: number, unit: number, value: number): void
  node_set_flex_basis(handle: number, unit: number, value: number): void
  node_set_flex_grow(handle: number, has: number, value: number): void
  node_set_flex_shrink(handle: number, has: number, value: number): void
  node_set_flex(handle: number, has: number, value: number): void
  node_set_edge_length(handle: number, property: number, edge: number, unit: number, value: number): void
  node_set_border(handle: number, edge: number, value: number): void
  node_set_gap(handle: number, gutter: number, unit: number, value: number): void
  node_set_aspect_ratio(handle: number, has: number, value: number): void
  node_copy_style(from: number, to: number): void
  node_calculate_layout(root: number, width: number, height: number, direction: number): number
  get_counters(): number
}

type LoaderState =
  | { readonly kind: 'unchecked' }
  | { readonly kind: 'ready'; readonly exports: YogaWasmExports }
  | { readonly kind: 'unavailable' }

let state: LoaderState = { kind: 'unchecked' }
let wasmMemory: WebAssembly.Memory | undefined
const nodesById = new Map<number, WasmNode>()
const decoder = new TextDecoder()

function jsMeasure(
  nodeId: number,
  width: number,
  widthMode: number,
  height: number,
  heightMode: number,
  outPtr: number,
): void {
  const node = nodesById.get(nodeId)
  const fn = node?.measureFunc
  let result: { width: number; height: number } = { width: 0, height: 0 }
  if (fn !== undefined && fn !== null) {
    result = fn(width, widthMode as MeasureMode, height, heightMode as MeasureMode)
  }
  if (wasmMemory !== undefined) {
    const view = new Float64Array(wasmMemory.buffer, outPtr, 2)
    view[0] = result.width
    view[1] = result.height
  }
}

function findWasm(): string | undefined {
  if (process.env.DSH_TUI_YOGA_RUST === '0') return undefined
  const env = process.env.DSH_TUI_YOGA_WASM
  if (env !== undefined && env !== '' && existsSync(env)) return env
  const candidates: string[] = []
  const relative = 'rust/target/wasm32-unknown-unknown/release/dsh_tui_yoga.wasm'
  candidates.push(join(process.cwd(), relative))
  try {
    let dir = dirname(fileURLToPath(import.meta.url))
    for (let depth = 0; depth < 8; depth += 1) {
      candidates.push(join(dir, relative))
      candidates.push(join(dir, 'rust', 'wasm', 'dsh_tui_yoga.wasm'))
      const parent = dirname(dir)
      if (parent === dir) break
      dir = parent
    }
  } catch {
    // import.meta.url is unavailable in an unusual loader; cwd candidate remains.
  }
  for (const candidate of candidates) {
    if (existsSync(candidate)) return candidate
  }
  return undefined
}

function load(): YogaWasmExports | undefined {
  if (state.kind !== 'unchecked') {
    return state.kind === 'ready' ? state.exports : undefined
  }
  const path = findWasm()
  if (path === undefined) {
    state = { kind: 'unavailable' }
    return undefined
  }
  try {
    const module = new WebAssembly.Module(readFileSync(path))
    const instance = new WebAssembly.Instance(module, {
      env: { js_measure: jsMeasure },
    })
    const exports = instance.exports as YogaWasmExports
    if (
      typeof exports.node_create !== 'function' ||
      typeof exports.node_calculate_layout !== 'function' ||
      typeof exports.alloc !== 'function' ||
      typeof exports.dealloc !== 'function' ||
      typeof exports.result_ptr !== 'function' ||
      exports.memory === undefined
    ) {
      state = { kind: 'unavailable' }
      return undefined
    }
    wasmMemory = exports.memory
    state = { kind: 'ready', exports }
    return exports
  } catch {
    state = { kind: 'unavailable' }
    return undefined
  }
}

function readResult(exports: YogaWasmExports, length: number): string {
  const pointer = exports.result_ptr()
  return decoder.decode(new Uint8Array(exports.memory.buffer, pointer, length))
}

export function yogaRustAvailable(): boolean {
  return load() !== undefined
}

export class WasmNode {
  id: number
  style: Style = defaultStyle()
  layout: Layout = defaultLayout()
  parent: WasmNode | null = null
  children: WasmNode[] = []
  config: Config | undefined
  private _measureFunc: MeasureFunction | null = null
  private _referenceBaseline = false
  private _aspectRatio: number | undefined

  constructor(id: number, config?: Config) {
    this.id = id
    this.config = config
    nodesById.set(id, this)
  }

  get measureFunc(): MeasureFunction | null {
    return this._measureFunc
  }
  set measureFunc(fn: MeasureFunction | null) {
    this._measureFunc = fn
    const exports = load()
    if (exports !== undefined) {
      exports.node_set_measured(this.id, fn === null ? 0 : 1)
    }
  }

  insertChild(child: WasmNode, index: number): void {
    const clamped = Math.max(0, Math.min(index, this.children.length))
    child.parent = this
    this.children.splice(clamped, 0, child)
    load()?.node_insert_child(this.id, child.id, clamped)
  }
  removeChild(child: WasmNode): void {
    const idx = this.children.indexOf(child)
    if (idx >= 0) {
      this.children.splice(idx, 1)
      child.parent = null
      load()?.node_remove_child(this.id, child.id)
    }
  }
  getChild(index: number): WasmNode {
    return this.children[index]!
  }
  getChildCount(): number {
    return this.children.length
  }
  getParent(): WasmNode | null {
    return this.parent
  }

  free(): void {
    this.freeRecursive()
  }
  freeRecursive(): void {
    const detach = (node: WasmNode): void => {
      for (const child of [...node.children]) detach(child)
      nodesById.delete(node.id)
      node.children = []
      node.parent = null
      node._measureFunc = null
    }
    if (this.parent !== null) {
      const idx = this.parent.children.indexOf(this)
      if (idx >= 0) this.parent.children.splice(idx, 1)
    }
    detach(this)
    load()?.node_free_recursive(this.id)
  }
  reset(): void {
    if (this.parent !== null) this.parent.removeChild(this)
    this.freeRecursive()
    const exports = load()
    if (exports !== undefined) {
      this.id = exports.node_create()
      nodesById.set(this.id, this)
    }
    this.style = defaultStyle()
    this.layout = defaultLayout()
    this.parent = null
    this.children = []
    this._measureFunc = null
    this._referenceBaseline = false
    this._aspectRatio = undefined
  }

  markDirty(): void {
    load()?.node_mark_dirty(this.id)
  }
  isDirty(): boolean {
    return (load()?.node_is_dirty(this.id) ?? 0) !== 0
  }
  hasNewLayout(): boolean {
    return true
  }
  markLayoutSeen(): void {}

  setMeasureFunc(fn: MeasureFunction | null): void {
    this.measureFunc = fn
    this.markDirty()
  }
  unsetMeasureFunc(): void {
    this.measureFunc = null
    this.markDirty()
  }

  getComputedLeft(): number {
    return this.layout.left
  }
  getComputedTop(): number {
    return this.layout.top
  }
  getComputedWidth(): number {
    return this.layout.width
  }
  getComputedMeasureWidth(): number {
    return this.layout.measuredWidth
  }
  getComputedHeight(): number {
    return this.layout.height
  }
  getComputedRight(): number {
    return this.parent ? this.parent.layout.width - this.layout.left - this.layout.width : 0
  }
  getComputedBottom(): number {
    return this.parent ? this.parent.layout.height - this.layout.top - this.layout.height : 0
  }
  getComputedLayout(): { left: number; top: number; right: number; bottom: number; width: number; height: number } {
    return {
      left: this.layout.left,
      top: this.layout.top,
      right: this.getComputedRight(),
      bottom: this.getComputedBottom(),
      width: this.layout.width,
      height: this.layout.height,
    }
  }
  getComputedBorder(edge: Edge): number {
    return this.layout.border[physicalEdge(edge)]!
  }
  getComputedPadding(edge: Edge): number {
    return this.layout.padding[physicalEdge(edge)]!
  }
  getComputedMargin(edge: Edge): number {
    return this.layout.margin[physicalEdge(edge)]!
  }

  private setDimension(which: number, value: Value): void {
    load()?.node_set_dimension(this.id, which, value.unit, value.value)
  }
  private setEdge(property: number, edge: Edge, value: Value): void {
    load()?.node_set_edge_length(this.id, property, edge, value.unit, value.value)
  }
  private setEnum(property: number, value: number): void {
    load()?.node_set_style_enum(this.id, property, value)
  }

  setWidth(v: number | 'auto' | string | undefined): void {
    this.style.width = parseDimension(v)
    this.setDimension(0, this.style.width)
  }
  setWidthPercent(v: number): void {
    this.style.width = percentValue(v)
    this.setDimension(0, this.style.width)
  }
  setWidthAuto(): void {
    this.style.width = AUTO_VALUE
    this.setDimension(0, this.style.width)
  }
  setHeight(v: number | 'auto' | string | undefined): void {
    this.style.height = parseDimension(v)
    this.setDimension(1, this.style.height)
  }
  setHeightPercent(v: number): void {
    this.style.height = percentValue(v)
    this.setDimension(1, this.style.height)
  }
  setHeightAuto(): void {
    this.style.height = AUTO_VALUE
    this.setDimension(1, this.style.height)
  }
  setMinWidth(v: number | string | undefined): void {
    this.style.minWidth = parseDimension(v)
    this.setDimension(2, this.style.minWidth)
  }
  setMinWidthPercent(v: number): void {
    this.style.minWidth = percentValue(v)
    this.setDimension(2, this.style.minWidth)
  }
  setMinHeight(v: number | string | undefined): void {
    this.style.minHeight = parseDimension(v)
    this.setDimension(3, this.style.minHeight)
  }
  setMinHeightPercent(v: number): void {
    this.style.minHeight = percentValue(v)
    this.setDimension(3, this.style.minHeight)
  }
  setMaxWidth(v: number | string | undefined): void {
    this.style.maxWidth = parseDimension(v)
    this.setDimension(4, this.style.maxWidth)
  }
  setMaxWidthPercent(v: number): void {
    this.style.maxWidth = percentValue(v)
    this.setDimension(4, this.style.maxWidth)
  }
  setMaxHeight(v: number | string | undefined): void {
    this.style.maxHeight = parseDimension(v)
    this.setDimension(5, this.style.maxHeight)
  }
  setMaxHeightPercent(v: number): void {
    this.style.maxHeight = percentValue(v)
    this.setDimension(5, this.style.maxHeight)
  }

  setFlexDirection(dir: FlexDirection): void {
    this.style.flexDirection = dir
    this.setEnum(1, dir)
  }
  setFlexGrow(v: number | undefined): void {
    this.style.flexGrow = v ?? 0
    load()?.node_set_flex_grow(this.id, 1, v ?? 0)
  }
  setFlexShrink(v: number | undefined): void {
    this.style.flexShrink = v ?? 0
    load()?.node_set_flex_shrink(this.id, 1, v ?? 0)
  }
  setFlex(v: number | undefined): void {
    if (v === undefined) {
      this.style.flexGrow = 0
      this.style.flexShrink = 0
      this.style.flexBasis = AUTO_VALUE
    } else if (v > 0) {
      this.style.flexGrow = v
      this.style.flexShrink = 1
      this.style.flexBasis = pointValue(0)
    } else if (v < 0) {
      this.style.flexGrow = 0
      this.style.flexShrink = -v
      this.style.flexBasis = pointValue(0)
    } else {
      this.style.flexGrow = 0
      this.style.flexShrink = 0
      this.style.flexBasis = pointValue(0)
    }
    load()?.node_set_flex(this.id, v === undefined ? 0 : 1, v ?? 0)
  }
  setFlexBasis(v: number | 'auto' | string | undefined): void {
    this.style.flexBasis = parseDimension(v)
    load()?.node_set_flex_basis(this.id, this.style.flexBasis.unit, this.style.flexBasis.value)
  }
  setFlexBasisPercent(v: number): void {
    this.style.flexBasis = percentValue(v)
    load()?.node_set_flex_basis(this.id, this.style.flexBasis.unit, this.style.flexBasis.value)
  }
  setFlexBasisAuto(): void {
    this.style.flexBasis = AUTO_VALUE
    load()?.node_set_flex_basis(this.id, this.style.flexBasis.unit, this.style.flexBasis.value)
  }
  setFlexWrap(wrapValue: Wrap): void {
    this.style.flexWrap = wrapValue
    this.setEnum(7, wrapValue)
  }
  setAlignItems(a: Align): void {
    this.style.alignItems = a
    this.setEnum(4, a)
  }
  setAlignSelf(a: Align): void {
    this.style.alignSelf = a
    this.setEnum(5, a)
  }
  setAlignContent(a: Align): void {
    this.style.alignContent = a
    this.setEnum(3, a)
  }
  setJustifyContent(j: Justify): void {
    this.style.justifyContent = j
    this.setEnum(2, j)
  }
  setDisplay(d: Display): void {
    this.style.display = d
    this.setEnum(9, d)
  }
  getDisplay(): Display {
    return this.style.display
  }
  setPositionType(t: PositionType): void {
    this.style.positionType = t
    this.setEnum(6, t)
  }
  setPosition(edge: Edge, v: number | string | undefined): void {
    this.style.position[edge] = parseDimension(v)
    this.setEdge(2, edge, this.style.position[edge]!)
  }
  setPositionPercent(edge: Edge, v: number): void {
    this.style.position[edge] = percentValue(v)
    this.setEdge(2, edge, this.style.position[edge]!)
  }
  setPositionAuto(edge: Edge): void {
    this.style.position[edge] = AUTO_VALUE
    this.setEdge(2, edge, this.style.position[edge]!)
  }
  setOverflow(o: Overflow): void {
    this.style.overflow = o
    this.setEnum(8, o)
  }
  setDirection(d: Direction): void {
    this.style.direction = d
    this.setEnum(0, d)
  }
  setBoxSizing(_: BoxSizing): void {}
  setMargin(edge: Edge, v: number | 'auto' | string | undefined): void {
    this.style.margin[edge] = parseDimension(v)
    this.setEdge(0, edge, this.style.margin[edge]!)
  }
  setMarginPercent(edge: Edge, v: number): void {
    this.style.margin[edge] = percentValue(v)
    this.setEdge(0, edge, this.style.margin[edge]!)
  }
  setMarginAuto(edge: Edge): void {
    this.style.margin[edge] = AUTO_VALUE
    this.setEdge(0, edge, this.style.margin[edge]!)
  }
  setPadding(edge: Edge, v: number | string | undefined): void {
    this.style.padding[edge] = parseDimension(v)
    this.setEdge(1, edge, this.style.padding[edge]!)
  }
  setPaddingPercent(edge: Edge, v: number): void {
    this.style.padding[edge] = percentValue(v)
    this.setEdge(1, edge, this.style.padding[edge]!)
  }
  setBorder(edge: Edge, v: number | undefined): void {
    this.style.border[edge] = v === undefined ? UNDEFINED_VALUE : pointValue(v)
    load()?.node_set_border(this.id, edge, v ?? 0)
  }
  setGap(gutter: Gutter, v: number | string | undefined): void {
    this.style.gap[gutter] = parseDimension(v)
    load()?.node_set_gap(this.id, gutter, this.style.gap[gutter]!.unit, this.style.gap[gutter]!.value)
  }
  setGapPercent(gutter: Gutter, v: number): void {
    this.style.gap[gutter] = percentValue(v)
    load()?.node_set_gap(this.id, gutter, this.style.gap[gutter]!.unit, this.style.gap[gutter]!.value)
  }

  getFlexDirection(): FlexDirection {
    return this.style.flexDirection
  }
  getJustifyContent(): Justify {
    return this.style.justifyContent
  }
  getAlignItems(): Align {
    return this.style.alignItems
  }
  getAlignSelf(): Align {
    return this.style.alignSelf
  }
  getAlignContent(): Align {
    return this.style.alignContent
  }
  getFlexGrow(): number {
    return this.style.flexGrow
  }
  getFlexShrink(): number {
    return this.style.flexShrink
  }
  getFlexBasis(): Value {
    return this.style.flexBasis
  }
  getFlexWrap(): Wrap {
    return this.style.flexWrap
  }
  getWidth(): Value {
    return this.style.width
  }
  getHeight(): Value {
    return this.style.height
  }
  getOverflow(): Overflow {
    return this.style.overflow
  }
  getPositionType(): PositionType {
    return this.style.positionType
  }
  getDirection(): Direction {
    return this.style.direction
  }
  copyStyle(node: WasmNode): void {
    load()?.node_copy_style(node.id, this.id)
    this.style = {
      ...node.style,
      margin: [...node.style.margin],
      padding: [...node.style.padding],
      border: [...node.style.border],
      position: [...node.style.position],
      gap: [...node.style.gap],
    }
  }
  setDirtiedFunc(_: unknown): void {}
  unsetDirtiedFunc(): void {}
  setIsReferenceBaseline(v: boolean): void {
    this._referenceBaseline = v
    load()?.node_set_reference_baseline(this.id, v ? 1 : 0)
  }
  isReferenceBaseline(): boolean {
    return this._referenceBaseline
  }
  setAspectRatio(v: number | undefined): void {
    this._aspectRatio = v
    load()?.node_set_aspect_ratio(this.id, v === undefined ? 0 : 1, v ?? 0)
  }
  getAspectRatio(): number {
    return this._aspectRatio ?? 0
  }
  setAlwaysFormsContainingBlock(v: boolean): void {
    load()?.node_set_always_forms_containing_block(this.id, v ? 1 : 0)
  }

  calculateLayout(ownerWidth?: number, ownerHeight?: number, directionValue: Direction = Direction.LTR): void {
    const exports = load()
    if (exports === undefined) return
    const width = ownerWidth === undefined ? NaN : ownerWidth
    const height = ownerHeight === undefined ? NaN : ownerHeight
    const length = exports.node_calculate_layout(this.id, width, height, directionValue)
    if (length < 0) return
    let layouts: unknown
    try {
      layouts = JSON.parse(readResult(exports, length))
    } catch {
      return
    }
    if (!Array.isArray(layouts)) return
    for (const raw of layouts) {
      if (raw === null || typeof raw !== 'object') continue
      const item = raw as Record<string, unknown>
      const id = item['id']
      if (typeof id !== 'number') continue
      const node = nodesById.get(id)
      if (node === undefined) continue
      const num = (value: unknown): number => (typeof value === 'number' ? value : NaN)
      const arr = (value: unknown): [number, number, number, number] => {
        if (!Array.isArray(value) || value.length !== 4) return [0, 0, 0, 0]
        return value.map(entry => (typeof entry === 'number' ? entry : 0)) as [number, number, number, number]
      }
      node.layout.left = num(item['left'])
      node.layout.top = num(item['top'])
      node.layout.width = num(item['width'])
      node.layout.height = num(item['height'])
      node.layout.measuredWidth = num(item['measuredWidth'])
      node.layout.border = arr(item['border'])
      node.layout.padding = arr(item['padding'])
      node.layout.margin = arr(item['margin'])
    }
  }
}

export type YogaNode = WasmNode

export function createYogaNode(config?: Config): WasmNode {
  const exports = load()
  if (exports === undefined) {
    return LegacyYoga.Node.create(config) as unknown as WasmNode
  }
  return new WasmNode(exports.node_create(), config)
}

export function getYogaCounters(): { visited: number; measured: number; cacheHits: number; live: number } {
  const exports = load()
  if (exports === undefined) return legacyGetYogaCounters()
  try {
    const length = exports.get_counters()
    if (length < 0) return { visited: 0, measured: 0, cacheHits: 0, live: 0 }
    const raw = JSON.parse(readResult(exports, length)) as Record<string, unknown>
    return {
      visited: Number(raw['visited'] ?? 0),
      measured: Number(raw['measured'] ?? 0),
      cacheHits: Number(raw['cacheHits'] ?? 0),
      live: Number(raw['live'] ?? 0),
    }
  } catch {
    return { visited: 0, measured: 0, cacheHits: 0, live: 0 }
  }
}
