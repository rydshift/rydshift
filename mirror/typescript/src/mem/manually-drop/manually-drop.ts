import type { Debug } from "../../lang/traits.ts";
import type { Formatter } from "../../fmt/fmt.ts";
import { debugStruct, fieldDebugStruct, finishDebugStruct } from "../../fmt/builders.ts";

/**
 * `Debug` for `ManuallyDrop<T>`, which is the value it holds: written as the struct that holds
 * it, as its derived impl writes it.
 */
export function DebugManuallyDrop<T>(inner: Debug<T>): Debug<T> {
	return {
		fmt: (value, formatter: Formatter) =>
			finishDebugStruct(fieldDebugStruct(debugStruct(formatter, "ManuallyDrop"), "value", value, inner)),
	};
}
