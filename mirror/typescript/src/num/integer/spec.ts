import type { IntKindName } from "./types.ts";

export type Integer = number | bigint;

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
