import { panic } from "../../lang/panic.ts";
import type { Integer } from "./spec.ts";
import { bigintValue, bounded, checked, checkedNumberProduct, exactNumberProduct, numberBounded, numberChecked, numberOverflowed, numberShiftModulo, numberShl, numberShr, numberWrapped, overflowed, represented, shiftAmount, shiftModulo, validShift, wrapped } from "./representation.ts";
import { divEuclid, remEuclid } from "./bits.ts";
import type { IntegerState } from "./state.ts";

export function wrappingAdd<T extends Integer>(spec: IntegerState<T>, left: T, right: T): T {
  return !spec.useBigInt && spec.bits <= 32
    ? numberWrapped(spec, Number(left) + Number(right))
    : wrapped(spec, bigintValue(spec, left) + bigintValue(spec, right));
}

export function wrappingSub<T extends Integer>(spec: IntegerState<T>, left: T, right: T): T {
  return !spec.useBigInt && spec.bits <= 32
    ? numberWrapped(spec, Number(left) - Number(right))
    : wrapped(spec, bigintValue(spec, left) - bigintValue(spec, right));
}

export function wrappingMul<T extends Integer>(spec: IntegerState<T>, left: T, right: T): T {
  return !spec.useBigInt && spec.bits <= 32
    ? numberWrapped(spec,
      spec.signed
        ? Math.imul(Number(left), Number(right))
        : Math.imul(Number(left), Number(right)) >>> 0,
    )
    : wrapped(spec, bigintValue(spec, left) * bigintValue(spec, right));
}

export function wrappingDiv<T extends Integer>(spec: IntegerState<T>, left: T, right: T): T {
  const first = bigintValue(spec, left);
  const second = bigintValue(spec, right);
  if (second === 0n) panic("attempt to divide by zero");
  return first === spec.minimum && second === -1n
    ? represented(spec, spec.minimum)
    : represented(spec, first / second);
}

export function wrappingRem<T extends Integer>(spec: IntegerState<T>, left: T, right: T): T {
  const first = bigintValue(spec, left);
  const second = bigintValue(spec, right);
  if (second === 0n) {
    panic("attempt to calculate the remainder with a divisor of zero");
  }
  return first === spec.minimum && second === -1n
    ? represented(spec, 0n)
    : represented(spec, first % second);
}

export function wrappingNeg<T extends Integer>(spec: IntegerState<T>, value: T): T {
  return wrapped(spec, -bigintValue(spec, value));
}

export function wrappingShl<T extends Integer>(spec: IntegerState<T>, value: T, amount: number | bigint): T {
  return !spec.useBigInt && spec.bits <= 32
    ? numberShl(spec, value, numberShiftModulo(spec, amount))
    : wrapped(spec, bigintValue(spec, value) << shiftModulo(spec, amount));
}

export function wrappingShr<T extends Integer>(spec: IntegerState<T>, value: T, amount: number | bigint): T {
  return !spec.useBigInt && spec.bits <= 32
    ? numberShr(spec, value, numberShiftModulo(spec, amount))
    : wrapped(spec,
      (spec.signed ? bigintValue(spec, value) : bigintValue(spec, value) & spec.mask) >>
        shiftModulo(spec, amount),
    );
}

export function wrappingPow<T extends Integer>(spec: IntegerState<T>, value: T, exponent: number): T {
  return wrapped(spec, bigintValue(spec, value) ** BigInt(exponent));
}

export function checkedAdd<T extends Integer>(spec: IntegerState<T>, left: T, right: T): T | null {
  return spec.useBigInt
    ? checked(spec, bigintValue(spec, left) + bigintValue(spec, right))
    : numberChecked(spec, Number(left) + Number(right), () => bigintValue(spec, left) + bigintValue(spec, right));
}

export function checkedSub<T extends Integer>(spec: IntegerState<T>, left: T, right: T): T | null {
  return spec.useBigInt
    ? checked(spec, bigintValue(spec, left) - bigintValue(spec, right))
    : numberChecked(spec, Number(left) - Number(right), () => bigintValue(spec, left) - bigintValue(spec, right));
}

export function checkedMul<T extends Integer>(spec: IntegerState<T>, left: T, right: T): T | null {
  return spec.useBigInt
    ? checked(spec, bigintValue(spec, left) * bigintValue(spec, right))
    : checkedNumberProduct(spec, left, right);
}

export function checkedDiv<T extends Integer>(spec: IntegerState<T>, left: T, right: T): T | null {
  const first = bigintValue(spec, left);
  const second = bigintValue(spec, right);
  return second === 0n || first === spec.minimum && second === -1n
    ? null
    : represented(spec, first / second);
}

export function checkedRem<T extends Integer>(spec: IntegerState<T>, left: T, right: T): T | null {
  const first = bigintValue(spec, left);
  const second = bigintValue(spec, right);
  return second === 0n || first === spec.minimum && second === -1n
    ? null
    : represented(spec, first % second);
}

/** `divEuclid`, or `None` where it would panic: by zero, or `MIN` by `-1`. */
export function checkedDivEuclid<T extends Integer>(spec: IntegerState<T>, left: T, right: T): T | null {
  const second = bigintValue(spec, right);
  return second === 0n || bigintValue(spec, left) === spec.minimum && second === -1n
    ? null
    : divEuclid(spec, left, right);
}

/** `remEuclid`, or `None` where it would panic: by zero, or `MIN` by `-1`. */
export function checkedRemEuclid<T extends Integer>(spec: IntegerState<T>, left: T, right: T): T | null {
  const second = bigintValue(spec, right);
  return second === 0n || bigintValue(spec, left) === spec.minimum && second === -1n
    ? null
    : remEuclid(spec, left, right);
}

export function checkedNeg<T extends Integer>(spec: IntegerState<T>, value: T): T | null {
  return checked(spec, -bigintValue(spec, value));
}

export function checkedShl<T extends Integer>(spec: IntegerState<T>, value: T, amount: number | bigint): T | null {
  return validShift(spec, amount)
    ? !spec.useBigInt && spec.bits <= 32
      ? numberShl(spec, value, Number(amount))
      : wrapped(spec, bigintValue(spec, value) << shiftAmount(amount))
    : null;
}

export function checkedShr<T extends Integer>(spec: IntegerState<T>, value: T, amount: number | bigint): T | null {
  return validShift(spec, amount)
    ? !spec.useBigInt && spec.bits <= 32
      ? numberShr(spec, value, Number(amount))
      : represented(spec,
        (spec.signed ? bigintValue(spec, value) : bigintValue(spec, value) & spec.mask) >>
          shiftAmount(amount),
      )
    : null;
}

export function checkedPow<T extends Integer>(spec: IntegerState<T>, value: T, exponent: number): T | null {
  return exponent < 0 || !Number.isInteger(exponent)
    ? null
    : checked(spec, bigintValue(spec, value) ** BigInt(exponent));
}

export function saturatingAdd<T extends Integer>(spec: IntegerState<T>, left: T, right: T): T {
  return spec.useBigInt
    ? bounded(spec, bigintValue(spec, left) + bigintValue(spec, right))
    : numberBounded(spec, Number(left) + Number(right));
}

export function saturatingSub<T extends Integer>(spec: IntegerState<T>, left: T, right: T): T {
  return spec.useBigInt
    ? bounded(spec, bigintValue(spec, left) - bigintValue(spec, right))
    : numberBounded(spec, Number(left) - Number(right));
}

export function saturatingMul<T extends Integer>(spec: IntegerState<T>, left: T, right: T): T {
  return spec.useBigInt
    ? bounded(spec, bigintValue(spec, left) * bigintValue(spec, right))
    : numberBounded(spec, Number(left) * Number(right));
}

export function saturatingDiv<T extends Integer>(spec: IntegerState<T>, left: T, right: T): T {
  const first = bigintValue(spec, left);
  const second = bigintValue(spec, right);
  if (second === 0n) panic("attempt to divide by zero");
  return bounded(spec, first / second);
}

export function saturatingRem<T extends Integer>(spec: IntegerState<T>, left: T, right: T): T {
  const first = bigintValue(spec, left);
  const second = bigintValue(spec, right);
  if (second === 0n) {
    panic("attempt to calculate the remainder with a divisor of zero");
  }
  return first === spec.minimum && second === -1n
    ? represented(spec, 0n)
    : represented(spec, first % second);
}

export function saturatingNeg<T extends Integer>(spec: IntegerState<T>, value: T): T {
  return bounded(spec, -bigintValue(spec, value));
}

export function saturatingShl<T extends Integer>(spec: IntegerState<T>, value: T, amount: number | bigint): T {
  return validShift(spec, amount)
    ? bounded(spec, bigintValue(spec, value) << shiftAmount(amount))
    : bounded(spec, bigintValue(spec, value) < 0n ? spec.minimum : spec.maximum);
}

export function saturatingShr<T extends Integer>(spec: IntegerState<T>, value: T, amount: number | bigint): T {
  return validShift(spec, amount)
    ? represented(spec,
      (spec.signed ? bigintValue(spec, value) : bigintValue(spec, value) & spec.mask) >>
        shiftAmount(amount),
    )
    : represented(spec, bigintValue(spec, value) < 0n ? -1n : 0n);
}

export function saturatingPow<T extends Integer>(spec: IntegerState<T>, value: T, exponent: number): T {
  return bounded(spec, bigintValue(spec, value) ** BigInt(exponent));
}

export function overflowingAdd<T extends Integer>(spec: IntegerState<T>, left: T, right: T): [T, boolean] {
  return !spec.useBigInt && spec.bits <= 32
    ? numberOverflowed(spec, Number(left) + Number(right))
    : overflowed(spec, bigintValue(spec, left) + bigintValue(spec, right));
}

export function overflowingSub<T extends Integer>(spec: IntegerState<T>, left: T, right: T): [T, boolean] {
  return !spec.useBigInt && spec.bits <= 32
    ? numberOverflowed(spec, Number(left) - Number(right))
    : overflowed(spec, bigintValue(spec, left) - bigintValue(spec, right));
}

export function overflowingMul<T extends Integer>(spec: IntegerState<T>, left: T, right: T): [T, boolean] {
  return !spec.useBigInt && spec.bits <= 32
    ? [
      numberWrapped(spec,
        spec.signed
          ? Math.imul(Number(left), Number(right))
          : Math.imul(Number(left), Number(right)) >>> 0,
      ),
      exactNumberProduct(spec, left, right) === null,
    ]
    : overflowed(spec, bigintValue(spec, left) * bigintValue(spec, right));
}

export function overflowingDiv<T extends Integer>(spec: IntegerState<T>, left: T, right: T): [T, boolean] {
  const first = bigintValue(spec, left);
  const second = bigintValue(spec, right);
  if (second === 0n) panic("attempt to divide by zero");
  return first === spec.minimum && second === -1n
    ? [represented(spec, spec.minimum), true]
    : [represented(spec, first / second), false];
}

export function overflowingRem<T extends Integer>(spec: IntegerState<T>, left: T, right: T): [T, boolean] {
  const first = bigintValue(spec, left);
  const second = bigintValue(spec, right);
  if (second === 0n) {
    panic("attempt to calculate the remainder with a divisor of zero");
  }
  return first === spec.minimum && second === -1n
    ? [represented(spec, 0n), true]
    : [represented(spec, first % second), false];
}

export function overflowingNeg<T extends Integer>(spec: IntegerState<T>, value: T): [T, boolean] {
  return overflowed(spec, -bigintValue(spec, value));
}

export function overflowingShl<T extends Integer>(spec: IntegerState<T>, value: T, amount: number | bigint): [T, boolean] {
  return [
    wrapped(spec, bigintValue(spec, value) << shiftModulo(spec, amount)),
    !validShift(spec, amount),
  ];
}

export function overflowingShr<T extends Integer>(spec: IntegerState<T>, value: T, amount: number | bigint): [T, boolean] {
  return [
    wrapped(spec,
      (spec.signed ? bigintValue(spec, value) : bigintValue(spec, value) & spec.mask) >>
        shiftModulo(spec, amount),
    ),
    !validShift(spec, amount),
  ];
}

export function overflowingPow<T extends Integer>(spec: IntegerState<T>, value: T, exponent: number): [T, boolean] {
  return overflowed(spec, bigintValue(spec, value) ** BigInt(exponent));
}
