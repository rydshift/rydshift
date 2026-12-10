import { panic } from "../lang/panic.ts";
import type { Ref } from "../lang/ref.ts";
import { isRef } from "../lang/ref.ts";
import type { Clone, Default, PartialEq } from "../lang/traits.ts";

const functionAddresses = new WeakMap<object, bigint>();
let nextFunctionAddress = 1n;

/** A stable nonzero stand-in for a function's code address, which JavaScript does not expose. */
export function functionAddress(value: object): bigint {
  const existing = functionAddresses.get(value);
  if (existing !== undefined) return existing;
  const address = nextFunctionAddress;
  nextFunctionAddress += 1n;
  functionAddresses.set(value, address);
  return address;
}

/** A function pointer's `PartialEq` and `Eq`, which compare the addresses `fn_addr_eq` reads. */
export const FunctionPartialEq = {
  isEq: true,
  eq: (left: object, right: object): boolean => functionAddress(left) === functionAddress(right),
} satisfies PartialEq<object>;

/** The same address in programs configured to represent pointer-sized integers as numbers. */
export function functionAddressNumber(value: object): number {
  return Number(functionAddress(value));
}

function descriptors(value: object): Map<PropertyKey, PropertyDescriptor> {
  const result = new Map<PropertyKey, PropertyDescriptor>();
  for (const key of Reflect.ownKeys(value)) {
    const descriptor = Object.getOwnPropertyDescriptor(value, key);
    if (descriptor !== undefined && descriptor.configurable) {
      result.set(key, descriptor);
    }
  }
  return result;
}

function replaceDescriptors(
  target: object,
  values: Map<PropertyKey, PropertyDescriptor>,
): undefined {
  const targetRecord = target as Record<PropertyKey, unknown>;
  for (const key of Reflect.ownKeys(target)) {
    if (!values.has(key)) {
      const descriptor = Object.getOwnPropertyDescriptor(target, key);
      if (descriptor?.configurable) Reflect.deleteProperty(target, key);
    }
  }
  for (const [key, descriptor] of values) {
    if (
      "value" in descriptor &&
      descriptor.writable &&
      descriptor.enumerable &&
      descriptor.configurable
    ) {
      const existing = Object.getOwnPropertyDescriptor(target, key);
      if (
        existing === undefined ||
        ("value" in existing && existing.writable && existing.enumerable && existing.configurable)
      ) {
        targetRecord[key] = descriptor.value;
        continue;
      }
    }
    Object.defineProperty(target, key, descriptor);
  }
}

export function cloneSlice<T>(source: readonly T[], cloneRecord: Clone<T>): T[] {
    return source.map((value) => cloneRecord.clone(value));
  }

export function swap<T>(left: Ref<T>, right: Ref<T>): undefined {
    const value = left.v;
    left.v = right.v;
    right.v = value;
  }

/**
 * `mem::swap` through references to a type parameter. Generic code cannot know whether its
 * caller holds such a value behind a `Ref` or as an object in place, so each side is either.
 */
export function swapThrough<T>(left: T | Ref<T>, right: T | Ref<T>): undefined {
    if (isRef(left)) {
      left.v = replaceThrough(right, left.v);
    } else if (isRef(right)) {
      right.v = replaceThrough(left, right.v);
    } else if (typeof left === "object" && left !== null && typeof right === "object" && right !== null) {
      swapObjects(left, right);
    } else {
      panic("rydshift: a swap through references to values that are not objects or a Ref");
    }
  }

export function swapObjects<T extends object>(left: T, right: T): undefined {
    if (left === right) return;
    if (Array.isArray(left) && Array.isArray(right)) {
      const leftValues = left.splice(0, left.length);
      const rightValues = right.splice(0, right.length);
      left.push(...rightValues);
      right.push(...leftValues);
      return;
    }
    const leftDescriptors = descriptors(left);
    const rightDescriptors = descriptors(right);
    replaceDescriptors(left, rightDescriptors);
    replaceDescriptors(right, leftDescriptors);
  }

export function replace<T>(place: Ref<T>, value: T): T {
    const previous = place.v;
    place.v = value;
    return previous;
  }

/**
 * `mem::replace` through a reference to a type parameter: a `Ref`, or an object its holder
 * keeps in place. What the object held is moved out to an object of its own, since the holder
 * goes on naming the same one.
 */
export function replaceThrough<T>(place: T | Ref<T>, value: T): T {
    if (isRef(place)) return replace(place, value);
    if (Array.isArray(place) && Array.isArray(value)) {
      const previous = Object.assign([], place);
      place.length = 0;
      place.push(...value);
      return previous;
    }
    if (typeof place === "object" && place !== null && typeof value === "object" && value !== null) {
      return replaceObject(place, value);
    }
    return panic("rydshift: a replacement through a reference to a value that is not an object or a Ref");
  }

export function replaceObject<T extends object>(place: T, value: T): T {
    const previous: T = Object.create(Object.getPrototypeOf(place));
    replaceDescriptors(previous, descriptors(place));
    replaceDescriptors(place, descriptors(value));
    return previous;
  }

export function replaceArray<T>(place: T[], value: T[]): T[] {
    const previous = place.slice();
    const len = value.length;
    place.length = len;
    for (let i = 0; i < len; i += 1) {
      place[i] = value[i]!;
    }
    return previous;
  }

export function take<T>(place: Ref<T>, defaultRecord: Default<T>): T {
    return replace(place, defaultRecord.default());
  }

export function takeObject<T extends object>(place: T, defaultRecord: Default<T>): T {
    return replaceObject(place, defaultRecord.default());
  }

export function takeArray<T>(place: T[], defaultRecord: Default<T[]>): T[] {
    return replaceArray(place, defaultRecord.default());
  }
