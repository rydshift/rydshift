// What the standard library's iterators that hold the elements they give view as a slice: the
// elements they have not given yet, `AsRef<[T]>` of a vector's `IntoIter` and `Drain` and of a
// slice's `Iter` and `IterMut`.
import type { Ref } from "../lang/ref.ts";
import { ArrayIter, type Iter } from "./iter.ts";

/** The elements `iterator`, one of those iterators, has not given yet, from either end. */
export function asSlice<T>(iterator: Iter<T>): T[] {
  if (iterator instanceof ArrayIter) return iterator.asSlice();
  throw new Error("rydshift: an iterator viewed as a slice that holds no elements");
}

/** The elements a slice's `IterMut` has not given places of yet, each the value its place holds. */
export function asPlacesSlice<T>(iterator: Iter<Ref<T>>): T[] {
  return asSlice(iterator).map((place) => place.v);
}
