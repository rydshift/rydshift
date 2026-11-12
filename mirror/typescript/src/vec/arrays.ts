// The standard library's `TryFrom` impls that make an array of a slice, a vector or a boxed
// slice: each holds exactly as many elements as the array's length.
import type { Result } from "../result/index.ts";
import { TryFromSliceError } from "../slice/try-from-slice-error.ts";
import { SliceMut } from "./slice-mut.ts";

/** The elements `slice` views, as an array of its own. */
function copied<T>(slice: readonly T[] | SliceMut<T>): T[] {
  return slice instanceof SliceMut ? slice.array.slice(slice.start, slice.end) : slice.slice();
}

/**
 * `TryFrom<&[T]>` and `TryFrom<&mut [T]>` of `[T; N]`, whose elements are `Copy`: a copy of the
 * elements, where there are `length` of them.
 */
export function arrayOfSlice<T>(slice: readonly T[] | SliceMut<T>, length: number): Result<T[], TryFromSliceError> {
  if (slice.length !== length) return { ok: false, error: new TryFromSliceError() };
  return { ok: true, value: copied(slice) };
}

/**
 * `TryFrom<&[T]>` of `&[T; N]`: the array the slice views where it views a whole one, which a
 * shared borrow cannot change, and a copy of what it views otherwise.
 */
export function arrayRefOfSlice<T>(slice: T[] | SliceMut<T>, length: number): Result<T[], TryFromSliceError> {
  if (slice.length !== length) return { ok: false, error: new TryFromSliceError() };
  return { ok: true, value: slice instanceof SliceMut ? copied(slice) : slice };
}

/**
 * `TryFrom<Vec<T>>` of `[T; N]` and `Box<[T; N]>`, and `TryFrom<Box<[T]>>` of `Box<[T; N]>`: the
 * elements in an array of exactly them, where there are `length` of them, and the vector or the
 * box as it was where there are not.
 */
export function arrayOfOwned<T>(owned: T[], length: number): Result<T[], T[]> {
  if (owned.length !== length) return { ok: false, error: owned };
  return { ok: true, value: owned.slice() };
}
