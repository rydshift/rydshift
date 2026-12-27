import { ArrayIter } from "../iter/iter.ts";
import { SliceMut } from "./slice-mut.ts";

/** A slice's `IterMut`, which lends each element by `Lent` and knows the slice it walks. */
export class SliceIterMut<T, Lent> extends ArrayIter<Lent> {
  constructor(lent: readonly Lent[], readonly slice: T[] | SliceMut<T>) {
    super(lent, undefined, "coercible");
  }
  /** A clone of a shared slice's walks what this one has left of it. */
  override remade(lent: readonly Lent[]): SliceIterMut<T, Lent> {
    const [array, start] = this.slice instanceof SliceMut ? [this.slice.array, this.slice.start] : [this.slice, 0];
    return new SliceIterMut(lent, new SliceMut(array, start + this.front, start + this.back));
  }
}
