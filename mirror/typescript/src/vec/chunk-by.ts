// `slice::chunk_by` and `chunk_by_mut`: the runs of a slice whose neighbours the predicate joins,
// each found from either end as it is asked for, the predicate handed each pair of neighbours in
// the order Rust's hands them.
import { debugStruct, fieldDebugStruct, finishDebugStruct } from "../fmt/builders.ts";
import type { FmtResult, Formatter } from "../fmt/fmt.ts";
import { Iter } from "../iter/iter.ts";
import { drop as dropClosure } from "../lang/closure.ts";
import { stdAt } from "../lang/std-site.ts";
import {
  CHUNK_BY_CLONE,
  CHUNK_BY_MUT_NEXT_BACK_CALLED,
  CHUNK_BY_MUT_NEXT_CALLED,
  CHUNK_BY_NEXT_BACK_CALLED,
  CHUNK_BY_NEXT_CALLED,
} from "../lang/std-locations.ts";
import { at } from "../lang/tracked.ts";
import type { Clone, Debug } from "../lang/traits.ts";
import type { Option } from "../option/option.ts";
import { some } from "../option/option.ts";
import { arrayOf, checked, type Slice, sliceMut } from "./indexing.ts";
import { Debug as DebugSlice } from "./records.ts";

export class ChunkBy<T, Piece extends Slice<T>> extends Iter<Piece> {
  constructor(
    readonly values: Slice<T>,
    readonly joins: (left: T, right: T) => boolean,
    /** Whether its runs are windows changed in place, which names its type `ChunkByMut`. */
    readonly mutable: boolean,
    readonly piece: (start: number, end: number) => Piece,
    public start: number = 0,
    public end: number = arrayOf(values).length,
  ) {
    super();
  }

  next(): Option<Piece> {
    const joins = at(this.joins, this.mutable ? CHUNK_BY_MUT_NEXT_CALLED : CHUNK_BY_NEXT_CALLED);
    if (this.start >= this.end) return null;
    let length = 1;
    while (this.start + length < this.end && joins(checked(this.values, this.start + length - 1), checked(this.values, this.start + length))) {
      length += 1;
    }
    const run = this.piece(this.start, this.start + length);
    this.start += length;
    return some(run);
  }

  override nextBack(): Option<Piece> {
    const joins = at(this.joins, this.mutable ? CHUNK_BY_MUT_NEXT_BACK_CALLED : CHUNK_BY_NEXT_BACK_CALLED);
    if (this.start >= this.end) return null;
    let length = 1;
    while (this.end - length > this.start && joins(checked(this.values, this.end - length - 1), checked(this.values, this.end - length))) {
      length += 1;
    }
    const run = this.piece(this.end - length, this.end);
    this.end -= length;
    return some(run);
  }

  override sizeHint(): [number, Option<number>] {
    return this.start >= this.end ? [0, some(0)] : [1, some(this.end - this.start)];
  }

  override drop(): undefined {
    return dropClosure(this.joins);
  }

  override last(): Option<Piece> {
    return this.nextBack();
  }

  /** `ChunkBy { slice }`, or `ChunkByMut`: what it has left of the slice. */
  debug(element: Debug<T>, formatter: Formatter): FmtResult {
    const left = arrayOf(this.values).slice(this.start, this.end);
    return finishDebugStruct(fieldDebugStruct(debugStruct(formatter, this.mutable ? "ChunkByMut" : "ChunkBy"), "slice", left, DebugSlice(element)));
  }
}

export function chunkBy<T>(values: Slice<T>, joins: (left: T, right: T) => boolean): ChunkBy<T, Slice<T>> {
  return new ChunkBy(values, joins, false, (start, end) => sliceMut(values, start, end));
}

export function chunkByMut<T>(values: Slice<T>, joins: (left: T, right: T) => boolean): ChunkBy<T, Slice<T>> {
  return new ChunkBy(values, joins, true, (start, end) => sliceMut(values, start, end));
}

/** `Clone` of `ChunkBy`: where it is, with a clone of its predicate. */
export function cloneChunkBy<T>(joins: Clone<(left: T, right: T) => boolean>): Clone<Iter<Slice<T>>> {
  return {
    clone: (chunks) => {
      if (!(chunks instanceof ChunkBy)) throw new Error("rydshift: a clone of runs of a slice no `chunk_by` made");
      const predicate = joins.clone(chunks.joins, stdAt(CHUNK_BY_CLONE));
      return new ChunkBy(chunks.values, predicate, chunks.mutable, chunks.piece, chunks.start, chunks.end);
    },
  };
}

export function debugChunkBy<T>(element: Debug<T>): Debug<Iter<Slice<T>>> {
  return {
    fmt: (chunks, formatter) => {
      if (chunks instanceof ChunkBy) return chunks.debug(element, formatter);
      throw new Error("rydshift: the `Debug` of runs of a slice no `chunk_by` made");
    },
  };
}
