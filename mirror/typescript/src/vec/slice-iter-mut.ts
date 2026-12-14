import { ArrayIter } from "../iter/iter.ts";
import type { SliceMut } from "./slice-mut.ts";

/** A slice's `IterMut`, which lends each element by `Lent` and knows the slice it walks. */
export class SliceIterMut<T, Lent> extends ArrayIter<Lent> {
  constructor(lent: readonly Lent[], readonly slice: T[] | SliceMut<T>) {
    super(lent, undefined, "coercible");
  }
}
