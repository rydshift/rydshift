import type {
  Clone,
  Debug,
  Default,
  Hash,
  Ord,
  PartialEq,
  PartialOrd,
} from "../../lang/traits.ts";
import { hasElement } from "../../vec/element.ts";
import type { Formatter } from "../../fmt/fmt.ts";
import type { Option } from "../../option/index.ts";
import { some } from "../../option/option.ts";
import { panic } from "../../lang/panic.ts";
import type { Ref } from "../../lang/ref.ts";
import { ref } from "../../lang/ref.ts";
import { Iter } from "../../iter/iter.ts";
import type { RangeBounds } from "../../ops/range.ts";
import { Hash as hashVec, Ord as ordVec, PartialOrd as partialOrdVec } from "../../vec/records.ts";
import { SliceMut } from "../../vec/slice-mut.ts";
import { of } from "../../iter/sources.ts";
import { debugList as debugListFormatter, entriesDebugList, finishDebugList } from "../../fmt/fmt.ts";

export class VecDeque<T> implements Iterable<T> {
  values: T[];
  constructor(values: T[]) {
    this.values = values;
  }
  [Symbol.iterator](): Iterator<T> {
    return this.values[Symbol.iterator]();
  }
}

export function newVecDeque<T>(): VecDeque<T> {
  return new VecDeque([]);
}

export function withCapacity<T>(_capacity: number): VecDeque<T> {
  return newVecDeque();
}

export function from<T>(values: Iterable<T>): VecDeque<T> {
  return new VecDeque(Array.from(values));
}

export function iterMutValue<T>(deque: VecDeque<T>): Iter<T> {
  return iter(deque);
}

export function at<T>(self: VecDeque<T>, index: number): T | null {
  const value = self.values[index];
  return hasElement(self.values, index, value) ? value : null;
}

export function pushBack<T>(self: VecDeque<T>, value: T): undefined {
  self.values.push(value);
}

export function pushFront<T>(self: VecDeque<T>, value: T): undefined {
  self.values.unshift(value);
}

export function popBack<T>(self: VecDeque<T>): Option<T> {
  if (self.values.length === 0) return null;
  const value = indexVecDeque(self, self.values.length - 1);
  self.values.length -= 1;
  return some(value);
}

export function popFront<T>(self: VecDeque<T>): Option<T> {
  if (self.values.length === 0) return null;
  const value = indexVecDeque(self, 0);
  self.values.splice(0, 1);
  return some(value);
}

export function front<T>(self: VecDeque<T>): Option<T> {
  return get(self, 0);
}

export function back<T>(self: VecDeque<T>): Option<T> {
  return get(self, self.values.length - 1);
}

export function get<T>(self: VecDeque<T>, index: number): Option<T> {
  return index < 0 || index >= self.values.length
    ? null
    : some(indexVecDeque(self, index));
}

export function indexVecDeque<T>(self: VecDeque<T>, index: number): T {
  const value = self.values[index];
  if (hasElement(self.values, index, value)) return value;
  return panic(
    `index out of bounds: the len is ${self.values.length} but the index is ${index}`,
  );
}

export function len<T>(self: VecDeque<T>): number {
  return self.values.length;
}

export function isEmpty<T>(self: VecDeque<T>): boolean {
  return self.values.length === 0;
}

export function iter<T>(self: VecDeque<T>): Iter<T> {
  return of(self.values);
}

export function iterMut<T>(self: VecDeque<T>): Iter<Ref<T>> {
  return of(
    self.values.map((_value, index) =>
      ref(() => indexVecDeque(self, index), (value) => {
        self.values[index] = value;
      })
    ),
  );
}

export function rotateLeft<T>(self: VecDeque<T>, middle: number): undefined {
  if (middle > self.values.length) {
    panic(`assertion failed: n <= self.len()`);
  }
  self.values.push(...self.values.splice(0, middle));
}

export function rotateRight<T>(self: VecDeque<T>, middle: number): undefined {
  if (middle > self.values.length) {
    panic(`assertion failed: n <= self.len()`);
  }
  rotateLeft(self, self.values.length - middle);
}

export function makeContiguous<T>(self: VecDeque<T>): SliceMut<T> {
  return new SliceMut(self.values, 0, self.values.length);
}

export function contains<T>(self: VecDeque<T>, value: T, eq: PartialEq<T>): boolean {
  return self.values.some((candidate) => eq.eq(candidate, value));
}

export function clear<T>(self: VecDeque<T>, dropValue?: (value: T) => void): undefined {
  truncate(self, 0, dropValue);
}

export function truncate<T>(self: VecDeque<T>, length: number, dropValue?: (value: T) => void): undefined {
  if (length >= self.values.length) return undefined;
  const removed = self.values.splice(Math.max(0, length));
  if (dropValue !== undefined) for (const value of removed) dropValue(value);
}

export function retain<T>(self: VecDeque<T>, predicate: (value: T) => boolean, dropValue?: (value: T) => void): undefined {
  let destination = 0;
  for (const value of self.values) {
    if (predicate(value)) {
      self.values[destination] = value;
      destination += 1;
    } else dropValue?.(value);
  }
  self.values.length = destination;
}

export function extend<T>(self: VecDeque<T>, values: Iterable<T>): undefined {
  self.values.push(...values);
}

export function drain<T>(self: VecDeque<T>, bounds: RangeBounds<number>, dropValue?: (value: T) => void): Iter<T> {
  const start = bounds.start ?? 0;
  const end = bounds.end === null
    ? self.values.length
    : bounds.end + (bounds.inclusive ? 1 : 0);
  if (end > self.values.length) {
    panic(
      `range end index ${end} out of range for slice of length ${self.values.length}`,
    );
  }
  if (start > end) panic(`slice index starts at ${start} but ends at ${end}`);
  return of(self.values.splice(start, end - start), dropValue);
}

export function PartialEqVecDeque<T>(element: PartialEq<T>): PartialEq<VecDeque<T>> {
  return {
    eq: (left, right) =>
      left.values.length === right.values.length &&
      left.values.every((value, index) =>
        element.eq(value, indexVecDeque(right, index))
      ),
  };
}

export function PartialOrdVecDeque<T>(element: PartialOrd<T>): PartialOrd<VecDeque<T>> {
  return {
    partialCmp: (left, right) =>
      partialOrdVec(element).partialCmp(left.values, right.values),
  };
}

export function OrdVecDeque<T>(element: Ord<T>): Ord<VecDeque<T>> {
  return {
    cmp: (left, right) => ordVec(element).cmp(left.values, right.values),
  };
}

export function HashVecDeque<T>(element: Hash<T>): Hash<VecDeque<T>> {
  return {
    hash: (deque, state) => hashVec(element).hash(deque.values, state),
  };
}

export function CloneVecDeque<T>(element: Clone<T>): Clone<VecDeque<T>> {
  return {
    clone: (source) => from(source.values.map(element.clone)),
  };
}

export function DebugVecDeque<T>(element: Debug<T>): Debug<VecDeque<T>> {
  return {
    fmt: (deque, formatter: Formatter) => {
      const builder = debugListFormatter(formatter);
      entriesDebugList(builder, deque, element);
      finishDebugList(builder);
    },
  };
}

export function DefaultVecDeque<T>(): Default<VecDeque<T>> {
  return { default: () => newVecDeque() };
}
