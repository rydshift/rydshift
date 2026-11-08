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
