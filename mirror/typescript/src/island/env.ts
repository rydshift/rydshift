// The codecs of `std::env`'s errors a worker's message carries: a `VarError` by its variant and
// the value it holds, and a `JoinPathsError`, which holds nothing.

import { JoinPathsError, type VarError } from "../env/env.ts";
import { osBuffer } from "./paths.ts";
import { readVariant, unit, type Wire, writeVariant } from "./wire.ts";

export const varError: Wire<VarError> = {
	encode(writer, error) {
		if (error.tag === "NotPresent") return writeVariant(writer, 0);
		writeVariant(writer, 1);
		return osBuffer.encode(writer, error[0]);
	},
	decode(reader): VarError {
		const variant = readVariant(reader);
		if (variant === 0) return { tag: "NotPresent" };
		if (variant === 1) return { tag: "NotUnicode", 0: osBuffer.decode(reader) };
		throw new Error("rydshift: a message's `VarError` of no variant");
	},
};

const JOIN_PATHS_ERROR = new JoinPathsError();

export const joinPathsError: Wire<JoinPathsError> = {
	encode: (writer) => unit.encode(writer, undefined),
	decode: () => JOIN_PATHS_ERROR,
};
