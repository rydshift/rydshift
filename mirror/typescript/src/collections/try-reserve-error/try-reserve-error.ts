// `collections::TryReserveError`: what a `try_reserve` reports where the room asked for cannot be
// laid out. Every request the runtime can lay out is granted, as an allocation that succeeds, so
// the only kind it reports is a capacity overflow.

import { debugStruct, fieldDebugStruct, finishDebugStruct } from "../../fmt/builders.ts";
import { pad, writeStrFormatter } from "../../fmt/fmt.ts";
import type { Clone, Debug, Display, PartialEq } from "../../lang/traits.ts";
import { err, ok } from "../../result/result.ts";
import type { Result } from "../../result/result.ts";
import { errorRecord } from "../../lang/dyn.ts";

export class TryReserveError {
	readonly kind = "CapacityOverflow";
}

/** What a `try_reserve` gives: `Ok`, or the capacity overflow where `fits` is false. */
export function reservation(fits: boolean): Result<undefined, TryReserveError> {
	return fits ? ok(undefined) : err(new TryReserveError());
}

export const DisplayTryReserveError: Display<TryReserveError> = {
	fmt: (_value, formatter) =>
		pad(formatter, "memory allocation failed because the computed capacity exceeded the collection's maximum"),
};

/** The derived `Debug`: `TryReserveError { kind: CapacityOverflow }`. */
export const DebugTryReserveError: Debug<TryReserveError> = {
	fmt: (value, formatter) =>
		finishDebugStruct(fieldDebugStruct(debugStruct(formatter, "TryReserveError"), "kind", value.kind, {
			fmt: (kind: string, inner) => writeStrFormatter(inner, kind),
		})),
};

export const CloneTryReserveError: Clone<TryReserveError> = { clone: (value) => value };
export const EqTryReserveError: PartialEq<TryReserveError> = { isEq: true, eq: () => true };
export const ErrorTryReserveError = errorRecord((_value: TryReserveError): null => null);
