import type { Location } from "../lang/location.ts";
import { PlacedRef, placeOfRef, type Ref, ref } from "../lang/ref.ts";
import type { RangeBounds } from "../ops/range.ts";
import type { Option } from "../option/option.ts";
import { getRange, indexedText } from "./str.ts";
import { textLength, utf16IndexFromByte } from "./utf8.ts";

/** A mutable borrow of the text selected by `range`, written back through the source reference. */
export function sliceRangeMut(value: Ref<string>, range: RangeBounds<number>, at?: Location): Ref<string> {
	const [start, end] = indexedText(value.v, range, at);
	const startIndex = utf16IndexFromByte(value.v, start);
	const endIndex = utf16IndexFromByte(value.v, end);
	if (startIndex === null || endIndex === null) throw new Error("a text range did not end at character boundaries");
	const lent = ref(
		() => value.v.slice(startIndex, endIndex),
		(written: string) => {
			if (textLength(written) !== end - start) throw new Error("a write through &mut str changed its byte length");
			value.v = value.v.slice(0, startIndex) + written + value.v.slice(endIndex);
		},
	);
	// A range of text that lies somewhere lies its start's bytes past it.
	const lying = placeOfRef(value);
	return lying === undefined ? lent : new PlacedRef(lent, lying.at(BigInt(start)));
}

/** `str::get_mut` of a range: the borrow `sliceRangeMut` lends, or `None` where the range names no
 * whole characters of the text. */
export function getRangeMut(value: Ref<string>, range: RangeBounds<number>): Option<Ref<string>> {
	return getRange(value.v, range) === null ? null : sliceRangeMut(value, range);
}
