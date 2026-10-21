// The rest of an array pattern bound by mutable reference: an array of the rest's length whose
// elements are those of the array it is part of, read and written where they are.

/** The element `key` names in an array of `length` elements, or null for any other key. */
function elementIndex(key: string | symbol, length: number): number | null {
  if (typeof key !== "string") return null;
  const index = Number(key);
  return Number.isInteger(index) && index >= 0 && index < length && String(index) === key ? index : null;
}

/**
 * The elements `start` to `end` of `values`, as an array that reads and writes them in
 * `values`. Rust's rest borrows the array's elements, and an array is an array everywhere
 * generated code reads one, so the view is one: its length is the rest's, and an element of it
 * is the element of `values` it stands for.
 */
export function arrayViewMut<T>(values: T[], start: number, end: number): T[] {
  const shape: T[] = new Array<T>(end - start);
  return new Proxy(shape, {
    get(target, key, receiver) {
      const index = elementIndex(key, target.length);
      return index === null ? Reflect.get(target, key, receiver) : values[start + index];
    },
    set(target, key, value, receiver) {
      const index = elementIndex(key, target.length);
      if (index === null) return Reflect.set(target, key, value, receiver);
      values[start + index] = value;
      return true;
    },
    has(target, key) {
      return elementIndex(key, target.length) !== null || Reflect.has(target, key);
    },
    getOwnPropertyDescriptor(target, key) {
      const index = elementIndex(key, target.length);
      if (index === null) return Reflect.getOwnPropertyDescriptor(target, key);
      return { value: values[start + index], writable: true, enumerable: true, configurable: true };
    },
    ownKeys(target) {
      const keys: (string | symbol)[] = Array.from({ length: target.length }, (_, index) => String(index));
      return keys.concat(Reflect.ownKeys(target));
    },
  });
}
