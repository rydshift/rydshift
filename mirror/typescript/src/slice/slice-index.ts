// The record of `SliceIndex`, which generic code bound by it indexes a slice or text through:
// what an index reaches of the slice, if anything, and the same lent mutably, or the panic of an
// index that reaches nothing whole of it.

import type { Location } from "../lang/location.ts";
import type { Option } from "../option/option.ts";

/** `SliceIndex<C>` of `I`, whose `Output` is `O` borrowed and `L` lent; the slice borrowed is
 * `C`, and lent `M`. */
export interface SliceIndexRecord<C, M, I, O, L> {
	get(container: C, index: I, at?: Location): Option<O>;
	getMut(container: M, index: I, at?: Location): Option<L>;
	index(container: C, index: I, at?: Location): O;
	indexMut(container: M, index: I, at?: Location): L;
}
