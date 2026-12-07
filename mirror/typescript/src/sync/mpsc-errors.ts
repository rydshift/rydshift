// Formatting and `Error` records for channel error values.

import { debugStruct, debugTuple, finishNonExhaustiveDebugStruct, finishNonExhaustiveDebugTuple } from "../fmt/builders.ts";
import { pad, writeStrFormatter } from "../fmt/fmt.ts";
import type { Debug, Display } from "../lang/traits.ts";
import { errorRecord } from "../lang/dyn.ts";

function variant(value: unknown): string | undefined {
	if (typeof value === "string") return value;
	if (typeof value !== "object" || value === null || !("tag" in value)) return undefined;
	return typeof value.tag === "string" ? value.tag : undefined;
}

export const Error = errorRecord((_value: unknown): null => null);

export const SendErrorDebug: Debug<unknown> = {
	fmt: (_value, formatter) => finishNonExhaustiveDebugStruct(debugStruct(formatter, "SendError")),
};
export const SendErrorDisplay: Display<unknown> = {
	fmt: (_value, formatter) => pad(formatter, "sending on a closed channel"),
};

export const TrySendErrorDebug: Debug<unknown> = {
	fmt: (value, formatter) => finishNonExhaustiveDebugTuple(
		debugTuple(formatter, `TrySendError::${variant(value) ?? "Disconnected"}`),
	),
};
export const TrySendErrorDisplay: Display<unknown> = {
	fmt: (value, formatter) => pad(
		formatter,
		variant(value) === "Full" ? "sending on a full channel" : "sending on a closed channel",
	),
};

export const RecvErrorDebug: Debug<unknown> = {
	fmt: (_value, formatter) => writeStrFormatter(formatter, "RecvError"),
};
export const RecvErrorDisplay: Display<unknown> = {
	fmt: (_value, formatter) => pad(formatter, "receiving on a closed channel"),
};

export const TryRecvErrorDebug: Debug<unknown> = {
	fmt: (value, formatter) => writeStrFormatter(formatter, variant(value) ?? "Disconnected"),
};
export const TryRecvErrorDisplay: Display<unknown> = {
	fmt: (value, formatter) => pad(
		formatter,
		variant(value) === "Empty" ? "receiving on an empty channel" : "receiving on a closed channel",
	),
};

export const RecvTimeoutErrorDebug: Debug<unknown> = {
	fmt: (value, formatter) => writeStrFormatter(formatter, variant(value) ?? "Disconnected"),
};
export const RecvTimeoutErrorDisplay: Display<unknown> = {
	fmt: (value, formatter) => pad(
		formatter,
		variant(value) === "Timeout"
			? "timed out waiting on channel"
			: "channel is empty and sending half is closed",
	),
};
