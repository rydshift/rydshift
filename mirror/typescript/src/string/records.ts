import type { ToOwned } from "../borrow/cow.ts";
import type { Ordering } from "../cmp/cmp.ts";
import type { FmtResult, Formatter } from "../fmt/fmt.ts";
import type { Hasher } from "../hash/hash.ts";
import { compare } from "../str/str.ts";
import { DebugStr, DisplayStr, HashStr } from "../str/records.ts";
import type { Clone, Debug, Default, Display, FromStr, Hash, Ord, PartialEq, PartialOrd } from "../lang/traits.ts";
import type { Result } from "../result/result.ts";
import { ok } from "../result/result.ts";
import { clear, from, newString, pushStr } from "./basics.ts";
import { deref, type Ref } from "../lang/ref.ts";
import { replaceThrough } from "../mem/mem.ts";
import { placed } from "../mem/clone-from.ts";
import { RustString } from "./rust-string.ts";
import type { Location } from "../lang/location.ts";
import type { Integer } from "../num/integer/spec.ts";
import type { RangeBounds } from "../ops/range.ts";
import { sliceRange } from "../str/str.ts";

export const IndexRustString = {
	index: (left: RustString, right: RangeBounds<Integer>, at?: Location): string =>
		sliceRange(left.text, right, at),
};

export const PartialEqRustString = { eq: (left: RustString, right: RustString) => left.text === right.text } satisfies PartialEq<RustString>;
/** `String == str` and `str == String`: by their text. */
export const PartialEqStrRustString = { eq: (left: RustString, right: string) => left.text === right } satisfies PartialEq<RustString, string>;
/** `PartialEqStr` of a crate that keeps where a `&str` lies, which hands its `Ref` or the text. */
export const PartialEqPlacedStr = { eq: (left: RustString, right: string | Ref<string>) => left.text === deref(right) } satisfies PartialEq<RustString, string | Ref<string>>;
/** `StrPartialEq` of one. */
export const PlacedStrPartialEq = { eq: (left: string | Ref<string>, right: RustString) => deref(left) === right.text } satisfies PartialEq<string | Ref<string>, RustString>;
export const StrPartialEqRustString = { eq: (left: string, right: RustString) => left === right.text } satisfies PartialEq<string, RustString>;
export const PartialOrdRustString = { partialCmp: (left: RustString, right: RustString): Ordering => compare(left.text, right.text) } satisfies PartialOrd<RustString>;
export const OrdRustString = { cmp: (left: RustString, right: RustString): Ordering => compare(left.text, right.text) } satisfies Ord<RustString>;
export const HashRustString = { hash: (value: RustString, state: Hasher): undefined => HashStr.hash(value.text, state) } satisfies Hash<RustString>;
/** Its `clone_from` Rust's, its bytes': cleared, then the source's pushed, keeping its room where that is enough. */
export const CloneRustString = {
	clone: (value: RustString): RustString => from(value.text),
	cloneFrom: (target: RustString | Ref<RustString>, source: RustString): undefined => {
		replaceThrough(target, pushStr(clear(placed(target)), source.text));
		return undefined;
	},
} satisfies Clone<RustString>;
export const DefaultRustString = { default: newString } satisfies Default<RustString>;
export const DisplayRustString = {
	fmt: (value: RustString, formatter: Formatter): FmtResult => DisplayStr.fmt(value.text, formatter),
	specToString: (value: RustString): RustString => from(value.text),
} satisfies Display<RustString>;
export const DebugRustString = { fmt: (value: RustString, formatter: Formatter): FmtResult => DebugStr.fmt(value.text, formatter) } satisfies Debug<RustString>;
export function fromStr(value: string): Result<RustString, never> { return ok(from(value)); }
export const FromStrRustString = { fromStr } satisfies FromStr<RustString, never>;
export const ToOwnedStr = {
	toOwned: from,
	owned_0: { borrow: (owned: RustString) => owned.text },
} satisfies ToOwned<string, RustString>;
