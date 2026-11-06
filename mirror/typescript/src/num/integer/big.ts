// The fast paths of a type whose values are bigints, written once over the constants of the type. Nothing calls these:
// `tooling/generate-numeric-modules.ts` copies each into the module of every type it is for, with
// that type's constants written in.
import { add, bitAnd, bitOr, bitXor, div, mul, neg, not, rem, shl, shr, sub } from "./basic.ts";
import { checkedAdd, checkedMul, checkedSub, overflowingAdd, overflowingSub, saturatingAdd, saturatingSub, wrappingAdd, wrappingMul, wrappingSub } from "./variants.ts";
import type { IntegerState } from "./state.ts";
import type { Location } from "../../lang/location.ts";

export function addBig(spec: IntegerState<bigint>, minimum: bigint, maximum: bigint, left: bigint, right: bigint, at?: Location): bigint {
  if (
    typeof left === "bigint" && left >= minimum && left <= maximum &&
    typeof right === "bigint" && right >= minimum && right <= maximum
  ) {
    const result = left + right;
    if (result >= minimum && result <= maximum) return result;
  }
  return add(spec, left, right, at);
}

export function subBig(spec: IntegerState<bigint>, minimum: bigint, maximum: bigint, left: bigint, right: bigint, at?: Location): bigint {
  if (
    typeof left === "bigint" && left >= minimum && left <= maximum &&
    typeof right === "bigint" && right >= minimum && right <= maximum
  ) {
    const result = left - right;
    if (result >= minimum && result <= maximum) return result;
  }
  return sub(spec, left, right, at);
}

export function mulBig(spec: IntegerState<bigint>, minimum: bigint, maximum: bigint, left: bigint, right: bigint, at?: Location): bigint {
  if (
    typeof left === "bigint" && left >= minimum && left <= maximum &&
    typeof right === "bigint" && right >= minimum && right <= maximum
  ) {
    const result = left * right;
    if (result >= minimum && result <= maximum) return result;
  }
  return mul(spec, left, right, at);
}

export function divBig(spec: IntegerState<bigint>, signed: boolean, minimum: bigint, maximum: bigint, left: bigint, right: bigint, at?: Location): bigint {
  if (
    typeof left === "bigint" && left >= minimum && left <= maximum &&
    typeof right === "bigint" && right >= minimum && right <= maximum &&
    right !== 0n && !(signed && left === minimum && right === -1n)
  ) return left / right;
  return div(spec, left, right, at);
}

export function remBig(spec: IntegerState<bigint>, signed: boolean, minimum: bigint, maximum: bigint, left: bigint, right: bigint, at?: Location): bigint {
  if (
    typeof left === "bigint" && left >= minimum && left <= maximum &&
    typeof right === "bigint" && right >= minimum && right <= maximum &&
    right !== 0n && !(signed && left === minimum && right === -1n)
  ) return left % right;
  return rem(spec, left, right, at);
}

export function negBig(spec: IntegerState<bigint>, minimum: bigint, maximum: bigint, value: bigint, at?: Location): bigint {
  if (typeof value === "bigint" && value >= minimum && value <= maximum) {
    const result = -value;
    if (result >= minimum && result <= maximum) return result;
  }
  return neg(spec, value, at);
}

export function checkedAddBig(spec: IntegerState<bigint>, minimum: bigint, maximum: bigint, left: bigint, right: bigint): bigint | null {
  if (
    typeof left === "bigint" && left >= minimum && left <= maximum &&
    typeof right === "bigint" && right >= minimum && right <= maximum
  ) {
    const result = left + right;
    if (result >= minimum && result <= maximum) return result;
  }
  return checkedAdd(spec, left, right);
}

export function checkedSubBig(spec: IntegerState<bigint>, minimum: bigint, maximum: bigint, left: bigint, right: bigint): bigint | null {
  if (
    typeof left === "bigint" && left >= minimum && left <= maximum &&
    typeof right === "bigint" && right >= minimum && right <= maximum
  ) {
    const result = left - right;
    if (result >= minimum && result <= maximum) return result;
  }
  return checkedSub(spec, left, right);
}

export function checkedMulBig(spec: IntegerState<bigint>, minimum: bigint, maximum: bigint, left: bigint, right: bigint): bigint | null {
  if (
    typeof left === "bigint" && left >= minimum && left <= maximum &&
    typeof right === "bigint" && right >= minimum && right <= maximum
  ) {
    const result = left * right;
    if (result >= minimum && result <= maximum) return result;
  }
  return checkedMul(spec, left, right);
}

export function wrappingAddBigSigned(spec: IntegerState<bigint>, bits: number, minimum: bigint, maximum: bigint, left: bigint, right: bigint): bigint {
  return typeof left === "bigint" && left >= minimum && left <= maximum &&
    typeof right === "bigint" && right >= minimum && right <= maximum
    ? BigInt.asIntN(bits, left + right)
    : wrappingAdd(spec, left, right);
}

export function wrappingAddBigUnsigned(spec: IntegerState<bigint>, bits: number, minimum: bigint, maximum: bigint, left: bigint, right: bigint): bigint {
  return typeof left === "bigint" && left >= minimum && left <= maximum &&
    typeof right === "bigint" && right >= minimum && right <= maximum
    ? BigInt.asUintN(bits, left + right)
    : wrappingAdd(spec, left, right);
}

export function wrappingSubBigSigned(spec: IntegerState<bigint>, bits: number, minimum: bigint, maximum: bigint, left: bigint, right: bigint): bigint {
  return typeof left === "bigint" && left >= minimum && left <= maximum &&
    typeof right === "bigint" && right >= minimum && right <= maximum
    ? BigInt.asIntN(bits, left - right)
    : wrappingSub(spec, left, right);
}

export function wrappingSubBigUnsigned(spec: IntegerState<bigint>, bits: number, minimum: bigint, maximum: bigint, left: bigint, right: bigint): bigint {
  return typeof left === "bigint" && left >= minimum && left <= maximum &&
    typeof right === "bigint" && right >= minimum && right <= maximum
    ? BigInt.asUintN(bits, left - right)
    : wrappingSub(spec, left, right);
}

export function wrappingMulBigSigned(spec: IntegerState<bigint>, bits: number, minimum: bigint, maximum: bigint, left: bigint, right: bigint): bigint {
  return typeof left === "bigint" && left >= minimum && left <= maximum &&
    typeof right === "bigint" && right >= minimum && right <= maximum
    ? BigInt.asIntN(bits, left * right)
    : wrappingMul(spec, left, right);
}

export function wrappingMulBigUnsigned(spec: IntegerState<bigint>, bits: number, minimum: bigint, maximum: bigint, left: bigint, right: bigint): bigint {
  return typeof left === "bigint" && left >= minimum && left <= maximum &&
    typeof right === "bigint" && right >= minimum && right <= maximum
    ? BigInt.asUintN(bits, left * right)
    : wrappingMul(spec, left, right);
}

export function saturatingAddBig(spec: IntegerState<bigint>, minimum: bigint, maximum: bigint, left: bigint, right: bigint): bigint {
  if (
    typeof left === "bigint" && left >= minimum && left <= maximum &&
    typeof right === "bigint" && right >= minimum && right <= maximum
  ) {
    const result = left + right;
    if (result >= minimum && result <= maximum) return result;
  }
  return saturatingAdd(spec, left, right);
}

export function saturatingSubBig(spec: IntegerState<bigint>, minimum: bigint, maximum: bigint, left: bigint, right: bigint): bigint {
  if (
    typeof left === "bigint" && left >= minimum && left <= maximum &&
    typeof right === "bigint" && right >= minimum && right <= maximum
  ) {
    const result = left - right;
    if (result >= minimum && result <= maximum) return result;
  }
  return saturatingSub(spec, left, right);
}

export function overflowingAddBigSigned(spec: IntegerState<bigint>, bits: number, minimum: bigint, maximum: bigint, left: bigint, right: bigint): [bigint, boolean] {
  if (
    typeof left === "bigint" && left >= minimum && left <= maximum &&
    typeof right === "bigint" && right >= minimum && right <= maximum
  ) {
    const result = left + right;
    return [
      BigInt.asIntN(bits, result),
      result < minimum || result > maximum,
    ];
  }
  return overflowingAdd(spec, left, right);
}

export function overflowingAddBigUnsigned(spec: IntegerState<bigint>, bits: number, minimum: bigint, maximum: bigint, left: bigint, right: bigint): [bigint, boolean] {
  if (
    typeof left === "bigint" && left >= minimum && left <= maximum &&
    typeof right === "bigint" && right >= minimum && right <= maximum
  ) {
    const result = left + right;
    return [
      BigInt.asUintN(bits, result),
      result < minimum || result > maximum,
    ];
  }
  return overflowingAdd(spec, left, right);
}

export function overflowingSubBigSigned(spec: IntegerState<bigint>, bits: number, minimum: bigint, maximum: bigint, left: bigint, right: bigint): [bigint, boolean] {
  if (
    typeof left === "bigint" && left >= minimum && left <= maximum &&
    typeof right === "bigint" && right >= minimum && right <= maximum
  ) {
    const result = left - right;
    return [
      BigInt.asIntN(bits, result),
      result < minimum || result > maximum,
    ];
  }
  return overflowingSub(spec, left, right);
}

export function overflowingSubBigUnsigned(spec: IntegerState<bigint>, bits: number, minimum: bigint, maximum: bigint, left: bigint, right: bigint): [bigint, boolean] {
  if (
    typeof left === "bigint" && left >= minimum && left <= maximum &&
    typeof right === "bigint" && right >= minimum && right <= maximum
  ) {
    const result = left - right;
    return [
      BigInt.asUintN(bits, result),
      result < minimum || result > maximum,
    ];
  }
  return overflowingSub(spec, left, right);
}

export function bitAndBigSigned(spec: IntegerState<bigint>, bits: number, minimum: bigint, maximum: bigint, left: bigint, right: bigint): bigint {
  return typeof left === "bigint" && left >= minimum && left <= maximum &&
    typeof right === "bigint" && right >= minimum && right <= maximum
    ? BigInt.asIntN(bits, left & right)
    : bitAnd(spec, left, right);
}

export function bitAndBigUnsigned(spec: IntegerState<bigint>, bits: number, minimum: bigint, maximum: bigint, left: bigint, right: bigint): bigint {
  return typeof left === "bigint" && left >= minimum && left <= maximum &&
    typeof right === "bigint" && right >= minimum && right <= maximum
    ? BigInt.asUintN(bits, left & right)
    : bitAnd(spec, left, right);
}

export function bitOrBigSigned(spec: IntegerState<bigint>, bits: number, minimum: bigint, maximum: bigint, left: bigint, right: bigint): bigint {
  return typeof left === "bigint" && left >= minimum && left <= maximum &&
    typeof right === "bigint" && right >= minimum && right <= maximum
    ? BigInt.asIntN(bits, left | right)
    : bitOr(spec, left, right);
}

export function bitOrBigUnsigned(spec: IntegerState<bigint>, bits: number, minimum: bigint, maximum: bigint, left: bigint, right: bigint): bigint {
  return typeof left === "bigint" && left >= minimum && left <= maximum &&
    typeof right === "bigint" && right >= minimum && right <= maximum
    ? BigInt.asUintN(bits, left | right)
    : bitOr(spec, left, right);
}

export function bitXorBigSigned(spec: IntegerState<bigint>, bits: number, minimum: bigint, maximum: bigint, left: bigint, right: bigint): bigint {
  return typeof left === "bigint" && left >= minimum && left <= maximum &&
    typeof right === "bigint" && right >= minimum && right <= maximum
    ? BigInt.asIntN(bits, left ^ right)
    : bitXor(spec, left, right);
}

export function bitXorBigUnsigned(spec: IntegerState<bigint>, bits: number, minimum: bigint, maximum: bigint, left: bigint, right: bigint): bigint {
  return typeof left === "bigint" && left >= minimum && left <= maximum &&
    typeof right === "bigint" && right >= minimum && right <= maximum
    ? BigInt.asUintN(bits, left ^ right)
    : bitXor(spec, left, right);
}

export function notBigSigned(spec: IntegerState<bigint>, bits: number, minimum: bigint, maximum: bigint, value: bigint): bigint {
  return typeof value === "bigint" && value >= minimum && value <= maximum
    ? BigInt.asIntN(bits, ~value)
    : not(spec, value);
}

export function notBigUnsigned(spec: IntegerState<bigint>, bits: number, minimum: bigint, maximum: bigint, value: bigint): bigint {
  return typeof value === "bigint" && value >= minimum && value <= maximum
    ? BigInt.asUintN(bits, ~value)
    : not(spec, value);
}

export function shlBigSigned(spec: IntegerState<bigint>, bits: number, bitsWide: bigint, minimum: bigint, maximum: bigint, value: bigint, amount: number | bigint, at?: Location): bigint {
  if (
    typeof value === "bigint" && value >= minimum && value <= maximum &&
    (typeof amount === "bigint" && amount >= 0n && amount < bitsWide ||
      typeof amount === "number" && Number.isInteger(amount) &&
        amount >= 0 && amount < bits)
  ) return BigInt.asIntN(bits, value << BigInt(amount));
  return shl(spec, value, amount, at);
}

export function shlBigUnsigned(spec: IntegerState<bigint>, bits: number, bitsWide: bigint, minimum: bigint, maximum: bigint, value: bigint, amount: number | bigint, at?: Location): bigint {
  if (
    typeof value === "bigint" && value >= minimum && value <= maximum &&
    (typeof amount === "bigint" && amount >= 0n && amount < bitsWide ||
      typeof amount === "number" && Number.isInteger(amount) &&
        amount >= 0 && amount < bits)
  ) return BigInt.asUintN(bits, value << BigInt(amount));
  return shl(spec, value, amount, at);
}

export function shrBigSigned(spec: IntegerState<bigint>, bits: number, bitsWide: bigint, minimum: bigint, maximum: bigint, value: bigint, amount: number | bigint, at?: Location): bigint {
  if (
    typeof value === "bigint" && value >= minimum && value <= maximum &&
    (typeof amount === "bigint" && amount >= 0n && amount < bitsWide ||
      typeof amount === "number" && Number.isInteger(amount) &&
        amount >= 0 && amount < bits)
  ) return value >> BigInt(amount);
  return shr(spec, value, amount, at);
}

export function shrBigUnsigned(spec: IntegerState<bigint>, bits: number, bitsWide: bigint, minimum: bigint, maximum: bigint, value: bigint, amount: number | bigint, at?: Location): bigint {
  if (
    typeof value === "bigint" && value >= minimum && value <= maximum &&
    (typeof amount === "bigint" && amount >= 0n && amount < bitsWide ||
      typeof amount === "number" && Number.isInteger(amount) &&
        amount >= 0 && amount < bits)
  ) return value >> BigInt(amount);
  return shr(spec, value, amount, at);
}
