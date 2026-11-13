// Arrays whose elements are read and written somewhere else: the rest of an array pattern bound
// by mutable reference, and the windows a mutable slice lends as arrays. Rust borrows the
// elements where they are, and an array is an array everywhere generated code reads one, so each
// view is one: its length is the view's, and an element of it is the element it stands for.

/** The element `key` names in an array of `length` elements, or null for any other key. */
function elementIndex(key: string | symbol, length: number): number | null {
  if (typeof key !== "string") return null;
  const index = Number(key);
  return Number.isInteger(index) && index >= 0 && index < length && String(index) === key ? index : null;
}

/** An array of `length` elements, each read by `read` and written by `write`. */
export function arrayProxy<T>(
  length: number,
  read: (index: number) => T | undefined,
  write: (index: number, value: T) => void,
): T[] {
  const shape: T[] = new Array<T>(length);
  const handler: ProxyHandler<T[]> = {
    get(target: T[], key: string | symbol, receiver: unknown): unknown {
      const index = elementIndex(key, target.length);
      return index === null ? Reflect.get(target, key, receiver) : read(index);
    },
    set(target: T[], key: string | symbol, value: T, receiver: unknown): boolean {
      const index = elementIndex(key, target.length);
      if (index === null) return Reflect.set(target, key, value, receiver);
      write(index, value);
      return true;
    },
    has(target: T[], key: string | symbol): boolean {
      return elementIndex(key, target.length) !== null || Reflect.has(target, key);
    },
    getOwnPropertyDescriptor(target: T[], key: string | symbol): PropertyDescriptor | undefined {
      const index = elementIndex(key, target.length);
      if (index === null) return Reflect.getOwnPropertyDescriptor(target, key);
      return { value: read(index), writable: true, enumerable: true, configurable: true };
    },
    ownKeys(target: T[]): (string | symbol)[] {
      const keys: (string | symbol)[] = Array.from({ length: target.length }, (_, index) => String(index));
      return keys.concat(Reflect.ownKeys(target));
    },
  };
  return new Proxy(shape, handler);
}

/** The elements `start` to `end` of `values`, as an array that reads and writes them in `values`. */
export function arrayViewMut<T>(values: T[], start: number, end: number): T[] {
  return arrayProxy(
    end - start,
    (index) => values[start + index],
    (index, value) => {
      values[start + index] = value;
    },
  );
}
