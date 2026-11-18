// Where the standard library reports a panic of an integer type's own: each a site of the type's
// width (`docs/panic-locations.md`).
import type { Location } from "../../lang/location.ts";
import { stdAt, type StdSite } from "../../lang/std-site.ts";
import {
	INTEGER_ABS_I128_OVERFLOW,
	INTEGER_ABS_I16_OVERFLOW,
	INTEGER_ABS_I32_OVERFLOW,
	INTEGER_ABS_I64_OVERFLOW,
	INTEGER_ABS_I8_OVERFLOW,
	INTEGER_ABS_ISIZE_OVERFLOW,
	INTEGER_FROM_STR_RADIX_I128,
	INTEGER_FROM_STR_RADIX_I16,
	INTEGER_FROM_STR_RADIX_I32,
	INTEGER_FROM_STR_RADIX_I64,
	INTEGER_FROM_STR_RADIX_I8,
	INTEGER_FROM_STR_RADIX_ISIZE,
	INTEGER_FROM_STR_RADIX_U128,
	INTEGER_FROM_STR_RADIX_U16,
	INTEGER_FROM_STR_RADIX_U32,
	INTEGER_FROM_STR_RADIX_U64,
	INTEGER_FROM_STR_RADIX_U8,
	INTEGER_FROM_STR_RADIX_USIZE,
	INTEGER_NEXT_POWER_OF_TWO_U128_OVERFLOW,
	INTEGER_NEXT_POWER_OF_TWO_U16_OVERFLOW,
	INTEGER_NEXT_POWER_OF_TWO_U32_OVERFLOW,
	INTEGER_NEXT_POWER_OF_TWO_U64_OVERFLOW,
	INTEGER_NEXT_POWER_OF_TWO_U8_OVERFLOW,
	INTEGER_NEXT_POWER_OF_TWO_USIZE_OVERFLOW,
	INTEGER_POW_I128_OVERFLOW,
	INTEGER_POW_I16_OVERFLOW,
	INTEGER_POW_I32_OVERFLOW,
	INTEGER_POW_I64_OVERFLOW,
	INTEGER_POW_I8_OVERFLOW,
	INTEGER_POW_ISIZE_OVERFLOW,
	INTEGER_POW_U128_OVERFLOW,
	INTEGER_POW_U16_OVERFLOW,
	INTEGER_POW_U32_OVERFLOW,
	INTEGER_POW_U64_OVERFLOW,
	INTEGER_POW_U8_OVERFLOW,
	INTEGER_POW_USIZE_OVERFLOW,
	INTEGER_PRODUCT_I128_OVERFLOW,
	INTEGER_PRODUCT_I16_OVERFLOW,
	INTEGER_PRODUCT_I32_OVERFLOW,
	INTEGER_PRODUCT_I64_OVERFLOW,
	INTEGER_PRODUCT_I8_OVERFLOW,
	INTEGER_PRODUCT_ISIZE_OVERFLOW,
	INTEGER_PRODUCT_U128_OVERFLOW,
	INTEGER_PRODUCT_U16_OVERFLOW,
	INTEGER_PRODUCT_U32_OVERFLOW,
	INTEGER_PRODUCT_U64_OVERFLOW,
	INTEGER_PRODUCT_U8_OVERFLOW,
	INTEGER_PRODUCT_USIZE_OVERFLOW,
	INTEGER_SUM_I128_OVERFLOW,
	INTEGER_SUM_I16_OVERFLOW,
	INTEGER_SUM_I32_OVERFLOW,
	INTEGER_SUM_I64_OVERFLOW,
	INTEGER_SUM_I8_OVERFLOW,
	INTEGER_SUM_ISIZE_OVERFLOW,
	INTEGER_SUM_U128_OVERFLOW,
	INTEGER_SUM_U16_OVERFLOW,
	INTEGER_SUM_U32_OVERFLOW,
	INTEGER_SUM_U64_OVERFLOW,
	INTEGER_SUM_U8_OVERFLOW,
	INTEGER_SUM_USIZE_OVERFLOW,
} from "../../lang/std-locations.ts";
import type { Integer } from "./spec.ts";
import type { IntegerState } from "./state.ts";
import type { IntKindName } from "./types.ts";

/** Where `Sum` of each type overflows. */
const SUMS: Record<IntKindName, StdSite> = {
  i8: INTEGER_SUM_I8_OVERFLOW,
  i16: INTEGER_SUM_I16_OVERFLOW,
  i32: INTEGER_SUM_I32_OVERFLOW,
  i64: INTEGER_SUM_I64_OVERFLOW,
  i128: INTEGER_SUM_I128_OVERFLOW,
  isize: INTEGER_SUM_ISIZE_OVERFLOW,
  u8: INTEGER_SUM_U8_OVERFLOW,
  u16: INTEGER_SUM_U16_OVERFLOW,
  u32: INTEGER_SUM_U32_OVERFLOW,
  u64: INTEGER_SUM_U64_OVERFLOW,
  u128: INTEGER_SUM_U128_OVERFLOW,
  usize: INTEGER_SUM_USIZE_OVERFLOW,
};

/** Where `Product` of each type overflows. */
const PRODUCTS: Record<IntKindName, StdSite> = {
  i8: INTEGER_PRODUCT_I8_OVERFLOW,
  i16: INTEGER_PRODUCT_I16_OVERFLOW,
  i32: INTEGER_PRODUCT_I32_OVERFLOW,
  i64: INTEGER_PRODUCT_I64_OVERFLOW,
  i128: INTEGER_PRODUCT_I128_OVERFLOW,
  isize: INTEGER_PRODUCT_ISIZE_OVERFLOW,
  u8: INTEGER_PRODUCT_U8_OVERFLOW,
  u16: INTEGER_PRODUCT_U16_OVERFLOW,
  u32: INTEGER_PRODUCT_U32_OVERFLOW,
  u64: INTEGER_PRODUCT_U64_OVERFLOW,
  u128: INTEGER_PRODUCT_U128_OVERFLOW,
  usize: INTEGER_PRODUCT_USIZE_OVERFLOW,
};

/** Where `pow` of each type overflows. */
const POWS: Record<IntKindName, StdSite> = {
  i8: INTEGER_POW_I8_OVERFLOW,
  i16: INTEGER_POW_I16_OVERFLOW,
  i32: INTEGER_POW_I32_OVERFLOW,
  i64: INTEGER_POW_I64_OVERFLOW,
  i128: INTEGER_POW_I128_OVERFLOW,
  isize: INTEGER_POW_ISIZE_OVERFLOW,
  u8: INTEGER_POW_U8_OVERFLOW,
  u16: INTEGER_POW_U16_OVERFLOW,
  u32: INTEGER_POW_U32_OVERFLOW,
  u64: INTEGER_POW_U64_OVERFLOW,
  u128: INTEGER_POW_U128_OVERFLOW,
  usize: INTEGER_POW_USIZE_OVERFLOW,
};

/** Where `from_str_radix` of each type refuses its radix. */
const RADIXES: Record<IntKindName, StdSite> = {
  i8: INTEGER_FROM_STR_RADIX_I8,
  i16: INTEGER_FROM_STR_RADIX_I16,
  i32: INTEGER_FROM_STR_RADIX_I32,
  i64: INTEGER_FROM_STR_RADIX_I64,
  i128: INTEGER_FROM_STR_RADIX_I128,
  isize: INTEGER_FROM_STR_RADIX_ISIZE,
  u8: INTEGER_FROM_STR_RADIX_U8,
  u16: INTEGER_FROM_STR_RADIX_U16,
  u32: INTEGER_FROM_STR_RADIX_U32,
  u64: INTEGER_FROM_STR_RADIX_U64,
  u128: INTEGER_FROM_STR_RADIX_U128,
  usize: INTEGER_FROM_STR_RADIX_USIZE,
};

/** Where `abs` of each signed type overflows; an unsigned type's never panics. */
const ABS: Record<IntKindName, StdSite | undefined> = {
  i8: INTEGER_ABS_I8_OVERFLOW,
  i16: INTEGER_ABS_I16_OVERFLOW,
  i32: INTEGER_ABS_I32_OVERFLOW,
  i64: INTEGER_ABS_I64_OVERFLOW,
  i128: INTEGER_ABS_I128_OVERFLOW,
  isize: INTEGER_ABS_ISIZE_OVERFLOW,
  u8: undefined,
  u16: undefined,
  u32: undefined,
  u64: undefined,
  u128: undefined,
  usize: undefined,
};

/** Where `next_power_of_two` of each unsigned type overflows; a signed type has none. */
const NEXT_POWERS: Record<IntKindName, StdSite | undefined> = {
  i8: undefined,
  i16: undefined,
  i32: undefined,
  i64: undefined,
  i128: undefined,
  isize: undefined,
  u8: INTEGER_NEXT_POWER_OF_TWO_U8_OVERFLOW,
  u16: INTEGER_NEXT_POWER_OF_TWO_U16_OVERFLOW,
  u32: INTEGER_NEXT_POWER_OF_TWO_U32_OVERFLOW,
  u64: INTEGER_NEXT_POWER_OF_TWO_U64_OVERFLOW,
  u128: INTEGER_NEXT_POWER_OF_TWO_U128_OVERFLOW,
  usize: INTEGER_NEXT_POWER_OF_TWO_USIZE_OVERFLOW,
};

/** Where `Sum` of the type overflows. */
export function sumAt<T extends Integer>(spec: IntegerState<T>): Location {
  return stdAt(SUMS[spec.kind]);
}

/** Where `Product` of the type overflows. */
export function productAt<T extends Integer>(spec: IntegerState<T>): Location {
  return stdAt(PRODUCTS[spec.kind]);
}

/** Where `pow` of the type overflows. */
export function powAt(kind: IntKindName): Location {
  return stdAt(POWS[kind]);
}

/** Where `from_str_radix` of the type refuses its radix. */
export function fromStrRadixAt(kind: IntKindName): Location {
  return stdAt(RADIXES[kind]);
}

/** Where `abs` of a signed type overflows; an unsigned type's never panics. */
export function absAt(kind: IntKindName): Location | undefined {
  const site = ABS[kind];
  return site === undefined ? undefined : stdAt(site);
}

/** Where `next_power_of_two` of an unsigned type overflows; a signed type has none. */
export function nextPowerOfTwoAt(kind: IntKindName): Location | undefined {
  const site = NEXT_POWERS[kind];
  return site === undefined ? undefined : stdAt(site);
}
