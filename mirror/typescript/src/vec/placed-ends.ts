import type { Option } from "../option/option.ts";
import { some } from "../option/option.ts";
import { checked, length, type Slice, sliceMut } from "./indexing.ts";
import type { SliceMut } from "./slice-mut.ts";

/** `split_first` of a slice whose elements' addresses the program reads: the rest is a view of the slice. */
export function splitFirstPlaced<T>(values: Slice<T>): Option<[T, SliceMut<T>]> {
	const count = length(values);
	if (count === 0) return null;
	return some([checked(values, 0), sliceMut(values, 1, count)]);
}

/** `split_last` of a slice whose elements' addresses the program reads: the rest is a view of the slice. */
export function splitLastPlaced<T>(values: Slice<T>): Option<[T, SliceMut<T>]> {
	const count = length(values);
	if (count === 0) return null;
	const lastIndex = count - 1;
	return some([checked(values, lastIndex), sliceMut(values, 0, lastIndex)]);
}
