// `process::Stdio`: what a stream of a child is, by the name the host's `spawnSync` takes it by.

import { debugStruct, finishNonExhaustiveDebugStruct } from "../fmt/builders.ts";
import type { Debug } from "../lang/traits.ts";

/** `Stdio::inherit()`, `Stdio::piped()` and `Stdio::null()`. */
export type Stdio = "inherit" | "pipe" | "ignore";

export function stdioInherit(): Stdio {
	return "inherit";
}

export function stdioPiped(): Stdio {
	return "pipe";
}

export function stdioNull(): Stdio {
	return "ignore";
}

/** `Stdio { .. }`, which says nothing of the stream. */
export const DebugStdio: Debug<Stdio> = {
	fmt: (_stdio, formatter) => finishNonExhaustiveDebugStruct(debugStruct(formatter, "Stdio")),
};
