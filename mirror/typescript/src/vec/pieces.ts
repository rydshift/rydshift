// The pieces a slice is cut into: runs of a size counted from its end, the runs between the
// elements a predicate matches, and its first or last elements as an array. Each piece is a
// window of the slice, shared or changed in place.
import { DebugBool } from "../bool/bool.ts";
import { debugStruct, fieldDebugStruct, finishDebugStruct } from "../fmt/builders.ts";
import type { FmtResult, Formatter } from "../fmt/fmt.ts";
import type { Clone, Debug } from "../lang/traits.ts";
import { Debug as DebugUsize } from "../num/integer/namespaces/usize.ts";
import { stdAt, type StdSite } from "../lang/std-site.ts";
import {
  SLICE_SPLIT_CLONE,
  SLICE_SPLIT_INCLUSIVE_CLONE,
  SLICE_SPLIT_INCLUSIVE_MUT_NEXT_BACK_CALLED,
  SLICE_SPLIT_INCLUSIVE_MUT_NEXT_CALLED,
  SLICE_SPLIT_INCLUSIVE_NEXT_BACK_CALLED,
  SLICE_SPLIT_INCLUSIVE_NEXT_CALLED,
  SLICE_SPLIT_MUT_NEXT_BACK_CALLED,
  SLICE_SPLIT_MUT_NEXT_CALLED,
  SLICE_SPLIT_NEXT_BACK_CALLED,
  SLICE_SPLIT_NEXT_CALLED,
} from "../lang/std-locations.ts";
import { at } from "../lang/tracked.ts";
import { Iter } from "../iter/iter.ts";
import type { Option } from "../option/option.ts";
import { some } from "../option/option.ts";
import { arrayOf, checked, length, type Slice, sliceMut } from "./indexing.ts";
import type { SliceMut } from "./slice-mut.ts";
import { Debug as DebugSlice } from "./records.ts";

/** How the runs between matches are cut, as Rust's iterator types each cut them. */
export type Cut = "split" | "inclusive";

/**
 * Where a split of a slice stands: what it splits, what it has left between `start` and `end`,
 * whether it is done, and how many pieces a counted one may still give.
 */
export interface PiecesAt<T> {
  readonly values: Slice<T>;
  readonly start: number;
  readonly end: number;
  readonly finished: boolean;
  readonly left: number | undefined;
}

/** Where each cut's iterator, shared and mutable, calls its predicate from the front and the back. */
const SPLIT_SITES: Readonly<Record<Cut, readonly [readonly [StdSite, StdSite], readonly [StdSite, StdSite]]>> = {
  split: [
    [SLICE_SPLIT_NEXT_CALLED, SLICE_SPLIT_NEXT_BACK_CALLED],
    [SLICE_SPLIT_MUT_NEXT_CALLED, SLICE_SPLIT_MUT_NEXT_BACK_CALLED],
  ],
  inclusive: [
    [SLICE_SPLIT_INCLUSIVE_NEXT_CALLED, SLICE_SPLIT_INCLUSIVE_NEXT_BACK_CALLED],
    [SLICE_SPLIT_INCLUSIVE_MUT_NEXT_CALLED, SLICE_SPLIT_INCLUSIVE_MUT_NEXT_BACK_CALLED],
  ],
};

/**
 * `slice::Split` and `slice::SplitInclusive`, and through `Pieces` the reversed and counted ones:
 * the runs of what is left between the elements `matches` says split it, each found as it is
 * asked for, from the front by `next` and from the back by `nextBack`.
 */
class Runs<T, Piece extends Slice<T>> extends Iter<Piece> {
  private start = 0;
  private end: number;
  private finished: boolean;

  constructor(
    private readonly values: Slice<T>,
    private readonly matches: (element: T) => boolean,
    private readonly cut: Cut,
    private readonly piece: (start: number, end: number) => Piece,
    /** Whether its pieces are windows changed in place, which names its type `..Mut`. */
    readonly mutable: boolean,
  ) {
    super();
    this.end = length(values);
    // An empty slice is one empty run when split, and none when split inclusively.
    this.finished = cut === "inclusive" && this.end === 0;
  }

  /** Where Rust's iterator of this cut calls its predicate, from the front or the back. */
  private site(backward: boolean): StdSite {
    const sites = SPLIT_SITES[this.cut][this.mutable ? 1 : 0];
    return sites[backward ? 1 : 0];
  }

  /** The first position at or past `from`, before `to`, whose element matches. */
  private position(from: number, to: number): number | undefined {
    const matches = at(this.matches, this.site(false));
    for (let index = from; index < to; index += 1) {
      if (matches(checked(this.values, index))) return index;
    }
    return undefined;
  }

  /** The last position before `to`, at or past `from`, whose element matches. */
  private lastPosition(from: number, to: number): number | undefined {
    const matches = at(this.matches, this.site(true));
    for (let index = to - 1; index >= from; index -= 1) {
      if (matches(checked(this.values, index))) return index;
    }
    return undefined;
  }

  /** A clone at the same place, splitting by the predicate's clone, which `Clone` of Rust's
   * iterator makes where the `cut` says. */
  cloneWith(matches: Clone<(element: T) => boolean>): Runs<T, Piece> {
    const site = this.cut === "split"
      ? stdAt(SLICE_SPLIT_CLONE)
      : stdAt(SLICE_SPLIT_INCLUSIVE_CLONE);
    const copy = new Runs(this.values, matches.clone(this.matches, site), this.cut, this.piece, this.mutable);
    copy.start = this.start;
    copy.end = this.end;
    copy.finished = this.finished;
    return copy;
  }

  /** Rust's name of the type that cuts the runs from the front. */
  get forwardName(): string {
    return (this.cut === "split" ? "Split" : "SplitInclusive") + (this.mutable ? "Mut" : "");
  }

  /** `name { v, finished }`: what is left of the slice, and whether it is done. */
  debugAs(name: string, item: Debug<T>, formatter: Formatter): FmtResult {
    const left = arrayOf(this.values).slice(this.start, this.end);
    const fields = fieldDebugStruct(debugStruct(formatter, name), "v", left, DebugSlice(item));
    return finishDebugStruct(fieldDebugStruct(fields, "finished", this.finished, DebugBool));
  }

  /** What is left, all of it, which ends the iterator. */
  finish(): Option<Piece> {
    if (this.finished) return null;
    this.finished = true;
    return some(this.piece(this.start, this.end));
  }

  next(): Option<Piece> {
    if (this.finished) return null;
    if (this.cut === "split") {
      const found = this.position(this.start, this.end);
      if (found === undefined) return this.finish();
      const run = this.piece(this.start, found);
      this.start = found + 1;
      return some(run);
    }
    const found = this.position(this.start, this.end);
    const stop = found === undefined ? this.end : found + 1;
    if (stop === this.end) this.finished = true;
    const run = this.piece(this.start, stop);
    this.start = stop;
    return some(run);
  }

  override nextBack(): Option<Piece> {
    if (this.finished) return null;
    if (this.cut === "split") {
      const found = this.lastPosition(this.start, this.end);
      if (found === undefined) return this.finish();
      const run = this.piece(found + 1, this.end);
      this.end = found;
      return some(run);
    }
    // The last element ends the last run whether or not it matches.
    const remainder = this.end > this.start ? this.end - 1 : this.end;
    const found = this.lastPosition(this.start, remainder);
    const begin = found === undefined ? this.start : found + 1;
    if (begin === this.start) this.finished = true;
    const run = this.piece(begin, this.end);
    this.end = begin;
    return some(run);
  }

  override sizeHint(): [number, Option<number>] {
    if (this.finished) return [0, some(0)];
    const left = this.end - this.start;
    return this.cut === "split" ? [1, some(left + 1)] : [1, some(Math.max(1, left))];
  }

  /** What splits it and how, which a worker's message copies. */
  get how(): { readonly matches: (element: T) => boolean; readonly cut: Cut } {
    return { matches: this.matches, cut: this.cut };
  }

  /** What it splits and where it stands. */
  get at(): Omit<PiecesAt<T>, "left"> {
    return { values: this.values, start: this.start, end: this.end, finished: this.finished };
  }

  /** Goes on from where `at` says one of the same slice stood. */
  resume(at: Omit<PiecesAt<T>, "left" | "values">): undefined {
    this.start = at.start;
    this.end = at.end;
    this.finished = at.finished;
  }
}

/** How a split of a slice was made: what splits it, how, and from which end. */
export interface PiecesMade<T> {
  readonly matches: (element: T) => boolean;
  readonly cut: Cut;
  readonly taking: Taking;
}

/** Which end `Pieces` takes runs from, and how many it gives before the rest. */
export interface Taking {
  readonly backward: boolean;
  /** `splitn`'s count; none for an iterator that gives every run. */
  readonly count: number | undefined;
}

/** `RSplit`, `SplitN` and `RSplitN` over the runs `Runs` cuts. */
export class Pieces<T, Piece extends Slice<T>> extends Iter<Piece> {
  private left: number | undefined;

  constructor(private readonly runs: Runs<T, Piece>, private readonly taking: Taking) {
    super();
    this.left = taking.count;
  }

  cloneWith(matches: Clone<(element: T) => boolean>): Pieces<T, Piece> {
    const copy = new Pieces(this.runs.cloneWith(matches), this.taking);
    copy.left = this.left;
    return copy;
  }

  /** What splits it, how, and from which end, which a worker's message copies. */
  get how(): PiecesMade<T> {
    return { ...this.runs.how, taking: this.taking };
  }

  /** What it splits and where it stands, which a worker's message copies. */
  get at(): PiecesAt<T> {
    return { ...this.runs.at, left: this.left };
  }

  /** Goes on from where `at` says a split of the same slice, made the same way, stood. */
  resume(at: PiecesAt<T>): undefined {
    this.runs.resume(at);
    this.left = at.left;
  }

  /** As Rust's writes it: `Split`, `SplitInclusive` and `RSplit` their runs, and `SplitN` and
   * `RSplitN` the `GenericSplitN` of the runs and the count left. */
  debug(item: Debug<T>, formatter: Formatter): FmtResult {
    const mutable = this.runs.mutable ? "Mut" : "";
    const runsName = this.taking.backward ? `RSplit${mutable}` : this.runs.forwardName;
    const count = this.left;
    if (count === undefined) return this.runs.debugAs(runsName, item, formatter);
    const inner: Debug<Runs<T, Piece>> = {
      fmt: (runs, nested) => {
        const generic = debugStruct(nested, "GenericSplitN");
        const iter: Debug<Runs<T, Piece>> = { fmt: (held, written) => held.debugAs(runsName, item, written) };
        return finishDebugStruct(fieldDebugStruct(fieldDebugStruct(generic, "iter", runs, iter), "count", count, DebugUsize));
      },
    };
    const name = (this.taking.backward ? "RSplitN" : "SplitN") + mutable;
    return finishDebugStruct(fieldDebugStruct(debugStruct(formatter, name), "inner", this.runs, inner));
  }

  private step(): Option<Piece> {
    return this.taking.backward ? this.runs.nextBack() : this.runs.next();
  }

  next(): Option<Piece> {
    if (this.left === undefined) return this.step();
    if (this.left === 0) return null;
    this.left -= 1;
    return this.left === 0 ? this.runs.finish() : this.step();
  }

  override nextBack(): Option<Piece> {
    return this.taking.backward ? this.runs.next() : this.runs.nextBack();
  }

  override sizeHint(): [number, Option<number>] {
    const [lower, upper] = this.runs.sizeHint();
    if (this.left === undefined) return [lower, upper];
    const count = this.left;
    return [Math.min(count, lower), upper === null ? some(count) : some(Math.min(count, upper))];
  }
}

/** How a run is lent: a window of the slice, and whether it is changed in place. */
interface Windowing<T, Piece extends Slice<T>> {
  piece(values: Slice<T>, start: number, end: number): Piece;
  readonly mutable: boolean;
}

/** The runs of `values`, cut as `cut` says, each a window of it. */
function runs<T, Piece extends Slice<T>>(
  values: Slice<T>,
  matches: (element: T) => boolean,
  cut: Cut,
  windowing: Windowing<T, Piece>,
): Runs<T, Piece> {
  return new Runs(values, matches, cut, (start, end) => windowing.piece(values, start, end), windowing.mutable);
}

function shared<T>(): Windowing<T, Slice<T>> {
  return { piece: (values, start, end) => sliceMut(values, start, end), mutable: false };
}

function lent<T>(): Windowing<T, SliceMut<T>> {
  return { piece: (values, start, end) => sliceMut(values, start, end), mutable: true };
}

const EVERY: Taking = { backward: false, count: undefined };
const BACKWARD: Taking = { backward: true, count: undefined };

/** A split of `values`, shared, made as `cut` and `taking` say. */
export function piecesOf<T>(values: Slice<T>, matches: (element: T) => boolean, cut: Cut, taking: Taking): Pieces<T, Slice<T>> {
  return new Pieces(runs(values, matches, cut, shared()), taking);
}

export function split<T>(values: Slice<T>, matches: (element: T) => boolean): Iter<Slice<T>> {
  return new Pieces(runs(values, matches, "split", shared()), EVERY);
}

export function splitMut<T>(values: T[] | SliceMut<T>, matches: (element: T) => boolean): Iter<SliceMut<T>> {
  return new Pieces(runs(values, matches, "split", lent()), EVERY);
}

export function rsplit<T>(values: Slice<T>, matches: (element: T) => boolean): Iter<Slice<T>> {
  return new Pieces(runs(values, matches, "split", shared()), BACKWARD);
}

export function rsplitMut<T>(values: T[] | SliceMut<T>, matches: (element: T) => boolean): Iter<SliceMut<T>> {
  return new Pieces(runs(values, matches, "split", lent()), BACKWARD);
}

export function splitn<T>(values: Slice<T>, count: number, matches: (element: T) => boolean): Iter<Slice<T>> {
  return new Pieces(runs(values, matches, "split", shared()), { backward: false, count });
}

export function splitnMut<T>(values: T[] | SliceMut<T>, count: number, matches: (element: T) => boolean): Iter<SliceMut<T>> {
  return new Pieces(runs(values, matches, "split", lent()), { backward: false, count });
}

export function rsplitn<T>(values: Slice<T>, count: number, matches: (element: T) => boolean): Iter<Slice<T>> {
  return new Pieces(runs(values, matches, "split", shared()), { backward: true, count });
}

export function rsplitnMut<T>(values: T[] | SliceMut<T>, count: number, matches: (element: T) => boolean): Iter<SliceMut<T>> {
  return new Pieces(runs(values, matches, "split", lent()), { backward: true, count });
}

export function splitInclusive<T>(values: Slice<T>, matches: (element: T) => boolean): Iter<Slice<T>> {
  return new Pieces(runs(values, matches, "inclusive", shared()), EVERY);
}

export function splitInclusiveMut<T>(values: T[] | SliceMut<T>, matches: (element: T) => boolean): Iter<SliceMut<T>> {
  return new Pieces(runs(values, matches, "inclusive", lent()), EVERY);
}

/** `first_chunk`: the first `size` elements as an array, where there are as many. */
export function firstChunk<T>(values: Slice<T>, size: number): Option<T[]> {
  if (length(values) < size) return null;
  return some(arrayOf(values).slice(0, size));
}

/** `last_chunk`: the last `size` elements as an array, where there are as many. */
export function lastChunk<T>(values: Slice<T>, size: number): Option<T[]> {
  const total = length(values);
  if (total < size) return null;
  return some(arrayOf(values).slice(total - size, total));
}

/** `split_first_chunk`: the first `size` elements as an array, and what follows them. */
export function splitFirstChunk<T>(values: Slice<T>, size: number): Option<[T[], Slice<T>]> {
  const total = length(values);
  if (total < size) return null;
  return some([arrayOf(values).slice(0, size), sliceMut(values, size, total)]);
}

/** `split_last_chunk`: what comes before the last `size` elements, and them as an array. */
export function splitLastChunk<T>(values: Slice<T>, size: number): Option<[Slice<T>, T[]]> {
  const total = length(values);
  if (total < size) return null;
  return some([sliceMut(values, 0, total - size), arrayOf(values).slice(total - size, total)]);
}

/** `as_array`: the slice as an array of `size` elements, where that is its length. */
export function asArray<T>(values: Slice<T>, size: number): Option<T[]> {
  if (length(values) !== size) return null;
  return some(arrayOf(values).slice());
}

/** `Clone` of the runs a predicate cuts, where the predicate is `Clone`. */
export function cloneSlicePieces<T>(matches: Clone<(element: T) => boolean>): Clone<Iter<Slice<T>>> {
  return {
    clone: (pieces) => {
      if (pieces instanceof Pieces) return pieces.cloneWith(matches);
      throw new Error("rydshift: a clone of the pieces of a slice that no split made");
    },
  };
}

/** `Debug` of the runs a predicate cuts, as each of Rust's types of them writes itself. */
export function debugSlicePieces<T>(item: Debug<T>): Debug<Iter<Slice<T>>> {
  return {
    fmt: (pieces, formatter) => {
      if (pieces instanceof Pieces) return pieces.debug(item, formatter);
      throw new Error("rydshift: the `Debug` of the pieces of a slice that no split made");
    },
  };
}
