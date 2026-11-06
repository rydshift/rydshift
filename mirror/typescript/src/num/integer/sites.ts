// Where the standard library reports a panic of an integer type's own: each a site of the type's
// width in the program's table (`docs/panic-locations.md`).
import type { Location } from "../../lang/location.ts";
import { stdLocations } from "../../lang/std-locations.ts";
import type { Integer } from "./spec.ts";
import type { IntegerState } from "./state.ts";
import type { IntKindName } from "./types.ts";

type Width = "I8" | "I16" | "I32" | "I64" | "I128" | "Isize" | "U8" | "U16" | "U32" | "U64" | "U128" | "Usize";
type SignedWidth = "I8" | "I16" | "I32" | "I64" | "I128" | "Isize";
type UnsignedWidth = "U8" | "U16" | "U32" | "U64" | "U128" | "Usize";

const WIDTHS: Record<IntKindName, Width> = {
  i8: "I8",
  i16: "I16",
  i32: "I32",
  i64: "I64",
  i128: "I128",
  isize: "Isize",
  u8: "U8",
  u16: "U16",
  u32: "U32",
  u64: "U64",
  u128: "U128",
  usize: "Usize",
};

function isSigned(width: Width): width is SignedWidth {
  return width.startsWith("I");
}

function isUnsigned(width: Width): width is UnsignedWidth {
  return width.startsWith("U");
}

/** Where `Sum` of the type overflows. */
export function sumAt<T extends Integer>(spec: IntegerState<T>): Location {
  return stdLocations().iterators[`integerSum${WIDTHS[spec.kind]}Overflow`];
}

/** Where `Product` of the type overflows. */
export function productAt<T extends Integer>(spec: IntegerState<T>): Location {
  return stdLocations().iterators[`integerProduct${WIDTHS[spec.kind]}Overflow`];
}

/** Where `pow` of the type overflows. */
export function powAt(kind: IntKindName): Location {
  return stdLocations().library[`integerPow${WIDTHS[kind]}Overflow`];
}

/** Where `from_str_radix` of the type refuses its radix. */
export function fromStrRadixAt(kind: IntKindName): Location {
  return stdLocations().library[`integerFromStrRadix${WIDTHS[kind]}`];
}

/** Where `abs` of a signed type overflows; an unsigned type's never panics. */
export function absAt(kind: IntKindName): Location | undefined {
  const width = WIDTHS[kind];
  return isSigned(width) ? stdLocations().library[`integerAbs${width}Overflow`] : undefined;
}

/** Where `next_power_of_two` of an unsigned type overflows; a signed type has none. */
export function nextPowerOfTwoAt(kind: IntKindName): Location | undefined {
  const width = WIDTHS[kind];
  return isUnsigned(width) ? stdLocations().library[`integerNextPowerOfTwo${width}Overflow`] : undefined;
}
