import { panic } from "../../lang/panic.ts";
import type { Location } from "../../lang/location.ts";
import type { Integer } from "./spec.ts";
import { bigintValue, divGuard, numberUnsigned, numberWrapped, remGuard, represented, wrapped } from "./representation.ts";
import { namespaceCountOnes } from "./representation-traits.ts";
import type { IntegerState } from "./state.ts";

export function divEuclid<T extends Integer>(spec: IntegerState<T>, left: T, right: T, at?: Location): T {
  const first = bigintValue(spec, left);
  const second = bigintValue(spec, right);
  divGuard(spec, first, second, at);
  let quotient = first / second;
  if (first % second < 0n) quotient += second > 0n ? -1n : 1n;
  return represented(spec, quotient);
}

export function remEuclid<T extends Integer>(spec: IntegerState<T>, left: T, right: T, at?: Location): T {
  const first = bigintValue(spec, left);
  const second = bigintValue(spec, right);
  remGuard(spec, first, second, at);
  const remainder = first % second;
  return represented(spec,
    remainder < 0n
      ? remainder + (second < 0n ? -second : second)
      : remainder,
  );
}

export function isPositive<T extends Integer>(spec: IntegerState<T>, value: T): boolean {
  return bigintValue(spec, value) > 0n;
}

export function isNegative<T extends Integer>(spec: IntegerState<T>, value: T): boolean {
  return bigintValue(spec, value) < 0n;
}

export function signum<T extends Integer>(spec: IntegerState<T>, value: T): T {
  return represented(spec,
    bigintValue(spec, value) < 0n ? -1n : bigintValue(spec, value) > 0n ? 1n : 0n,
  );
}

export function countOnes<T extends Integer>(spec: IntegerState<T>, value: T): number {
  if (!spec.useBigInt && spec.bits <= 32) {
    let unsigned = numberUnsigned(spec, value);
    let count = 0;
    while (unsigned !== 0) {
      unsigned = (unsigned & (unsigned - 1)) >>> 0;
      count += 1;
    }
    return count;
  }
  let unsigned = bigintValue(spec, value) & spec.mask;
  let count = 0;
  while (unsigned !== 0n) {
    count += Number(unsigned & 1n);
    unsigned >>= 1n;
  }
  return count;
}

export function countZeros<T extends Integer>(spec: IntegerState<T>, value: T): number {
  return spec.bits - namespaceCountOnes(spec, value);
}

export function leadingOnes<T extends Integer>(spec: IntegerState<T>, value: T): number {
  const unsigned = (~bigintValue(spec, value)) & spec.mask;
  return unsigned === 0n
    ? spec.bits
    : spec.bits - unsigned.toString(2).length;
}

export function leadingZeros<T extends Integer>(spec: IntegerState<T>, value: T): number {
  if (!spec.useBigInt && spec.bits <= 32) {
    return Math.clz32(numberUnsigned(spec, value)) - (32 - spec.bits);
  }
  const unsigned = bigintValue(spec, value) & spec.mask;
  return unsigned === 0n
    ? spec.bits
    : spec.bits - unsigned.toString(2).length;
}

export function trailingZeros<T extends Integer>(spec: IntegerState<T>, value: T): number {
  if (!spec.useBigInt && spec.bits <= 32) {
    const unsigned = numberUnsigned(spec, value);
    return unsigned === 0
      ? spec.bits
      : 31 - Math.clz32((unsigned & -unsigned) >>> 0);
  }
  let unsigned = bigintValue(spec, value) & spec.mask;
  if (unsigned === 0n) return spec.bits;
  let count = 0;
  while ((unsigned & 1n) === 0n) {
    count += 1;
    unsigned >>= 1n;
  }
  return count;
}

export function trailingOnes<T extends Integer>(spec: IntegerState<T>, value: T): number {
  let unsigned = (~bigintValue(spec, value)) & spec.mask;
  if (unsigned === 0n) return spec.bits;
  let count = 0;
  while ((unsigned & 1n) === 0n) {
    count += 1;
    unsigned >>= 1n;
  }
  return count;
}

export function rotateLeft<T extends Integer>(spec: IntegerState<T>, value: T, amount: number): T {
  if (!spec.useBigInt && spec.bits <= 32) {
    const shift = ((amount % spec.bits) + spec.bits) % spec.bits;
    const unsigned = numberUnsigned(spec, value);
    const rotated = spec.bits === 32
      ? ((unsigned << shift) | (unsigned >>> (32 - shift))) >>> 0
      : ((unsigned << shift) | (unsigned >>> (spec.bits - shift))) &
        spec.maskNumber;
    return numberWrapped(spec, rotated);
  }
  const shift = BigInt(((amount % spec.bits) + spec.bits) % spec.bits);
  const unsigned = bigintValue(spec, value) & spec.mask;
  return wrapped(spec,
    (unsigned << shift) | (unsigned >> (spec.bitsWide - shift)),
  );
}

export function rotateRight<T extends Integer>(spec: IntegerState<T>, value: T, amount: number): T {
  if (!spec.useBigInt && spec.bits <= 32) {
    const shift = ((amount % spec.bits) + spec.bits) % spec.bits;
    const unsigned = numberUnsigned(spec, value);
    const rotated = spec.bits === 32
      ? ((unsigned >>> shift) | (unsigned << (32 - shift))) >>> 0
      : ((unsigned >>> shift) | (unsigned << (spec.bits - shift))) &
        spec.maskNumber;
    return numberWrapped(spec, rotated);
  }
  const shift = BigInt(((amount % spec.bits) + spec.bits) % spec.bits);
  const unsigned = bigintValue(spec, value) & spec.mask;
  return wrapped(spec,
    (unsigned >> shift) | (unsigned << (spec.bitsWide - shift)),
  );
}

export function swapBytes<T extends Integer>(spec: IntegerState<T>, value: T): T {
  let input = bigintValue(spec, value) & spec.mask;
  let output = 0n;
  for (let index = 0; index < spec.bits / 8; index += 1) {
    output = (output << 8n) | (input & 0xffn);
    input >>= 8n;
  }
  return wrapped(spec, output);
}

/** `to_be`: the integer with its bytes in big-endian order, swapped on the little-endian targets JavaScript runs on. */
export function toBe<T extends Integer>(spec: IntegerState<T>, value: T): T {
  return swapBytes(spec, value);
}

/** `to_le`: the integer as it is, on a little-endian target. */
export function toLe<T extends Integer>(value: T): T {
  return value;
}

/** `from_be`: the integer whose big-endian bytes `value` holds. */
export function fromBe<T extends Integer>(spec: IntegerState<T>, value: T): T {
  return swapBytes(spec, value);
}

/** `from_le`: the integer whose little-endian bytes `value` holds, itself on a little-endian target. */
export function fromLe<T extends Integer>(value: T): T {
  return value;
}

export function reverseBits<T extends Integer>(spec: IntegerState<T>, value: T): T {
  let input = bigintValue(spec, value) & spec.mask;
  let output = 0n;
  for (let index = 0; index < spec.bits; index += 1) {
    output = (output << 1n) | (input & 1n);
    input >>= 1n;
  }
  return wrapped(spec, output);
}
