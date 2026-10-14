import { panic } from "../../lang/panic.ts";
import type { Integer } from "./spec.ts";
import { bigintValue, bounded, checked, divGuard, exactNumberProduct, expect, fail, numberChecked, numberPanicking, numberShl, numberShr, numberWrapped, overflowed, panicking, remGuard, represented, shiftAmount, truncDiv, validShift, wrapped } from "./representation.ts";
import type { IntegerState } from "./state.ts";

export function add<T extends Integer>(spec: IntegerState<T>, left: T, right: T): T {
  return spec.useBigInt
    ? panicking(spec, bigintValue(spec, left) + bigintValue(spec, right), "add")
    : numberChecked(spec, Number(left) + Number(right), () => bigintValue(spec, left) + bigintValue(spec, right)) ??
      fail(spec, "add", left, right);
}

export function sub<T extends Integer>(spec: IntegerState<T>, left: T, right: T): T {
  return spec.useBigInt
    ? panicking(spec, bigintValue(spec, left) - bigintValue(spec, right), "subtract")
    : numberChecked(spec, Number(left) - Number(right), () => bigintValue(spec, left) - bigintValue(spec, right)) ??
      fail(spec, "subtract", left, right);
}

export function mul<T extends Integer>(spec: IntegerState<T>, left: T, right: T): T {
  if (spec.useBigInt) {
    return panicking(spec, bigintValue(spec, left) * bigintValue(spec, right), "multiply");
  }
  const product = exactNumberProduct(spec, left, right);
  if (product !== null) return numberPanicking(spec, product, "multiply", () => BigInt(product));
  // No exact product: the operands are too large for one, or are not integers at all.
  expect(spec, left);
  expect(spec, right);
  return panicking(spec, bigintValue(spec, left) * bigintValue(spec, right), "multiply");
}

export function div<T extends Integer>(spec: IntegerState<T>, left: T, right: T): T {
  if (!spec.useBigInt && spec.bits <= 32) {
    const divisor = Number(right);
    if (divisor === 0) panic("attempt to divide by zero");
    if (
      spec.signed && Number(left) === spec.minimumNumber && divisor === -1
    ) panic("attempt to divide with overflow");
    return spec.convertNumber(Math.trunc(Number(left) / divisor));
  }
  const first = bigintValue(spec, left);
  const second = bigintValue(spec, right);
  divGuard(spec, first, second);
  return represented(spec, truncDiv(first, second));
}

export function rem<T extends Integer>(spec: IntegerState<T>, left: T, right: T): T {
  if (!spec.useBigInt && spec.bits <= 32) {
    const divisor = Number(right);
    if (divisor === 0) {
      panic("attempt to calculate the remainder with a divisor of zero");
    }
    if (
      spec.signed && Number(left) === spec.minimumNumber && divisor === -1
    ) panic("attempt to calculate the remainder with overflow");
    return spec.convertNumber(Number(left) % divisor);
  }
  const first = bigintValue(spec, left);
  const second = bigintValue(spec, right);
  remGuard(spec, first, second);
  return represented(spec, first % second);
}

export function neg<T extends Integer>(spec: IntegerState<T>, value: T): T {
  return spec.useBigInt
    ? panicking(spec, -bigintValue(spec, value), "negate")
    : numberPanicking(spec, -Number(value), "negate", () => -bigintValue(spec, value));
}

export function not<T extends Integer>(spec: IntegerState<T>, value: T): T {
  return spec.bits <= 32 && !spec.useBigInt
    ? numberWrapped(spec, spec.signed ? ~Number(value) : (~Number(value)) >>> 0)
    : wrapped(spec, ~bigintValue(spec, value));
}

export function bitAnd<T extends Integer>(spec: IntegerState<T>, left: T, right: T): T {
  return spec.bits <= 32 && !spec.useBigInt
    ? numberWrapped(spec,
      spec.signed
        ? Number(left) & Number(right)
        : (Number(left) & Number(right)) >>> 0,
    )
    : wrapped(spec, bigintValue(spec, left) & bigintValue(spec, right));
}

export function bitOr<T extends Integer>(spec: IntegerState<T>, left: T, right: T): T {
  return spec.bits <= 32 && !spec.useBigInt
    ? numberWrapped(spec,
      spec.signed
        ? Number(left) | Number(right)
        : (Number(left) | Number(right)) >>> 0,
    )
    : wrapped(spec, bigintValue(spec, left) | bigintValue(spec, right));
}

export function bitXor<T extends Integer>(spec: IntegerState<T>, left: T, right: T): T {
  return spec.bits <= 32 && !spec.useBigInt
    ? numberWrapped(spec,
      spec.signed
        ? Number(left) ^ Number(right)
        : (Number(left) ^ Number(right)) >>> 0,
    )
    : wrapped(spec, bigintValue(spec, left) ^ bigintValue(spec, right));
}

export function shl<T extends Integer>(spec: IntegerState<T>, value: T, amount: number | bigint): T {
  return validShift(spec, amount)
    ? !spec.useBigInt && spec.bits <= 32
      ? numberShl(spec, value, Number(amount))
      : wrapped(spec, bigintValue(spec, value) << shiftAmount(amount))
    : panic("attempt to shift left with overflow");
}

export function shr<T extends Integer>(spec: IntegerState<T>, value: T, amount: number | bigint): T {
  return validShift(spec, amount)
    ? !spec.useBigInt && spec.bits <= 32
      ? numberShr(spec, value, Number(amount))
      : wrapped(spec,
        (spec.signed ? bigintValue(spec, value) : bigintValue(spec, value) & spec.mask) >>
          shiftAmount(amount),
      )
    : panic("attempt to shift right with overflow");
}

export function pow<T extends Integer>(spec: IntegerState<T>, value: T, exponent: number): T {
  return exponent < 0 || !Number.isInteger(exponent)
    ? panic("attempt to exponentiate with overflow")
    : panicking(spec, bigintValue(spec, value) ** BigInt(exponent), "exponentiate");
}

export function abs<T extends Integer>(spec: IntegerState<T>, value: T): T {
  return bigintValue(spec, value) < 0n
    ? panicking(spec, -bigintValue(spec, value), "negate")
    : value;
}

export function checkedAbs<T extends Integer>(spec: IntegerState<T>, value: T): T | null {
  const raw = bigintValue(spec, value);
  return checked(spec, raw < 0n ? -raw : raw);
}

export function wrappingAbs<T extends Integer>(spec: IntegerState<T>, value: T): T {
  const raw = bigintValue(spec, value);
  return wrapped(spec, raw < 0n ? -raw : raw);
}

export function saturatingAbs<T extends Integer>(spec: IntegerState<T>, value: T): T {
  const raw = bigintValue(spec, value);
  return bounded(spec, raw < 0n ? -raw : raw);
}

export function overflowingAbs<T extends Integer>(spec: IntegerState<T>, value: T): [T, boolean] {
  const raw = bigintValue(spec, value);
  return overflowed(spec, raw < 0n ? -raw : raw);
}
