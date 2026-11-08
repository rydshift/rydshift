import { LITERAL, panic } from "../../lang/panic.ts";
import type { Integer } from "./spec.ts";
import { absAt, powAt } from "./sites.ts";
import { bigintValue, bounded, checked, divGuard, exactNumberProduct, numberPanicking, numberShl, numberShr, numberWrapped, overflowed, panicking, power, remGuard, represented, shiftAmount, truncDiv, validShift, wrapped } from "./representation.ts";
import type { IntegerState } from "./state.ts";
import type { Location } from "../../lang/location.ts";

/**
 * Whether `values` of `spec` are computed as numbers: those of a type held as numbers, and of an
 * `isize` or a `usize`, which holds a value past 2^53 as a bigint, only where none is one.
 */
function heldAsNumbers<T extends Integer>(spec: IntegerState<T>, ...values: T[]): boolean {
  return !spec.useBigInt && values.every((value) => typeof value === "number");
}

export function add<T extends Integer>(spec: IntegerState<T>, left: T, right: T, at?: Location): T {
  return !heldAsNumbers(spec, left, right)
    ? panicking(spec, bigintValue(spec, left) + bigintValue(spec, right), "add", at)
    : numberPanicking(spec, Number(left) + Number(right), "add", () => bigintValue(spec, left) + bigintValue(spec, right), at);
}

export function sub<T extends Integer>(spec: IntegerState<T>, left: T, right: T, at?: Location): T {
  return !heldAsNumbers(spec, left, right)
    ? panicking(spec, bigintValue(spec, left) - bigintValue(spec, right), "subtract", at)
    : numberPanicking(spec, Number(left) - Number(right), "subtract", () => bigintValue(spec, left) - bigintValue(spec, right), at);
}

export function mul<T extends Integer>(spec: IntegerState<T>, left: T, right: T, at?: Location): T {
  if (spec.useBigInt) {
    return panicking(spec, bigintValue(spec, left) * bigintValue(spec, right), "multiply", at);
  }
  const product = exactNumberProduct(spec, left, right);
  if (product !== null) return numberPanicking(spec, product, "multiply", () => BigInt(product), at);
  // No exact product: the operands are too large for one.
  return panicking(spec, bigintValue(spec, left) * bigintValue(spec, right), "multiply", at);
}

export function div<T extends Integer>(spec: IntegerState<T>, left: T, right: T, at?: Location): T {
  if (!spec.useBigInt && spec.bits <= 32) {
    const divisor = Number(right);
    if (divisor === 0) panic("attempt to divide by zero", LITERAL, "report", at);
    if (
      spec.signed && Number(left) === spec.minimumNumber && divisor === -1
    ) panic("attempt to divide with overflow", LITERAL, "report", at);
    return spec.convertNumber(Math.trunc(Number(left) / divisor));
  }
  const first = bigintValue(spec, left);
  const second = bigintValue(spec, right);
  divGuard(spec, first, second, at);
  return represented(spec, truncDiv(first, second));
}

export function rem<T extends Integer>(spec: IntegerState<T>, left: T, right: T, at?: Location): T {
  if (!spec.useBigInt && spec.bits <= 32) {
    const divisor = Number(right);
    if (divisor === 0) {
      panic("attempt to calculate the remainder with a divisor of zero", LITERAL, "report", at);
    }
    if (
      spec.signed && Number(left) === spec.minimumNumber && divisor === -1
    ) panic("attempt to calculate the remainder with overflow", LITERAL, "report", at);
    return spec.convertNumber(Number(left) % divisor);
  }
  const first = bigintValue(spec, left);
  const second = bigintValue(spec, right);
  remGuard(spec, first, second, at);
  return represented(spec, first % second);
}

export function neg<T extends Integer>(spec: IntegerState<T>, value: T, at?: Location): T {
  return !heldAsNumbers(spec, value)
    ? panicking(spec, -bigintValue(spec, value), "negate", at)
    : numberPanicking(spec, -Number(value), "negate", () => -bigintValue(spec, value), at);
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

export function shl<T extends Integer>(spec: IntegerState<T>, value: T, amount: number | bigint, at?: Location): T {
  return validShift(spec, amount)
    ? !spec.useBigInt && spec.bits <= 32
      ? numberShl(spec, value, Number(amount))
      : wrapped(spec, bigintValue(spec, value) << shiftAmount(amount))
    : panic("attempt to shift left with overflow", LITERAL, "report", at);
}

export function shr<T extends Integer>(spec: IntegerState<T>, value: T, amount: number | bigint, at?: Location): T {
  return validShift(spec, amount)
    ? !spec.useBigInt && spec.bits <= 32
      ? numberShr(spec, value, Number(amount))
      : wrapped(spec,
        (spec.signed ? bigintValue(spec, value) : bigintValue(spec, value) & spec.mask) >>
          shiftAmount(amount),
      )
    : panic("attempt to shift right with overflow", LITERAL, "report", at);
}

export function pow<T extends Integer>(spec: IntegerState<T>, value: T, exponent: number): T {
  return exponent < 0 || !Number.isInteger(exponent)
    ? panic("attempt to exponentiate with overflow", LITERAL, "report", powAt(spec.kind))
    : panicking(spec, power(spec, value, exponent), "exponentiate", powAt(spec.kind));
}

export function abs<T extends Integer>(spec: IntegerState<T>, value: T): T {
  return bigintValue(spec, value) < 0n
    ? panicking(spec, -bigintValue(spec, value), "negate", absAt(spec.kind))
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
