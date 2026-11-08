import type { Debug } from "../../lang/traits.ts";
import type { Formatter } from "../../fmt/fmt.ts";
import { debugStruct, finishNonExhaustiveDebugStruct } from "../../fmt/builders.ts";

/**
 * `Debug` for `UnsafeCell<T>`, which is the value it holds: the struct's name and that its
 * fields are not shown, as Rust's writes it of any value.
 */
export const DebugUnsafeCell: Debug<unknown> = {
	fmt: (_value, formatter: Formatter) => finishNonExhaustiveDebugStruct(debugStruct(formatter, "UnsafeCell")),
};
