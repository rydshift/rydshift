// The fast paths of a type of 32 bits or fewer, written once over the constants of the type. Nothing calls these:
// `tooling/generate-numeric-modules.ts` copies each into the module of every type it is for, with
// that type's constants written in.
import { add, bitAnd, bitOr, bitXor, div, mul, neg, not, rem, shl, shr, sub } from "./basic.ts";
import { checkedAdd, checkedMul, checkedSub, overflowingAdd, overflowingSub, saturatingAdd, saturatingSub, wrappingAdd, wrappingMul, wrappingNeg, wrappingSub } from "./variants.ts";
import type { IntegerState } from "./state.ts";
import type { Location } from "../../lang/location.ts";

export function addNarrowI32(spec: IntegerState<number>, left: number, right: number, at?: Location): number {
  const result = left + right;
  return (left | 0) === left && (right | 0) === right &&
      (result | 0) === result
    ? result
    : add(spec, left, right, at);
}

export function subNarrowI32(spec: IntegerState<number>, left: number, right: number, at?: Location): number {
  const result = left - right;
  return (left | 0) === left && (right | 0) === right &&
      (result | 0) === result
    ? result
    : sub(spec, left, right, at);
}

export function mulNarrowI32(spec: IntegerState<number>, left: number, right: number, at?: Location): number {
  const result = left * right;
  return (left | 0) === left && (right | 0) === right &&
      (result | 0) === result
    ? result
    : mul(spec, left, right, at);
}

export function checkedAddNarrowI32(spec: IntegerState<number>, left: number, right: number): number | null {
  const result = left + right;
  return (left | 0) === left && (right | 0) === right &&
      (result | 0) === result
    ? result
    : checkedAdd(spec, left, right);
}

export function checkedSubNarrowI32(spec: IntegerState<number>, left: number, right: number): number | null {
  const result = left - right;
  return (left | 0) === left && (right | 0) === right &&
      (result | 0) === result
    ? result
    : checkedSub(spec, left, right);
}

export function checkedMulNarrowI32(spec: IntegerState<number>, left: number, right: number): number | null {
  const result = left * right;
  return (left | 0) === left && (right | 0) === right &&
      (result | 0) === result
    ? result
    : checkedMul(spec, left, right);
}

export function addNarrowU32(spec: IntegerState<number>, left: number, right: number, at?: Location): number {
  const result = left + right;
  return (left >>> 0) === left && (right >>> 0) === right &&
      (result >>> 0) === result
    ? result
    : add(spec, left, right, at);
}

export function subNarrowU32(spec: IntegerState<number>, left: number, right: number, at?: Location): number {
  const result = left - right;
  return (left >>> 0) === left && (right >>> 0) === right &&
      (result >>> 0) === result
    ? result
    : sub(spec, left, right, at);
}

export function mulNarrowU32(spec: IntegerState<number>, left: number, right: number, at?: Location): number {
  const result = left * right;
  return (left >>> 0) === left && (right >>> 0) === right &&
      (result >>> 0) === result
    ? result
    : mul(spec, left, right, at);
}

export function checkedAddNarrowU32(spec: IntegerState<number>, left: number, right: number): number | null {
  const result = left + right;
  return (left >>> 0) === left && (right >>> 0) === right &&
      (result >>> 0) === result
    ? result
    : checkedAdd(spec, left, right);
}

export function checkedSubNarrowU32(spec: IntegerState<number>, left: number, right: number): number | null {
  const result = left - right;
  return (left >>> 0) === left && (right >>> 0) === right &&
      (result >>> 0) === result
    ? result
    : checkedSub(spec, left, right);
}

export function checkedMulNarrowU32(spec: IntegerState<number>, left: number, right: number): number | null {
  const result = left * right;
  return (left >>> 0) === left && (right >>> 0) === right &&
      (result >>> 0) === result
    ? result
    : checkedMul(spec, left, right);
}

export function addNarrowSmall(spec: IntegerState<number>, minimum: number, maximum: number, left: number, right: number, at?: Location): number {
  const result = left + right;
  return Number.isInteger(left) && left >= minimum && left <= maximum &&
      Number.isInteger(right) && right >= minimum && right <= maximum &&
      Number.isInteger(result) && result >= minimum && result <= maximum
    ? result
    : add(spec, left, right, at);
}

export function subNarrowSmall(spec: IntegerState<number>, minimum: number, maximum: number, left: number, right: number, at?: Location): number {
  const result = left - right;
  return Number.isInteger(left) && left >= minimum && left <= maximum &&
      Number.isInteger(right) && right >= minimum && right <= maximum &&
      Number.isInteger(result) && result >= minimum && result <= maximum
    ? result
    : sub(spec, left, right, at);
}

export function mulNarrowSmall(spec: IntegerState<number>, minimum: number, maximum: number, left: number, right: number, at?: Location): number {
  const result = left * right;
  return Number.isInteger(left) && left >= minimum && left <= maximum &&
      Number.isInteger(right) && right >= minimum && right <= maximum &&
      Number.isInteger(result) && result >= minimum && result <= maximum
    ? result
    : mul(spec, left, right, at);
}

export function checkedAddNarrowSmall(spec: IntegerState<number>, minimum: number, maximum: number, left: number, right: number): number | null {
  const result = left + right;
  return Number.isInteger(left) && left >= minimum && left <= maximum &&
      Number.isInteger(right) && right >= minimum && right <= maximum &&
      Number.isInteger(result) && result >= minimum && result <= maximum
    ? result
    : checkedAdd(spec, left, right);
}

export function checkedSubNarrowSmall(spec: IntegerState<number>, minimum: number, maximum: number, left: number, right: number): number | null {
  const result = left - right;
  return Number.isInteger(left) && left >= minimum && left <= maximum &&
      Number.isInteger(right) && right >= minimum && right <= maximum &&
      Number.isInteger(result) && result >= minimum && result <= maximum
    ? result
    : checkedSub(spec, left, right);
}

export function checkedMulNarrowSmall(spec: IntegerState<number>, minimum: number, maximum: number, left: number, right: number): number | null {
  const result = left * right;
  return Number.isInteger(left) && left >= minimum && left <= maximum &&
      Number.isInteger(right) && right >= minimum && right <= maximum &&
      Number.isInteger(result) && result >= minimum && result <= maximum
    ? result
    : checkedMul(spec, left, right);
}

export function wrappingAddNarrowSigned(spec: IntegerState<number>, shift: number, left: number, right: number): number {
  const result = left + right;
  return ((left << shift) >> shift) === left &&
      ((right << shift) >> shift) === right
    ? (result << shift) >> shift
    : wrappingAdd(spec, left, right);
}

export function wrappingAddNarrowUnsigned(spec: IntegerState<number>, shift: number, left: number, right: number): number {
  const result = left + right;
  return ((left << shift) >>> shift) === left &&
      ((right << shift) >>> shift) === right
    ? (result << shift) >>> shift
    : wrappingAdd(spec, left, right);
}

export function wrappingSubNarrowSigned(spec: IntegerState<number>, shift: number, left: number, right: number): number {
  const result = left - right;
  return ((left << shift) >> shift) === left &&
      ((right << shift) >> shift) === right
    ? (result << shift) >> shift
    : wrappingSub(spec, left, right);
}

export function wrappingSubNarrowUnsigned(spec: IntegerState<number>, shift: number, left: number, right: number): number {
  const result = left - right;
  return ((left << shift) >>> shift) === left &&
      ((right << shift) >>> shift) === right
    ? (result << shift) >>> shift
    : wrappingSub(spec, left, right);
}

export function wrappingMulNarrowSigned(spec: IntegerState<number>, shift: number, left: number, right: number): number {
  const result = Math.imul(left, right);
  return ((left << shift) >> shift) === left &&
      ((right << shift) >> shift) === right
    ? (result << shift) >> shift
    : wrappingMul(spec, left, right);
}

export function wrappingMulNarrowUnsigned(spec: IntegerState<number>, shift: number, left: number, right: number): number {
  const result = Math.imul(left, right);
  return ((left << shift) >>> shift) === left &&
      ((right << shift) >>> shift) === right
    ? (result << shift) >>> shift
    : wrappingMul(spec, left, right);
}

export function wrappingNegNarrowSigned(spec: IntegerState<number>, shift: number, value: number): number {
  return ((value << shift) >> shift) === value
    ? (-value << shift) >> shift
    : wrappingNeg(spec, value);
}

export function wrappingNegNarrowUnsigned(spec: IntegerState<number>, shift: number, value: number): number {
  return ((value << shift) >>> shift) === value
    ? (-value << shift) >>> shift
    : wrappingNeg(spec, value);
}

export function divNarrow(spec: IntegerState<number>, signed: boolean, minimum: number, maximum: number, left: number, right: number, at?: Location): number {
  return Number.isInteger(left) && left >= minimum && left <= maximum &&
    Number.isInteger(right) && right >= minimum && right <= maximum &&
    right !== 0 && !(signed && left === minimum && right === -1)
    ? Math.trunc(left / right)
    : div(spec, left, right, at);
}

export function remNarrow(spec: IntegerState<number>, signed: boolean, minimum: number, maximum: number, left: number, right: number, at?: Location): number {
  return Number.isInteger(left) && left >= minimum && left <= maximum &&
    Number.isInteger(right) && right >= minimum && right <= maximum &&
    right !== 0 && !(signed && left === minimum && right === -1)
    ? left % right
    : rem(spec, left, right, at);
}

export function negNarrow(spec: IntegerState<number>, minimum: number, maximum: number, value: number, at?: Location): number {
  return Number.isInteger(value) && value >= minimum && value <= maximum &&
    -value >= minimum && -value <= maximum
    ? -value
    : neg(spec, value, at);
}

export function saturatingAddNarrow(spec: IntegerState<number>, minimum: number, maximum: number, left: number, right: number): number {
  const result = left + right;
  return Number.isInteger(left) && left >= minimum && left <= maximum &&
      Number.isInteger(right) && right >= minimum && right <= maximum &&
      result >= minimum && result <= maximum
    ? result
    : saturatingAdd(spec, left, right);
}

export function saturatingSubNarrow(spec: IntegerState<number>, minimum: number, maximum: number, left: number, right: number): number {
  const result = left - right;
  return Number.isInteger(left) && left >= minimum && left <= maximum &&
      Number.isInteger(right) && right >= minimum && right <= maximum &&
      result >= minimum && result <= maximum
    ? result
    : saturatingSub(spec, left, right);
}

export function overflowingAddNarrowSigned(spec: IntegerState<number>, shift: number, minimum: number, maximum: number, left: number, right: number): [number, boolean] {
  const result = left + right;
  return ((left << shift) >> shift) === left &&
      ((right << shift) >> shift) === right
    ? [(result << shift) >> shift, result < minimum || result > maximum]
    : overflowingAdd(spec, left, right);
}

export function overflowingAddNarrowUnsigned(spec: IntegerState<number>, shift: number, minimum: number, maximum: number, left: number, right: number): [number, boolean] {
  const result = left + right;
  return ((left << shift) >>> shift) === left &&
      ((right << shift) >>> shift) === right
    ? [(result << shift) >>> shift, result < minimum || result > maximum]
    : overflowingAdd(spec, left, right);
}

export function overflowingSubNarrowSigned(spec: IntegerState<number>, shift: number, minimum: number, maximum: number, left: number, right: number): [number, boolean] {
  const result = left - right;
  return ((left << shift) >> shift) === left &&
      ((right << shift) >> shift) === right
    ? [(result << shift) >> shift, result < minimum || result > maximum]
    : overflowingSub(spec, left, right);
}

export function overflowingSubNarrowUnsigned(spec: IntegerState<number>, shift: number, minimum: number, maximum: number, left: number, right: number): [number, boolean] {
  const result = left - right;
  return ((left << shift) >>> shift) === left &&
      ((right << shift) >>> shift) === right
    ? [(result << shift) >>> shift, result < minimum || result > maximum]
    : overflowingSub(spec, left, right);
}

export function bitAndNarrowSigned(spec: IntegerState<number>, shift: number, left: number, right: number): number {
  return ((left << shift) >> shift) === left &&
    ((right << shift) >> shift) === right
    ? ((left & right) << shift) >> shift
    : bitAnd(spec, left, right);
}

export function bitAndNarrowUnsigned(spec: IntegerState<number>, shift: number, left: number, right: number): number {
  return ((left << shift) >>> shift) === left &&
    ((right << shift) >>> shift) === right
    ? ((left & right) << shift) >>> shift
    : bitAnd(spec, left, right);
}

export function bitOrNarrowSigned(spec: IntegerState<number>, shift: number, left: number, right: number): number {
  return ((left << shift) >> shift) === left &&
    ((right << shift) >> shift) === right
    ? ((left | right) << shift) >> shift
    : bitOr(spec, left, right);
}

export function bitOrNarrowUnsigned(spec: IntegerState<number>, shift: number, left: number, right: number): number {
  return ((left << shift) >>> shift) === left &&
    ((right << shift) >>> shift) === right
    ? ((left | right) << shift) >>> shift
    : bitOr(spec, left, right);
}

export function bitXorNarrowSigned(spec: IntegerState<number>, shift: number, left: number, right: number): number {
  return ((left << shift) >> shift) === left &&
    ((right << shift) >> shift) === right
    ? ((left ^ right) << shift) >> shift
    : bitXor(spec, left, right);
}

export function bitXorNarrowUnsigned(spec: IntegerState<number>, shift: number, left: number, right: number): number {
  return ((left << shift) >>> shift) === left &&
    ((right << shift) >>> shift) === right
    ? ((left ^ right) << shift) >>> shift
    : bitXor(spec, left, right);
}

export function notNarrowSigned(spec: IntegerState<number>, shift: number, value: number): number {
  return ((value << shift) >> shift) === value
    ? (~value << shift) >> shift
    : not(spec, value);
}

export function notNarrowUnsigned(spec: IntegerState<number>, shift: number, value: number): number {
  return ((value << shift) >>> shift) === value
    ? (~value << shift) >>> shift
    : not(spec, value);
}

export function shlNarrowSigned(spec: IntegerState<number>, shift: number, bits: number, value: number, amount: number | bigint, at?: Location): number {
  return ((value << shift) >> shift) === value && typeof amount === "number" &&
    Number.isInteger(amount) && amount >= 0 && amount < bits
    ? ((value << amount) << shift) >> shift
    : shl(spec, value, amount, at);
}

export function shlNarrowUnsigned(spec: IntegerState<number>, shift: number, bits: number, value: number, amount: number | bigint, at?: Location): number {
  return ((value << shift) >>> shift) === value && typeof amount === "number" &&
    Number.isInteger(amount) && amount >= 0 && amount < bits
    ? ((value << amount) << shift) >>> shift
    : shl(spec, value, amount, at);
}

export function shrNarrowSigned(spec: IntegerState<number>, shift: number, bits: number, value: number, amount: number | bigint, at?: Location): number {
  return ((value << shift) >> shift) === value && typeof amount === "number" &&
    Number.isInteger(amount) && amount >= 0 && amount < bits
    ? value >> amount
    : shr(spec, value, amount, at);
}

export function shrNarrowUnsigned(spec: IntegerState<number>, shift: number, bits: number, value: number, amount: number | bigint, at?: Location): number {
  return ((value << shift) >>> shift) === value && typeof amount === "number" &&
    Number.isInteger(amount) && amount >= 0 && amount < bits
    ? value >>> amount
    : shr(spec, value, amount, at);
}
