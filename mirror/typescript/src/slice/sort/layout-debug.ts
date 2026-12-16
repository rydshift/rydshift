// `Debug` of `alloc::Layout`, which Rust derives: its size, and its alignment as `Alignment`
// writes one, the power of two beside its exponent.

import { debugStruct, fieldDebugStruct, finishDebugStruct } from "../../fmt/builders.ts";
import { type FmtResult, writeStr } from "../../fmt/fmt.ts";
import type { Debug } from "../../lang/traits.ts";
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
