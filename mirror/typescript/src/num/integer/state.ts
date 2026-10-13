import type { IntKindName } from "./types.ts";
import type { Integer, IntegerSpec } from "./spec.ts";

/** What every function of one integer type reads: its description and the bounds derived from it. */
export interface IntegerState<T extends Integer> extends IntegerSpec<T> {
  readonly modulus: bigint;
  readonly mask: bigint;
  readonly bitsWide: bigint;
  readonly half: bigint;
  readonly minimumNumber: number;
  readonly maximumNumber: number;
  readonly maskNumber: number;
}

export function integerState<T extends Integer>(spec: IntegerSpec<T>): IntegerState<T> {
  const modulus = 1n << BigInt(spec.bits);
  return {
    ...spec,
    modulus,
    mask: modulus - 1n,
    bitsWide: BigInt(spec.bits),
    half: 1n << BigInt(spec.bits - 1),
    minimumNumber: Number(spec.minimum),
    maximumNumber: Number(spec.maximum),
    maskNumber: 2 ** spec.bits - 1,
  };
}

function bounds(bits: number, signed: boolean): { minimum: bigint; maximum: bigint } {
  const width = BigInt(bits);
  return signed
    ? { minimum: -(1n << (width - 1n)), maximum: (1n << (width - 1n)) - 1n }
    : { minimum: 0n, maximum: (1n << width) - 1n };
}

/** A type of 32 bits or fewer, whose values are JavaScript numbers. */
export function numberState(kind: IntKindName, bits: number, signed: boolean): IntegerState<number> {
  const { minimum, maximum } = bounds(bits, signed);
  return integerState({
    kind,
    bits,
    signed,
    useBigInt: false,
    minimum,
    maximum,
    exposedMinimum: Number(minimum),
    exposedMaximum: Number(maximum),
    convert: Number,
    convertNumber: Number,
  });
}

/** `isize` or `usize`: 64 bits kept as a JavaScript number, exact up to 2^53. */
export function pointerState(kind: IntKindName, signed: boolean): IntegerState<number> {
  const { minimum, maximum } = bounds(64, signed);
  return integerState({
    kind,
    bits: 64,
    signed,
    useBigInt: false,
    minimum,
    maximum,
    exposedMinimum: signed ? -(2 ** 63) : 0,
    exposedMaximum: signed ? 2 ** 63 : 2 ** 64,
    convert: Number,
    convertNumber: Number,
  });
}

/** A type of 64 or 128 bits, whose values are bigints. */
export function bigintState(kind: IntKindName, bits: number, signed: boolean): IntegerState<bigint> {
  const { minimum, maximum } = bounds(bits, signed);
  return integerState({
    kind,
    bits,
    signed,
    useBigInt: true,
    minimum,
    maximum,
    exposedMinimum: minimum,
    exposedMaximum: maximum,
    convert: BigInt,
    convertNumber: BigInt,
  });
}
