// The standard library's `TryFrom` impls that make an array, a borrow of one or an `Rc` of one of
// a slice, a vector, a boxed slice or an `Rc` of a slice: each holds exactly as many elements as
// the array's length.
import type { Rc } from "../rc/rc.ts";
import type { Result } from "../result/result.ts";
import { TryFromSliceError } from "../slice/try-from-slice-error.ts";
import { arrayMut } from "./array-chunks.ts";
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
 * `TryFrom<&mut [T]>` of `&mut [T; N]`: the elements the slice lends, as an array that reads and
 * writes them where they are, where there are `length` of them.
 */
export function arrayMutOfSlice<T>(slice: T[] | SliceMut<T>, length: number): Result<T[], TryFromSliceError> {
  if (slice.length !== length) return { ok: false, error: new TryFromSliceError() };
  return { ok: true, value: arrayMut(slice, 0, length) };
}

/**
 * `TryFrom<Rc<[T]>>` of `Rc<[T; N]>`, and of `Arc`: the same allocation, where it holds `length`
 * elements, and the pointer as it was where it does not.
 */
export function rcArrayOfSlice<T>(rc: Rc<T[]>, length: number): Result<Rc<T[]>, Rc<T[]>> {
  return rc.value.length === length ? { ok: true, value: rc } : { ok: false, error: rc };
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
