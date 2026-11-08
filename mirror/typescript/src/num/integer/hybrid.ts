// Fast paths for pointer-sized integers held as numbers while safe and bigints otherwise.
import { add, div, mul, neg, rem, sub } from "./basic.ts";
import type { Location } from "../../lang/location.ts";
import type { Integer } from "./spec.ts";
import type { IntegerState } from "./state.ts";
import {
  overflowingAdd,
  overflowingSub,
  wrappingAdd,
  wrappingMul,
  wrappingSub,
} from "./variants.ts";

export function safeHybrid(
  value: Integer,
  minimum: number,
  maximum: number,
): value is number {
  return typeof value === "number" && Number.isSafeInteger(value) &&
    value >= minimum && value <= maximum;
}

export function addHybrid(
  spec: IntegerState<Integer>,
  safeMinimum: number,
  safeMaximum: number,
  left: Integer,
  right: Integer,
  at?: Location,
): Integer {
  if (typeof left === "number" && typeof right === "number") {
    const result = left + right;
    if (
      safeHybrid(left, safeMinimum, safeMaximum) &&
      safeHybrid(right, safeMinimum, safeMaximum) &&
      safeHybrid(result, safeMinimum, safeMaximum)
    ) return result;
  }
  return add(spec, left, right, at);
}

export function subHybrid(
  spec: IntegerState<Integer>,
  safeMinimum: number,
  safeMaximum: number,
  left: Integer,
  right: Integer,
  at?: Location,
): Integer {
  if (typeof left === "number" && typeof right === "number") {
    const result = left - right;
    if (
      safeHybrid(left, safeMinimum, safeMaximum) &&
      safeHybrid(right, safeMinimum, safeMaximum) &&
      safeHybrid(result, safeMinimum, safeMaximum)
    ) return result;
  }
  return sub(spec, left, right, at);
}

export function mulHybrid(
  spec: IntegerState<Integer>,
  safeMinimum: number,
  safeMaximum: number,
  left: Integer,
  right: Integer,
  at?: Location,
): Integer {
  if (typeof left === "number" && typeof right === "number") {
    const result = left * right;
    if (
      safeHybrid(left, safeMinimum, safeMaximum) &&
      safeHybrid(right, safeMinimum, safeMaximum) &&
      safeHybrid(result, safeMinimum, safeMaximum)
    ) return result;
  }
  return mul(spec, left, right, at);
}

export function divHybrid(
  spec: IntegerState<Integer>,
  safeMinimum: number,
  safeMaximum: number,
  left: Integer,
  right: Integer,
  at?: Location,
): Integer {
  if (typeof left === "number" && typeof right === "number") {
    const result = Math.trunc(left / right);
    if (
      safeHybrid(left, safeMinimum, safeMaximum) &&
      safeHybrid(right, safeMinimum, safeMaximum) && right !== 0 &&
      safeHybrid(result, safeMinimum, safeMaximum)
    ) return result === 0 ? 0 : result;
  }
  return div(spec, left, right, at);
}

export function remHybrid(
  spec: IntegerState<Integer>,
  safeMinimum: number,
  safeMaximum: number,
  left: Integer,
  right: Integer,
  at?: Location,
): Integer {
  if (typeof left === "number" && typeof right === "number") {
    const result = left % right;
    if (
      safeHybrid(left, safeMinimum, safeMaximum) &&
      safeHybrid(right, safeMinimum, safeMaximum) && right !== 0 &&
      safeHybrid(result, safeMinimum, safeMaximum)
    ) return result === 0 ? 0 : result;
  }
  return rem(spec, left, right, at);
}

export function negHybrid(
  spec: IntegerState<Integer>,
  safeMinimum: number,
  safeMaximum: number,
  value: Integer,
  at?: Location,
): Integer {
  if (typeof value === "number") {
    const result = -value;
    if (
      safeHybrid(value, safeMinimum, safeMaximum) &&
      safeHybrid(result, safeMinimum, safeMaximum)
    ) return result;
  }
  return neg(spec, value, at);
}

export function wrappingAddHybrid(
  spec: IntegerState<Integer>,
  safeMinimum: number,
  safeMaximum: number,
  left: Integer,
  right: Integer,
): Integer {
  if (typeof left === "number" && typeof right === "number") {
    const result = left + right;
    if (
      safeHybrid(left, safeMinimum, safeMaximum) &&
      safeHybrid(right, safeMinimum, safeMaximum) &&
      safeHybrid(result, safeMinimum, safeMaximum)
    ) return result === 0 ? 0 : result;
  }
  return wrappingAdd(spec, left, right);
}

export function wrappingSubHybrid(
  spec: IntegerState<Integer>,
  safeMinimum: number,
  safeMaximum: number,
  left: Integer,
  right: Integer,
): Integer {
  if (typeof left === "number" && typeof right === "number") {
    const result = left - right;
    if (
      safeHybrid(left, safeMinimum, safeMaximum) &&
      safeHybrid(right, safeMinimum, safeMaximum) &&
      safeHybrid(result, safeMinimum, safeMaximum)
    ) return result === 0 ? 0 : result;
  }
  return wrappingSub(spec, left, right);
}

export function wrappingMulHybrid(
  spec: IntegerState<Integer>,
  safeMinimum: number,
  safeMaximum: number,
  left: Integer,
  right: Integer,
): Integer {
  if (typeof left === "number" && typeof right === "number") {
    const result = left * right;
    if (
      safeHybrid(left, safeMinimum, safeMaximum) &&
      safeHybrid(right, safeMinimum, safeMaximum) &&
      safeHybrid(result, safeMinimum, safeMaximum)
    ) return result === 0 ? 0 : result;
  }
  return wrappingMul(spec, left, right);
}

export function overflowingAddHybrid(
  spec: IntegerState<Integer>,
  safeMinimum: number,
  safeMaximum: number,
  left: Integer,
  right: Integer,
): [Integer, boolean] {
  if (typeof left === "number" && typeof right === "number") {
    const result = left + right;
    if (
      safeHybrid(left, safeMinimum, safeMaximum) &&
      safeHybrid(right, safeMinimum, safeMaximum) &&
      safeHybrid(result, safeMinimum, safeMaximum)
    ) return [result === 0 ? 0 : result, false];
  }
  return overflowingAdd(spec, left, right);
}

export function overflowingSubHybrid(
  spec: IntegerState<Integer>,
  safeMinimum: number,
  safeMaximum: number,
  left: Integer,
  right: Integer,
): [Integer, boolean] {
  if (typeof left === "number" && typeof right === "number") {
    const result = left - right;
    if (
      safeHybrid(left, safeMinimum, safeMaximum) &&
      safeHybrid(right, safeMinimum, safeMaximum) &&
      safeHybrid(result, safeMinimum, safeMaximum)
    ) return [result === 0 ? 0 : result, false];
  }
  return overflowingSub(spec, left, right);
}
