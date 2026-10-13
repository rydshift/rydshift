import type { Ref } from "../lang/ref.ts";
import type { Clone, Default } from "../lang/traits.ts";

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
    const descriptor = Object.getOwnPropertyDescriptor(target, key);
    if (descriptor?.configurable) Reflect.deleteProperty(target, key);
  }
  for (const [key, descriptor] of values) {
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

export function replaceObject<T extends object>(place: T, value: T): T {
    const previous: T = Object.create(Object.getPrototypeOf(place));
    replaceDescriptors(previous, descriptors(place));
    replaceDescriptors(place, descriptors(value));
    return previous;
  }

export function replaceArray<T>(place: T[], value: T[]): T[] {
    const previous = place.splice(0, place.length);
    place.push(...value);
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
