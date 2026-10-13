import type { Clone, Debug, Default, Ord } from "../../lang/traits.ts";
import { hasElement } from "../../vec/element.ts";
import type { Formatter } from "../../fmt/fmt.ts";
import type { Option } from "../../option/index.ts";
import { some, unwrapSome } from "../../option/option.ts";
import { Iter } from "../../iter/iter.ts";
import { of } from "../../iter/sources.ts";
import { debugList as debugListFormatter, entriesDebugList, finishDebugList } from "../../fmt/fmt.ts";

export class BinaryHeap<T> implements Iterable<T> {
  readonly values: T[] = [];
  constructor(public readonly elementOrd: Ord<T>) {}
  [Symbol.iterator](): Iterator<T> {
    return this.values[Symbol.iterator]();
  }
}

export function newBinaryHeap<T>(ord: Ord<T>): BinaryHeap<T> {
  return new BinaryHeap(ord);
}

export function withCapacity<T>(_capacity: number, ord: Ord<T>): BinaryHeap<T> {
  return newBinaryHeap(ord);
}

export function from<T>(values: Iterable<T>, ord: Ord<T>): BinaryHeap<T> {
  const heap = newBinaryHeap(ord);
  for (const value of values) push(heap, value);
  return heap;
}

export function at<T>(self: BinaryHeap<T>, index: number): T {
  const value = self.values[index];
  if (hasElement(self.values, index, value)) return value;
  throw new Error("invalid BinaryHeap storage");
}

export function push<T>(self: BinaryHeap<T>, value: T): undefined {
  self.values.push(value);
  let index = self.values.length - 1;
  while (index > 0) {
    const parent = Math.floor((index - 1) / 2);
    const parentValue = at(self, parent);
    const current = at(self, index);
    if (self.elementOrd.cmp(parentValue, current) !== "Less") break;
    self.values[parent] = current;
    self.values[index] = parentValue;
    index = parent;
  }
}

export function pop<T>(self: BinaryHeap<T>): Option<T> {
  if (self.values.length === 0) return null;
  const top = at(self, 0);
  const last = at(self, self.values.length - 1);
  self.values.length -= 1;
  if (self.values.length !== 0) {
    self.values[0] = last;
    let index = 0;
    while (true) {
      const left = index * 2 + 1;
      const right = left + 1;
      if (left >= self.values.length) break;
      let child = left;
      const leftValue = at(self, left);
      if (
        right < self.values.length &&
        self.elementOrd.cmp(leftValue, at(self, right)) === "Less"
      ) child = right;
      const parentValue = at(self, index);
      const childValue = at(self, child);
      if (self.elementOrd.cmp(parentValue, childValue) !== "Less") break;
      self.values[index] = childValue;
      self.values[child] = parentValue;
      index = child;
    }
  }
  return some(top);
}

export function peek<T>(self: BinaryHeap<T>): Option<T> {
  return self.values.length === 0 ? null : some(at(self, 0));
}

export function len<T>(self: BinaryHeap<T>): number {
  return self.values.length;
}

export function isEmpty<T>(self: BinaryHeap<T>): boolean {
  return self.values.length === 0;
}

export function iter<T>(self: BinaryHeap<T>): Iter<T> {
  return of(self.values);
}

export function clear<T>(self: BinaryHeap<T>, dropValue?: (value: T) => void): undefined {
  const removed = self.values.splice(0);
  if (dropValue !== undefined) for (const value of removed) dropValue(value);
}

export function drain<T>(self: BinaryHeap<T>, dropValue?: (value: T) => void): Iter<T> {
  return of(self.values.splice(0), dropValue);
}

export function retain<T>(self: BinaryHeap<T>, predicate: (value: T) => boolean, dropValue?: (value: T) => void): undefined {
  const retained: T[] = [];
  for (const value of self.values) {
    if (predicate(value)) retained.push(value);
    else dropValue?.(value);
  }
  self.values.length = 0;
  for (const value of retained) push(self, value);
}

export function extend<T>(self: BinaryHeap<T>, values: Iterable<T>): undefined {
  for (const value of values) push(self, value);
}

export function intoSortedVec<T>(self: BinaryHeap<T>): T[] {
  const output: T[] = [];
  while (!isEmpty(self)) {
    const value = pop(self);
    if (value !== null) output.push(unwrapSome<T>(value));
  }
  output.reverse();
  return output;
}

export function intoVec<T>(self: BinaryHeap<T>): T[] {
  return self.values.splice(0);
}

export function CloneBinaryHeap<T>(element: Clone<T>): Clone<BinaryHeap<T>> {
  return {
    clone: (source) =>
      from(source.values.map(element.clone), source.elementOrd),
  };
}

export function DebugBinaryHeap<T>(element: Debug<T>): Debug<BinaryHeap<T>> {
  return {
    fmt: (heap, formatter: Formatter) => {
      const builder = debugListFormatter(formatter);
      entriesDebugList(builder, heap, element);
      finishDebugList(builder);
    },
  };
}

export function DefaultBinaryHeap<T>(ord: Ord<T>): Default<BinaryHeap<T>> {
  return { default: () => newBinaryHeap(ord) };
}
