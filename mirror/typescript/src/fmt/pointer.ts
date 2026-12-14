import type { Debug } from "../lang/traits.ts";
import { Debug as DebugUsize } from "../num/integer/namespaces/usize.ts";
import { debugStruct, debugTuple, fieldDebugStruct, fieldDebugTuple, finishDebugStruct, finishDebugTuple } from "./builders.ts";
import { type FmtResult, Formatter, padIntegral } from "./fmt.ts";

/** The hex digits of a `usize`, which a pointer is as wide as. */
const USIZE_HEX_DIGITS = 16;

/**
 * `fmt::Pointer` of an address: its lowercase hex after `0x`, which `#` zero-pads to the width of
 * a `usize` and its prefix unless a width is given.
 */
export function pointer(self: Formatter, address: bigint): FmtResult {
	const spec = self.spec.alternate
		? { ...self.spec, zeroPad: true, width: self.spec.width ?? USIZE_HEX_DIGITS + 2 }
		: self.spec;
	return padIntegral(new Formatter({ ...spec, alternate: true }, self.sink), true, "0x", address.toString(16));
}

/** `fmt::Pointer` of an address as a record. */
const ADDRESS: Debug<bigint> = { fmt: (address, formatter) => pointer(formatter, address) };

/** `Debug` of `DynMetadata`, the vtable of a pointer to a trait object, at its address. */
const VTABLE: Debug<bigint> = {
	fmt: (vtable, formatter) => finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "DynMetadata"), vtable, ADDRESS)),
};

function wide<T>(self: Formatter, address: bigint, metadata: T, record: Debug<T>): FmtResult {
	const struct = fieldDebugStruct(debugStruct(self, "Pointer"), "addr", address, ADDRESS);
	return finishDebugStruct(fieldDebugStruct(struct, "metadata", metadata, record));
}

/** `fmt::Pointer` of a pointer to a trait object: its address beside its vtable's. */
export function objectPointer(self: Formatter, address: bigint, vtable: bigint): FmtResult {
	return wide(self, address, vtable, VTABLE);
}

/** `fmt::Pointer` of a pointer to `length` elements or bytes: its address beside that. */
export function lengthPointer(self: Formatter, address: bigint, length: bigint): FmtResult {
	return wide(self, address, length, DebugUsize);
}
