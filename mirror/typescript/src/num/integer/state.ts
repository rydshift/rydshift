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
    hybrid: false,
    minimum,
    maximum,
    exposedMinimum: Number(minimum),
    exposedMaximum: Number(maximum),
    convert: Number,
    convertNumber: Number,
  });
}

/**
 * A type of 64 bits or more kept as a JavaScript number because every integer is a number. Its
 * maximum, and a signed type's minimum, is the power of two the number nearest it is.
 */
export function pointerState(kind: IntKindName, bits: number, signed: boolean): IntegerState<number> {
  const { minimum, maximum } = bounds(bits, signed);
  return integerState({
    kind,
    bits,
    signed,
    useBigInt: false,
    hybrid: false,
    minimum,
    maximum,
    exposedMinimum: signed ? -(2 ** (bits - 1)) : 0,
    exposedMaximum: signed ? 2 ** (bits - 1) : 2 ** bits,
    convert: Number,
    convertNumber: Number,
  });
}

/** A pointer-sized integer: a number while safe, and otherwise its exact bigint. */
export function hybridState(kind: IntKindName, bits: number, signed: boolean): IntegerState<Integer> {
  const { minimum, maximum } = bounds(bits, signed);
  return integerState({
    kind,
    bits,
    signed,
    useBigInt: false,
    hybrid: true,
    minimum,
    maximum,
    exposedMinimum: signed ? minimum : 0,
    exposedMaximum: maximum,
    convert: (value) => {
      const numeric = Number(value);
      return Number.isSafeInteger(numeric) ? numeric : value;
    },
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
    hybrid: false,
    minimum,
    maximum,
    exposedMinimum: minimum,
    exposedMaximum: maximum,
    convert: BigInt,
    convertNumber: BigInt,
  });
}
