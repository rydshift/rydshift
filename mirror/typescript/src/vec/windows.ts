// The windows of a slice: its chunks counted from the front or the end, exact or with a short
// last one, and its overlapping windows. Each iterator keeps the slice it windows, so its `Debug`
// writes what is left of it as Rust's does.
import { debugStruct, fieldDebugStruct, finishDebugStruct } from "../fmt/builders.ts";
import type { FmtResult, Formatter } from "../fmt/fmt.ts";
import { ArrayIter } from "../iter/iter.ts";
import { of } from "../iter/sources.ts";
import type { Location } from "../lang/location.ts";
import { LITERAL, panic } from "../lang/panic.ts";
import type { Debug } from "../lang/traits.ts";
import type { Option } from "../option/option.ts";
import { Debug as DebugUsize } from "../num/integer/namespaces/usize.ts";
import { arrayOf, length, type Slice, sliceMut } from "./indexing.ts";
import { Debug as DebugSlice } from "./records.ts";
import type { SliceMut } from "./slice-mut.ts";

/** Rust's type of the windows: how it cuts the slice, and its name. */
export type Windowed = "Chunks" | "ChunksExact" | "RChunks" | "RChunksExact" | "Windows";

/** Each way of cutting a slice into windows, in the order a worker's message names them by. */
export const WINDOWINGS: readonly Windowed[] = ["Chunks", "ChunksExact", "RChunks", "RChunksExact", "Windows"];

/**
 * The windows of `source`, `size` elements each, as `windowed` cuts them. `offset` is how many of
 * them a clone's original had given from the front when it was cloned; `emptied` is whether an
 * `nth` past the end emptied what is left, as Rust's does where `next` leaves it.
 */
export class SliceWindows<T, W> extends ArrayIter<W> {
  constructor(
    windows: readonly W[],
    readonly source: Slice<T>,
    readonly size: number,
    readonly windowed: Windowed,
    readonly offset = 0,
    public emptied = false,
  ) {
    super(windows);
  }

  override remade(values: readonly W[]): ArrayIter<W> {
    return new SliceWindows(values, this.source, this.size, this.windowed, this.offset + this.front, this.emptied);
  }

  override nth(index: number, dropItem?: (value: W) => void): Option<W> {
    const found = super.nth(index, dropItem);
    if (found === null) this.emptied = true;
    return found;
  }

  override nthBack(index: number, dropItem?: (value: W) => void): Option<W> {
    const found = super.nthBack(index, dropItem);
    if (found === null) this.emptied = true;
    return found;
  }

  /** As Rust's writes it: what is left of the slice as `v`, the head or tail an exact one leaves
   * as `rem`, and the size. */
  debug(item: Debug<T>, formatter: Formatter): FmtResult {
    const total = length(this.source);
    const size = this.size;
    const first = this.offset + this.front;
    const past = this.offset + this.back;
    const given = first < past;
    const window = (start: number, end: number) => arrayOf(this.source).slice(start, end);
    const shown = DebugSlice(item);
    const struct = debugStruct(formatter, this.windowed);
    switch (this.windowed) {
      case "Chunks": {
        const left = given ? window(first * size, Math.min(past * size, total)) : [];
        return finishDebugStruct(fieldDebugStruct(fieldDebugStruct(struct, "v", left, shown), "chunk_size", size, DebugUsize));
      }
      case "ChunksExact": {
        const left = window(first * size, past * size);
        const rem = window(total - (total % size), total);
        const fields = fieldDebugStruct(fieldDebugStruct(struct, "v", left, shown), "rem", rem, shown);
        return finishDebugStruct(fieldDebugStruct(fields, "chunk_size", size, DebugUsize));
      }
      case "RChunks": {
        const left = given ? window(Math.max(total - past * size, 0), total - first * size) : [];
        return finishDebugStruct(fieldDebugStruct(fieldDebugStruct(struct, "v", left, shown), "chunk_size", size, DebugUsize));
      }
      case "RChunksExact": {
        const left = window(total - past * size, total - first * size);
        const rem = window(0, total % size);
        const fields = fieldDebugStruct(fieldDebugStruct(struct, "v", left, shown), "rem", rem, shown);
        return finishDebugStruct(fieldDebugStruct(fields, "chunk_size", size, DebugUsize));
      }
      case "Windows": {
        const left = this.emptied ? [] : window(first, Math.min(past + size - 1, total));
        return finishDebugStruct(fieldDebugStruct(fieldDebugStruct(struct, "v", left, shown), "size", size, DebugUsize));
      }
    }
  }
}

/** `Debug` of a slice's windows, as each of Rust's types of them writes itself. */
export function debugSliceWindows<T>(item: Debug<T>): Debug<object> {
  return {
    fmt: (windows, formatter) => {
      if (windows instanceof SliceWindows) return windows.debug(item, formatter);
      throw new Error("rydshift: the `Debug` of the windows of a slice that no slice made");
    },
  };
}

function nonZero(size: number, what: string, at: Location | undefined): undefined {
  if (size === 0) panic(`${what} size must be non-zero`, LITERAL, "report", at);
  return undefined;
}

/** The starts of the chunks of `total` elements, `size` apart; `exact` leaves a short last one. */
function chunkStarts(total: number, size: number, exact: boolean): number[] {
  const starts: number[] = [];
  for (let start = 0; exact ? start + size <= total : start < total; start += size) starts.push(start);
  return starts;
}

/** The windows of `size` elements counted from the end, last first; `exact` leaves the head. */
function backRuns<T>(values: Slice<T>, size: number, exact: boolean): SliceMut<T>[] {
  const runs: SliceMut<T>[] = [];
  let end = length(values);
  while (end >= size) {
    runs.push(sliceMut(values, end - size, end));
    end -= size;
  }
  if (!exact && end > 0) runs.push(sliceMut(values, 0, end));
  return runs;
}

/** The windows of `size` elements that are copies of the slice's: overlapping, or its chunks. */
type Copied = "Windows" | "Chunks" | "ChunksExact";

function copies<T>(values: Slice<T>, size: number, windowed: Copied): T[][] {
  const array = arrayOf(values);
  if (windowed !== "Windows") return chunkStarts(array.length, size, windowed === "ChunksExact").map((start) => array.slice(start, start + size));
  const result: T[][] = [];
  for (let index = 0; index + size <= array.length; index += 1) result.push(array.slice(index, index + size));
  return result;
}

/** The windows `windowed` cuts `values` into, which a worker's message makes again as they were cut. */
export function windowsOf<T>(values: Slice<T>, size: number, windowed: Windowed): SliceWindows<T, Slice<T>> {
  const cut: Slice<T>[] = windowed === "RChunks" || windowed === "RChunksExact"
    ? backRuns(values, size, windowed === "RChunksExact")
    : copies(values, size, windowed);
  return new SliceWindows<T, Slice<T>>(cut, values, size, windowed);
}

export function windows<T>(values: Slice<T>, size: number, at?: Location): ArrayIter<T[]> {
  nonZero(size, "window", at);
  return new SliceWindows(copies(values, size, "Windows"), values, size, "Windows");
}

export function chunks<T>(values: Slice<T>, size: number, at?: Location): ArrayIter<T[]> {
  nonZero(size, "chunk", at);
  return new SliceWindows(copies(values, size, "Chunks"), values, size, "Chunks");
}

export function chunksExact<T>(values: Slice<T>, size: number, at?: Location): ArrayIter<Slice<T>> {
  nonZero(size, "chunk", at);
  return new SliceWindows<T, Slice<T>>(copies(values, size, "ChunksExact"), values, size, "ChunksExact");
}

/** `rchunks`: runs of `size` from the end, the last given the short head. */
export function rchunks<T>(values: Slice<T>, size: number, at?: Location): ArrayIter<Slice<T>> {
  nonZero(size, "chunk", at);
  return new SliceWindows<T, Slice<T>>(backRuns(values, size, false), values, size, "RChunks");
}

/** `rchunks_exact`: runs of exactly `size` from the end, leaving the short head. */
export function rchunksExact<T>(values: Slice<T>, size: number, at?: Location): ArrayIter<Slice<T>> {
  nonZero(size, "chunk", at);
  return new SliceWindows<T, Slice<T>>(backRuns(values, size, true), values, size, "RChunksExact");
}

/** `chunks_mut`: windows of `size` elements that each change the slice in place, the last
 * shorter where the length is not a multiple. */
export function chunksMut<T>(values: T[] | SliceMut<T>, size: number, at?: Location): ArrayIter<T[] | SliceMut<T>> {
  nonZero(size, "chunk", at);
  const total = length(values);
  return of<T[] | SliceMut<T>>(chunkStarts(total, size, false).map((start) => sliceMut(values, start, Math.min(start + size, total))));
}

/** `chunks_exact_mut`: windows of exactly `size` elements that change the slice in place. */
export function chunksExactMut<T>(values: T[] | SliceMut<T>, size: number, at?: Location): ArrayIter<T[] | SliceMut<T>> {
  nonZero(size, "chunk", at);
  const total = length(values);
  const windows = chunkStarts(total, size, true).map((start) => sliceMut(values, start, start + size));
  return new ExactChunksMut<T>(windows, sliceMut(values, total - (total % size), total));
}

/** Exact chunks lent mutably, with what they leave over, which `into_remainder` lends. */
export class ExactChunksMut<T> extends ArrayIter<T[] | SliceMut<T>> {
  constructor(
    windows: readonly (T[] | SliceMut<T>)[],
    readonly remainder: T[] | SliceMut<T>,
  ) {
    super(windows);
  }
}

/** `ChunksExact::remainder` and `RChunksExact::remainder`: what is left over of the slice, at its end or its start. */
export function chunksRemainder<T>(chunks: ArrayIter<Slice<T>>): Slice<T> {
  if (!(chunks instanceof SliceWindows)) return panic("rydshift: the remainder of what no exact chunks of a slice made");
  const total = length(chunks.source);
  const left = total % chunks.size;
  return chunks.windowed === "RChunksExact" ? sliceMut(chunks.source, 0, left) : sliceMut(chunks.source, total - left, total);
}

/** `ChunksExactMut::into_remainder` and `RChunksExactMut::into_remainder`: what is left over, lent mutably. */
export function chunksIntoRemainder<T>(chunks: ArrayIter<T[] | SliceMut<T>>): T[] | SliceMut<T> {
  return chunks instanceof ExactChunksMut ? chunks.remainder : panic("rydshift: the remainder of what no exact chunks of a slice made");
}

export function rchunksMut<T>(values: T[] | SliceMut<T>, size: number, at?: Location): ArrayIter<T[] | SliceMut<T>> {
  nonZero(size, "chunk", at);
  return of<T[] | SliceMut<T>>(backRuns(values, size, false));
}

export function rchunksExactMut<T>(values: T[] | SliceMut<T>, size: number, at?: Location): ArrayIter<T[] | SliceMut<T>> {
  nonZero(size, "chunk", at);
  return new ExactChunksMut<T>(backRuns(values, size, true), sliceMut(values, 0, length(values) % size));
}
