// A slice as arrays of a length the call names, and a slice of arrays as the elements they hold:
// a shared slice's are copies, which nothing can change; a mutable slice's read and write the
// elements where they are.
import type { Location } from "../lang/location.ts";
import { LITERAL, panic } from "../lang/panic.ts";
import type { Option } from "../option/option.ts";
import { some } from "../option/option.ts";
import { arrayProxy, arrayViewMut } from "./array-view.ts";
import { arrayOf, length, type Slice, sliceMut } from "./indexing.ts";
import { SliceMut } from "./slice-mut.ts";

/** The `&mut [T; N]` of the elements `start` to `end` of `values`: the array itself where they
 * are all of one, and a view of them otherwise. */
export function arrayMut<T>(values: T[] | SliceMut<T>, start: number, end: number): T[] {
  if (values instanceof SliceMut) return arrayViewMut(values.array, values.start + start, values.start + end);
  return start === 0 && end === values.length ? values : arrayViewMut(values, start, end);
}

/** The `&mut [[T; N]]` of `count` arrays of `size` elements of `values` from `start`: each
 * array a view of its elements, and an array written into one written into them. */
function arraysMut<T>(values: T[] | SliceMut<T>, start: number, count: number, size: number): T[][] {
  const at = (index: number): T[] => arrayMut(values, start + index * size, start + (index + 1) * size);
  return arrayProxy<T[]>(count, at, (index, written) => {
    const place = at(index);
    written.forEach((element, offset) => {
      place[offset] = element;
    });
  });
}

/** The arrays of `size` elements of `values`, whose length is a multiple of it, as copies. */
function arraysOf<T>(values: T[], size: number): T[][] {
  const arrays: T[][] = [];
  for (let start = 0; start < values.length; start += size) arrays.push(values.slice(start, start + size));
  return arrays;
}

function nonZero(size: number, at: Location | undefined): undefined {
  if (size === 0) panic("chunk size must be non-zero", LITERAL, "report", at);
  return undefined;
}

/** `first_chunk_mut`: the first `size` elements as an array, where there are as many. */
export function firstChunkMut<T>(values: T[] | SliceMut<T>, size: number): Option<T[]> {
  return length(values) < size ? null : some(arrayMut(values, 0, size));
}

/** `last_chunk_mut`: the last `size` elements as an array, where there are as many. */
export function lastChunkMut<T>(values: T[] | SliceMut<T>, size: number): Option<T[]> {
  const total = length(values);
  return total < size ? null : some(arrayMut(values, total - size, total));
}

/** `split_first_chunk_mut`: the first `size` elements as an array, and what follows them. */
export function splitFirstChunkMut<T>(values: T[] | SliceMut<T>, size: number): Option<[T[], SliceMut<T>]> {
  const total = length(values);
  return total < size ? null : some([arrayMut(values, 0, size), sliceMut(values, size, total)]);
}

/** `split_last_chunk_mut`: what comes before the last `size` elements, and them as an array. */
export function splitLastChunkMut<T>(values: T[] | SliceMut<T>, size: number): Option<[SliceMut<T>, T[]]> {
  const total = length(values);
  return total < size ? null : some([sliceMut(values, 0, total - size), arrayMut(values, total - size, total)]);
}

/** `as_mut_array`: the slice as an array of `size` elements, where that is its length. */
export function asMutArray<T>(values: T[] | SliceMut<T>, size: number): Option<T[]> {
  const total = length(values);
  return total === size ? some(arrayMut(values, 0, total)) : null;
}

/** `as_chunks`: the slice as arrays of `size` from its start, and what is left at its end. */
export function asChunks<T>(values: Slice<T>, size: number, at?: Location): [T[][], Slice<T>] {
  nonZero(size, at);
  const total = length(values);
  const split = total - (total % size);
  return [arraysOf(arrayOf(values).slice(0, split), size), sliceMut(values, split, total)];
}

/** `as_rchunks`: what is left at the slice's start, and the rest as arrays of `size`. */
export function asRchunks<T>(values: Slice<T>, size: number, at?: Location): [Slice<T>, T[][]] {
  nonZero(size, at);
  const total = length(values);
  const split = total % size;
  return [sliceMut(values, 0, split), arraysOf(arrayOf(values).slice(split, total), size)];
}

/** `as_chunks_mut`: the same of a mutable slice, each array lent in its place. */
export function asChunksMut<T>(values: T[] | SliceMut<T>, size: number, at?: Location): [T[][], SliceMut<T>] {
  nonZero(size, at);
  const total = length(values);
  const split = total - (total % size);
  return [arraysMut(values, 0, split / size, size), sliceMut(values, split, total)];
}

/** `as_rchunks_mut`: the same of a mutable slice, each array lent in its place. */
export function asRchunksMut<T>(values: T[] | SliceMut<T>, size: number, at?: Location): [SliceMut<T>, T[][]] {
  nonZero(size, at);
  const total = length(values);
  const split = total % size;
  return [sliceMut(values, 0, split), arraysMut(values, split, (total - split) / size, size)];
}

/** `as_flattened`: the elements the arrays hold, in order. */
export function asFlattened<T>(values: Slice<T[]>, _size: number): T[] {
  const flat: T[] = [];
  for (const array of arrayOf(values)) for (const element of array) flat.push(element);
  return flat;
}

/** `as_flattened_mut`: the elements the arrays of `size` hold, in order, each read and written
 * in its array. */
export function asFlattenedMut<T>(values: T[][] | SliceMut<T[]>, size: number): T[] {
  const arrayAt = (index: number): T[] | undefined =>
    values instanceof SliceMut ? values.array[values.start + index] : values[index];
  return arrayProxy<T>(
    length(values) * size,
    (index) => arrayAt(Math.floor(index / size))?.[index % size],
    (index, value) => {
      const array = arrayAt(Math.floor(index / size));
      if (array === undefined) throw new Error("rydshift: a flattened slice written past its arrays");
      array[index % size] = value;
    },
  );
}
