// `Vec::extract_if`: what the closure picks of a range of the vector, taken out as the iterator
// steps. Rust's moves what it keeps into the gaps as it goes and the rest once it is dropped; this
// takes each pick out at once, which leaves the vector as Rust's leaves it at every step.
import { debugStruct, fieldDebugStruct, finishNonExhaustiveDebugStruct } from "../fmt/builders.ts";
import type { FmtResult, Formatter } from "../fmt/fmt.ts";
import { Iter } from "../iter/iter.ts";
import { drop as dropClosure } from "../lang/closure.ts";
import { indexRef, type Ref } from "../lang/ref.ts";
import { stdAt } from "../lang/std-site.ts";
import { VEC_EXTRACT_IF_NEXT_CALLED, VEC_EXTRACT_IF_RANGE } from "../lang/std-locations.ts";
import { calledAt } from "../lang/tracked.ts";
import type { Debug } from "../lang/traits.ts";
import { type Option, some } from "../option/option.ts";
import { sliceRange, type SliceRange } from "../slice/range.ts";
import { checked } from "./indexing.ts";
import { Debug as DebugSlice } from "./records.ts";

export class ExtractIf<T, Place> extends Iter<T> {
  constructor(
    readonly values: T[],
    readonly picks: (value: Place) => boolean,
    readonly place: (values: T[], index: number) => Place,
    /** Where the next element to ask about is, and where the range ends. */
    public index: number,
    public end: number,
  ) {
    super();
  }

  next(): Option<T> {
    while (this.index < this.end) {
      // The index moves only once the closure returns, so one that panics leaves its element.
      if (calledAt(this.picks, VEC_EXTRACT_IF_NEXT_CALLED, this.place(this.values, this.index))) {
        const taken = checked(this.values, this.index);
        this.values.splice(this.index, 1);
        this.end -= 1;
        return some(taken);
      }
      this.index += 1;
    }
    return null;
  }

  override sizeHint(): [number, Option<number>] {
    return [0, some(this.end - this.index)];
  }

  override drop(): undefined {
    return dropClosure(this.picks);
  }

  /** `ExtractIf { retained, remainder, skipped_tail, .. }`. */
  debug(element: Debug<T>, formatter: Formatter): FmtResult {
    const slice = DebugSlice(element);
    let fields = debugStruct(formatter, "ExtractIf");
    fields = fieldDebugStruct(fields, "retained", this.values.slice(0, this.index), slice);
    fields = fieldDebugStruct(fields, "remainder", this.values.slice(this.index, this.end), slice);
    fields = fieldDebugStruct(fields, "skipped_tail", this.values.slice(this.end), slice);
    return finishNonExhaustiveDebugStruct(fields);
  }
}

/** The `Debug` of an `extract_if`'s iterator, of the record of its elements. */
export function debugExtractIf<T>(element: Debug<T>): Debug<Iter<T>> {
  return {
    fmt: (extracting, formatter) => {
      if (extracting instanceof ExtractIf) return extracting.debug(element, formatter);
      throw new Error("rydshift: the `Debug` of an `ExtractIf` no `extract_if` made");
    },
  };
}

/** `extract_if` of a vector whose elements are held by value: the closure is handed a place. */
export function extractIf<T>(values: T[], range: SliceRange, picks: (value: Ref<T>) => boolean): ExtractIf<T, Ref<T>> {
  const [start, end] = sliceRange(range, values.length, stdAt(VEC_EXTRACT_IF_RANGE));
  return new ExtractIf(values, picks, indexRef, start, end);
}

/** `extract_if` of a vector of the runtime's objects, which the closure changes in place. */
export function extractIfObjects<T extends object>(
  values: T[],
  range: SliceRange,
  picks: (value: T) => boolean,
): ExtractIf<T, T> {
  const [start, end] = sliceRange(range, values.length, stdAt(VEC_EXTRACT_IF_RANGE));
  return new ExtractIf(values, picks, checked, start, end);
}
