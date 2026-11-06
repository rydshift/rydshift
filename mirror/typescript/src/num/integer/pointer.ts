// The fast paths of `isize` and `usize`, written once over the constants of the type. Nothing calls these:
// `tooling/generate-numeric-modules.ts` copies each into the module of every type it is for, with
// that type's constants written in.
import { add, div, mul, neg, rem, sub } from "./basic.ts";
import { overflowingAdd, overflowingSub, wrappingAdd, wrappingMul, wrappingSub } from "./variants.ts";
import type { IntegerState } from "./state.ts";
import type { Location } from "../../lang/location.ts";

export function addPointer(spec: IntegerState<number>, signed: boolean, safeMinimum: number, safeMaximum: number, left: number, right: number, at?: Location): number {
  const result = left + right;
  if (
    signed
      ? (left | 0) === left && (right | 0) === right
      : (left >>> 0) === left && (right >>> 0) === right
  ) return result;
  return Number.isSafeInteger(left) && left >= safeMinimum &&
      left <= safeMaximum && Number.isSafeInteger(right) &&
      right >= safeMinimum && right <= safeMaximum &&
      Number.isSafeInteger(result) && result >= safeMinimum &&
      result <= safeMaximum
    ? result
    : add(spec, left, right, at);
}

export function subPointer(spec: IntegerState<number>, signed: boolean, safeMinimum: number, safeMaximum: number, left: number, right: number, at?: Location): number {
  const result = left - right;
  if (
    signed
      ? (left | 0) === left && (right | 0) === right
      : (left >>> 0) === left && (right >>> 0) === right && result >= 0
  ) return result;
  return Number.isSafeInteger(left) && left >= safeMinimum &&
      left <= safeMaximum && Number.isSafeInteger(right) &&
      right >= safeMinimum && right <= safeMaximum &&
      Number.isSafeInteger(result) && result >= safeMinimum &&
      result <= safeMaximum
    ? result
    : sub(spec, left, right, at);
}

export function mulPointer(spec: IntegerState<number>, safeMinimum: number, safeMaximum: number, left: number, right: number, at?: Location): number {
  const result = left * right;
  return Number.isSafeInteger(left) && left >= safeMinimum &&
      left <= safeMaximum && Number.isSafeInteger(right) &&
      right >= safeMinimum && right <= safeMaximum &&
      Number.isSafeInteger(result) && result >= safeMinimum &&
      result <= safeMaximum
    ? result
    : mul(spec, left, right, at);
}

export function divPointer(spec: IntegerState<number>, safeMinimum: number, safeMaximum: number, left: number, right: number, at?: Location): number {
  const result = Math.trunc(left / right);
  if (
    Number.isSafeInteger(left) && left >= safeMinimum &&
    left <= safeMaximum && Number.isSafeInteger(right) &&
    right >= safeMinimum && right <= safeMaximum && right !== 0 &&
    Number.isSafeInteger(result) && result >= safeMinimum &&
    result <= safeMaximum
  ) return result === 0 ? 0 : result;
  return div(spec, left, right, at);
}

export function remPointer(spec: IntegerState<number>, safeMinimum: number, safeMaximum: number, left: number, right: number, at?: Location): number {
  const result = left % right;
  if (
    Number.isSafeInteger(left) && left >= safeMinimum &&
    left <= safeMaximum && Number.isSafeInteger(right) &&
    right >= safeMinimum && right <= safeMaximum && right !== 0 &&
    Number.isSafeInteger(result) && result >= safeMinimum &&
    result <= safeMaximum
  ) return result === 0 ? 0 : result;
  return rem(spec, left, right, at);
}

export function negPointer(spec: IntegerState<number>, safeMinimum: number, safeMaximum: number, value: number, at?: Location): number {
  const result = -value;
  return Number.isSafeInteger(value) && value >= safeMinimum &&
      value <= safeMaximum && Number.isSafeInteger(result) &&
      result >= safeMinimum && result <= safeMaximum
    ? result
    : neg(spec, value, at);
}

export function wrappingAddPointer(spec: IntegerState<number>, safeMinimum: number, safeMaximum: number, left: number, right: number): number {
  const result = left + right;
  if (
    Number.isSafeInteger(left) && left >= safeMinimum &&
    left <= safeMaximum && Number.isSafeInteger(right) &&
    right >= safeMinimum && right <= safeMaximum &&
    Number.isSafeInteger(result) && result >= safeMinimum &&
    result <= safeMaximum
  ) return result === 0 ? 0 : result;
  return wrappingAdd(spec, left, right);
}

export function wrappingSubPointer(spec: IntegerState<number>, safeMinimum: number, safeMaximum: number, left: number, right: number): number {
  const result = left - right;
  if (
    Number.isSafeInteger(left) && left >= safeMinimum &&
    left <= safeMaximum && Number.isSafeInteger(right) &&
    right >= safeMinimum && right <= safeMaximum &&
    Number.isSafeInteger(result) && result >= safeMinimum &&
    result <= safeMaximum
  ) return result === 0 ? 0 : result;
  return wrappingSub(spec, left, right);
}

export function wrappingMulPointer(spec: IntegerState<number>, safeMinimum: number, safeMaximum: number, left: number, right: number): number {
  const result = left * right;
  if (
    Number.isSafeInteger(left) && left >= safeMinimum &&
    left <= safeMaximum && Number.isSafeInteger(right) &&
    right >= safeMinimum && right <= safeMaximum &&
    Number.isSafeInteger(result) && result >= safeMinimum &&
    result <= safeMaximum
  ) return result === 0 ? 0 : result;
  return wrappingMul(spec, left, right);
}

export function overflowingAddPointer(spec: IntegerState<number>, safeMinimum: number, safeMaximum: number, left: number, right: number): [number, boolean] {
  const result = left + right;
  if (
    Number.isSafeInteger(left) && left >= safeMinimum &&
    left <= safeMaximum && Number.isSafeInteger(right) &&
    right >= safeMinimum && right <= safeMaximum &&
    Number.isSafeInteger(result) && result >= safeMinimum &&
    result <= safeMaximum
  ) return [result === 0 ? 0 : result, false];
  return overflowingAdd(spec, left, right);
}

export function overflowingSubPointer(spec: IntegerState<number>, safeMinimum: number, safeMaximum: number, left: number, right: number): [number, boolean] {
  const result = left - right;
  if (
    Number.isSafeInteger(left) && left >= safeMinimum &&
    left <= safeMaximum && Number.isSafeInteger(right) &&
    right >= safeMinimum && right <= safeMaximum &&
    Number.isSafeInteger(result) && result >= safeMinimum &&
    result <= safeMaximum
  ) return [result === 0 ? 0 : result, false];
  return overflowingSub(spec, left, right);
}
