import { address, moveElements } from "../lang/address.ts";
import { panic } from "../lang/panic.ts";
import type { Ref } from "../lang/ref.ts";
import { isRef } from "../lang/ref.ts";
import type { Clone, Default } from "../lang/traits.ts";
import { adopt, moved } from "../vec/capacity.ts";
import { spareMoved } from "../vec/spare.ts";

/** A stable nonzero stand-in for a function's code address, which JavaScript does not expose. */
export function functionAddress(value: object): bigint {
  return address(value);
}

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
        if (Reflect.set(target, key, descriptor.value)) continue;
      }
    }
    Object.defineProperty(target, key, descriptor);
  }
}

/** Gives `into`, which holds the elements of `values`, the buffer and the room `values` keeps. */
function arrayMoved(values: readonly unknown[], into: unknown[]): undefined {
  moved(values, into);
  moveElements(values, into);
  spareMoved(values, into);
}

/** Makes `place` hold the elements, the buffer and the room of `value`, which nothing else holds. */
function arrayTaken(place: unknown[], value: readonly unknown[]): undefined {
  adopt(place, value);
  moveElements(value, place);
  spareMoved(value, place);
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
      replaceArray(right, replaceArray(left, right));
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
      arrayMoved(place, previous);
      arrayTaken(place, value);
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
    arrayMoved(place, previous);
    arrayTaken(place, value);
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

/**
 * The parts of a place whose objects stay where they are while the place is assigned, each with
 * its key, or `null` for every element of an array, and the parts of it that stay as well.
 */
export type Kept = readonly (readonly [key: string | number | null, parts: Kept])[];

/** Hands `visit` each part of `value` that `kept` names and that holds an object. */
function eachKept(
  value: object,
  kept: Kept,
  visit: (key: PropertyKey, part: object, parts: Kept) => undefined,
): undefined {
  for (const [key, parts] of kept) {
    const keys = key === null ? Object.keys(value) : [key];
    for (const name of keys) {
      const part: unknown = Reflect.get(value, name);
      if (typeof part === "object" && part !== null) visit(name, part, parts);
    }
  }
}

/**
 * An assignment to a place raw pointers are made of: the object `place` there takes what `value`
 * holds, as do those of the parts `kept` names, and stays in the place. A place that holds none
 * yet is given `value`.
 */
export function overwrite<T extends object>(place: T | undefined, value: T, kept: Kept = []): T {
  if (place === undefined || place === value) return value;
  eachKept(value, kept, (key, part, parts) => {
    const held: unknown = Reflect.get(place, key);
    if (typeof held === "object" && held !== null) {
      Reflect.set(value, key, overwrite(held, part, parts));
    }
  });
  if (Array.isArray(place) && Array.isArray(value)) {
    replaceArray(place, value);
  } else {
    replaceObject(place, value);
  }
  return place;
}

function relocatedWhole<T extends object>(place: T): T {
  if (Array.isArray(place)) {
    const own = Object.assign([], place);
    arrayMoved(place, own);
    return own;
  }
  const own: T = Object.create(Object.getPrototypeOf(place));
  replaceDescriptors(own, descriptors(place));
  return own;
}

/**
 * What moves out of a place raw pointers are made of: an object of its own that holds what
 * `place` does, with one for each of the parts `kept` names.
 */
export function relocated<T extends object>(place: T, kept: Kept = []): T {
  const own = relocatedWhole(place);
  eachKept(own, kept, (key, part, parts) => {
    Reflect.set(own, key, relocated(part, parts));
  });
  return own;
}
