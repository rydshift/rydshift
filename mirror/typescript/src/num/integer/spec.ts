import type { IntKindName } from "./types.ts";

export type Integer = number | bigint;

/** A pointer-sized integer, as the program holds one: a number while it is safe, and its bigint otherwise. */
export function hybrid(value: bigint): Integer {
  const numeric = Number(value);
  return Number.isSafeInteger(numeric) ? numeric : value;
}

export interface IntegerSpec<T extends Integer> {
  kind: IntKindName;
  bits: number;
  signed: boolean;
  useBigInt: boolean;
  hybrid: boolean;
  minimum: bigint;
  maximum: bigint;
  exposedMinimum: T;
  exposedMaximum: T;
  convert(value: bigint): T;
  convertNumber(value: number): T;
}
