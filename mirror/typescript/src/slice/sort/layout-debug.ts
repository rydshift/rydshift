// `Debug`, `PartialEq` and `Hash` of `alloc::Layout`, which Rust derives: its size, and its
// alignment, which `Debug` writes as `Alignment` does, the power of two beside its exponent. And
// those of `LayoutError`, which holds nothing.

import { debugStruct, fieldDebugStruct, finishDebugStruct } from "../../fmt/builders.ts";
import { type FmtResult, writeStr, written } from "../../fmt/fmt.ts";
import type { Clone, Debug, Display, Hash, PartialEq } from "../../lang/traits.ts";
import { writeUsize } from "../../hash/hash.ts";
import { Debug as DebugU32 } from "../../num/integer/namespaces/u32.ts";
import { Debug as DebugUsize } from "../../num/integer/namespaces/usize.ts";
import { exactSize, type RustLayout } from "./rust-layout.ts";

/** `Alignment`'s `Debug`: `8 (1 << 3)`, each number written with the formatter's options. */
const DEBUG_ALIGNMENT: Debug<number> = {
	fmt: (align, formatter): FmtResult =>
		written(
			() => DebugUsize.fmt(align, formatter),
			() => writeStr(formatter, " (1 << "),
			() => DebugU32.fmt(31 - Math.clz32(align), formatter),
			() => writeStr(formatter, ")"),
		),
};

/** `Debug` of a `Layout`. */
export const DebugLayout: Debug<RustLayout> = {
	fmt: (layout, formatter) =>
		finishDebugStruct(
			fieldDebugStruct(
				fieldDebugStruct(debugStruct(formatter, "Layout"), "size", layout.size, DebugUsize),
				"align",
				layout.align,
				DEBUG_ALIGNMENT,
			),
		),
};

/** `PartialEq` and `Eq` of a `Layout`, which Rust derives over its size and its alignment. */
export const PartialEqLayout: PartialEq<RustLayout> = {
	isEq: true,
	eq: (left, right) => exactSize(left.size) === exactSize(right.size) && left.align === right.align,
};

/** `Clone` of a `Layout`, a size and an alignment that nothing changes: the layout itself. */
export const CloneLayout: Clone<RustLayout> = { clone: (layout) => layout };

/** `Hash` of a `Layout`: its size, then its alignment, which hashes as the `usize` it is. */
export const HashLayout: Hash<RustLayout> = {
	hash: (value, state) => {
		writeUsize(state, value.size);
		writeUsize(state, value.align);
		return undefined;
	},
};

/** `LayoutError`'s derived `Debug`, which writes its name. */
export const DebugLayoutError: Debug<undefined> = {
	fmt: (_error, formatter) => writeStr(formatter, "LayoutError"),
};

/** `LayoutError`'s `Display`, which writes its message unpadded. */
export const DisplayLayoutError: Display<undefined> = {
	fmt: (_error, formatter) => writeStr(formatter, "invalid parameters to Layout::from_size_align"),
};

/** `LayoutError`'s derived `Clone`, of a value that holds nothing. */
export const CloneLayoutError: Clone<undefined> = { clone: () => undefined };

/** `LayoutError`'s derived `PartialEq` and `Eq`: every one is equal. */
export const PartialEqLayoutError: PartialEq<undefined> = { isEq: true, eq: () => true };
