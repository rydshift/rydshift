import { HashMap } from "../collections/hash-map/hash-map.ts";
import { HashSet } from "../collections/hash-set/hash-set.ts";
import { BTreeMap } from "../collections/btree-map/btree-map.ts";
import { BTreeSet } from "../collections/btree-set/btree-set.ts";
import { VecDeque } from "../collections/vec-deque/vec-deque.ts";
import { BinaryHeap } from "../collections/binary-heap/binary-heap.ts";
import type {
  Clone,
  Hash,
  Ord,
  PartialEq,
  PartialOrd,
} from "../lang/traits.ts";
import type { Option } from "../option/index.ts";
import { some, unwrapSome } from "../option/option.ts";
import type { Result } from "../result/index.ts";
import type { Ordering } from "../cmp/index.ts";
import type { Ref } from "../lang/ref.ts";
import { cell } from "../lang/ref.ts";
import { panic } from "../lang/panic.ts";
import { count } from "./consumers.ts";
import { from } from "./sources.ts";

export interface DoubleEndedIter<T> {
  nextBack(): Option<T>;
}

export interface NumericOps<T> {
  readonly sumIdentity: T;
  readonly productIdentity: T;
  add(left: T, right: T): T;
  mul(left: T, right: T): T;
}

export interface IteratorRecord<I, T> {
  next(iterator: I): Option<T>;
}

export type ControlFlow<B, C> =
  | { readonly tag: "Break"; readonly "0": B }
  | { readonly tag: "Continue"; readonly "0": C };

export function isPresent<T>(value: Option<T>): boolean {
  return value !== null;
}

export function isDoubleEnded<T>(
  iterator: Iter<T>,
): iterator is Iter<T> & DoubleEndedIter<T> {
  return iterator.nextBack !== Iter.prototype.nextBack;
}

export function pullBack<T>(iterator: Iter<T>): Option<T> {
  if (!isDoubleEnded(iterator)) {
    throw new TypeError("nextBack requires a DoubleEndedIter");
  }
  return iterator.nextBack();
}

export abstract class Iter<T> implements Iterable<T> {
  abstract next(): Option<T>;

  /** Drops an item this iterator yielded that nothing took. */
  discard(_value: T): undefined {
    return undefined;
  }

  /**
   * Drops the iterator. One that owns the values it has not yielded drops them; no closure of
   * it runs. One that borrows or computes its items has nothing to drop.
   */
  drop(): undefined {
    return undefined;
  }

  nextBack(): Option<T> {
    throw new TypeError("nextBack requires a DoubleEndedIter");
  }

  /** The item `index` places on, each one before it dropped with `dropItem` or as the source would. */
  nth(index: number, dropItem?: (value: T) => void): Option<T> {
    for (let offset = 0; offset < index; offset += 1) {
      const skipped = this.next();
      if (!isPresent(skipped)) return null;
      if (dropItem === undefined) this.discard(unwrapSome(skipped));
      else dropItem(unwrapSome(skipped));
    }
    return this.next();
  }

  /** As `nth`, from the back. */
  nthBack(index: number, dropItem?: (value: T) => void): Option<T> {
    for (let offset = 0; offset < index; offset += 1) {
      const skipped = this.nextBack();
      if (!isPresent(skipped)) return null;
      if (dropItem === undefined) this.discard(unwrapSome(skipped));
      else dropItem(unwrapSome(skipped));
    }
    return this.nextBack();
  }

  [Symbol.iterator](): Iterator<T> {
    return {
      next: (): IteratorResult<T> => {
        const value = this.next();
        return isPresent(value)
          ? { done: false, value: unwrapSome(value) }
          : { done: true, value: undefined };
      },
    };
  }

  peek(): Option<T> {
    throw new TypeError("peek requires a Peekable");
  }

  sizeHint(): [number, Option<number>] {
    return [0, null];
  }

  len(): number {
    return count(this);
  }
}

export class ArrayIter<T> extends Iter<T> implements DoubleEndedIter<T> {
  private front = 0;
  private back: number;
  private readonly values: readonly { readonly value: T }[];
  constructor(
    values: readonly T[],
    private readonly dropValue?: (value: T) => void,
  ) {
    super();
    this.values = values.map((value) => ({ value }));
    this.back = values.length;
  }
  next(): Option<T> {
    if (this.front >= this.back) return null;
    const entry = this.values[this.front];
    if (entry === undefined) return null;
    this.front += 1;
    return some(entry.value);
  }
  override nextBack(): Option<T> {
    if (this.front >= this.back) return null;
    this.back -= 1;
    const entry = this.values[this.back];
    return entry === undefined ? null : some(entry.value);
  }
  override sizeHint(): [number, Option<number>] {
    const remaining = this.back - this.front;
    return [remaining, some(remaining)];
  }
  override len(): number {
    return this.back - this.front;
  }
  override discard(value: T): undefined {
    this.dropValue?.(value);
    return undefined;
  }
  override drop(): undefined {
    if (this.dropValue === undefined) return undefined;
    while (this.front < this.back) {
      const entry = this.values[this.front];
      this.front += 1;
      if (entry !== undefined) this.dropValue(entry.value);
    }
    return undefined;
  }
}

export class SpliceIter<T> extends Iter<T> {
  private nextIndex = 0;
  private finished = false;
  private readonly removed: readonly { readonly value: T }[];
  constructor(
    private readonly values: T[],
    private readonly start: number,
    removed: T[],
    private readonly replacements: Iterable<T>,
    private readonly dropValue?: (value: T) => void,
  ) {
    super();
    this.removed = removed.map((value) => ({ value }));
  }
  next(): Option<T> {
    const entry = this.removed[this.nextIndex];
    if (entry === undefined) {
      // Nothing can observe the vector between exhaustion and the drop, so a consumer that
      // takes the iterator by value and runs it dry need not drop it.
      this.drop();
      return null;
    }
    this.nextIndex += 1;
    return some(entry.value);
  }
  override discard(value: T): undefined {
    this.dropValue?.(value);
    return undefined;
  }
  override drop(): undefined {
    if (this.finished) return undefined;
    this.finished = true;
    while (this.nextIndex < this.removed.length) {
      const entry = this.removed[this.nextIndex];
      if (entry !== undefined) this.discard(entry.value);
      this.nextIndex += 1;
    }
    this.values.splice(this.start, 0, ...this.replacements);
    return undefined;
  }
}

/** An iterator behind `&mut`: what consumes it does not own the iterator it advances. */
export class ByRefIter<T> extends Iter<T> {
  constructor(private readonly source: Iter<T>) {
    super();
  }
  next(): Option<T> {
    return this.source.next();
  }
  override nextBack(): Option<T> {
    return pullBack(this.source);
  }
  override sizeHint(): [number, Option<number>] {
    return this.source.sizeHint();
  }
  override len(): number {
    return this.source.len();
  }
  override discard(value: T): undefined {
    return this.source.discard(value);
  }
  override drop(): undefined {
    return undefined;
  }
}

export class RecordIter<I, T> extends Iter<T> {
  constructor(
    private readonly iterator: I,
    private readonly record: IteratorRecord<I, T>,
    private readonly dropIterator?: (iterator: I) => void,
  ) {
    super();
  }
  next(): Option<T> {
    return this.record.next(this.iterator);
  }
  override drop(): undefined {
    this.dropIterator?.(this.iterator);
    return undefined;
  }
}

export class IterableIter<T> extends Iter<T> {
  constructor(private readonly iterator: Iterator<T>) {
    super();
  }
  next(): Option<T> {
    const result = this.iterator.next();
    return result.done ? null : some(result.value);
  }
}

export class FromFnIter<T> extends Iter<T> {
  constructor(private readonly producer: () => Option<T>) {
    super();
  }
  next(): Option<T> {
    return this.producer();
  }
}
export class RepeatIter<T> extends Iter<T> {
  constructor(
    private readonly value: T,
    private readonly cloneRecord: Clone<T>,
  ) {
    super();
  }
  next(): Option<T> {
    return some(this.cloneRecord.clone(this.value));
  }
}

export class RepeatNIter<T> extends Iter<T> implements DoubleEndedIter<T> {
  constructor(
    private readonly value: T,
    private remaining: number,
    private readonly cloneRecord: Clone<T>,
    private readonly dropValue?: (value: T) => void,
  ) {
    super();
    // Asked for no copies, it has nothing to hold the value for.
    if (remaining === 0) dropValue?.(value);
  }
  override discard(value: T): undefined {
    this.dropValue?.(value);
    return undefined;
  }
  override drop(): undefined {
    if (this.remaining === 0) return undefined;
    this.remaining = 0;
    this.dropValue?.(this.value);
    return undefined;
  }
  next(): Option<T> {
    if (this.remaining === 0) return null;
    this.remaining -= 1;
    return some(
      this.remaining === 0 ? this.value : this.cloneRecord.clone(this.value),
    );
  }
  override nextBack(): Option<T> {
    return this.next();
  }
  override sizeHint(): [number, Option<number>] {
    return [this.remaining, some(this.remaining)];
  }
  override len(): number {
    return this.remaining;
  }
}

export class SuccessorsIter<T> extends Iter<T> {
  constructor(
    private pending: Option<T>,
    private readonly successor: (value: T) => Option<T>,
  ) {
    super();
  }
  next(): Option<T> {
    const current = this.pending;
    if (isPresent(current)) this.pending = this.successor(unwrapSome(current));
    return current;
  }
}

export class MapIter<T, U> extends Iter<U> {
  constructor(
    private readonly source: Iter<T>,
    private readonly mapper: (value: T) => U,
  ) {
    super();
  }
  next(): Option<U> {
    const value = this.source.next();
    return isPresent(value) ? some(this.mapper(unwrapSome(value))) : null;
  }
  override nextBack(): Option<U> {
    const value = pullBack(this.source);
    return isPresent(value) ? some(this.mapper(unwrapSome(value))) : null;
  }
  override sizeHint(): [number, Option<number>] {
    return this.source.sizeHint();
  }
  override len(): number {
    return this.source.len();
  }
  override drop(): undefined {
    return this.source.drop();
  }
}

export class FilterIter<T> extends Iter<T> {
  constructor(
    private readonly source: Iter<T>,
    private readonly predicate: (value: T) => boolean,
    private readonly dropItem?: (value: T) => void,
  ) {
    super();
  }
  next(): Option<T> {
    while (true) {
      const value = this.source.next();
      if (!isPresent(value)) return null;
      const inner = unwrapSome(value);
      if (this.predicate(inner)) return value;
      this.discard(inner);
    }
  }
  override nextBack(): Option<T> {
    while (true) {
      const value = pullBack(this.source);
      if (!isPresent(value)) return null;
      const inner = unwrapSome(value);
      if (this.predicate(inner)) return value;
      this.discard(inner);
    }
  }
  override discard(value: T): undefined {
    if (this.dropItem === undefined) return this.source.discard(value);
    this.dropItem(value);
    return undefined;
  }
  override drop(): undefined {
    return this.source.drop();
  }
}

export class FilterMapIter<T, U> extends Iter<U> {
  constructor(
    private readonly source: Iter<T>,
    private readonly mapper: (value: T) => Option<U>,
  ) {
    super();
  }
  next(): Option<U> {
    while (true) {
      const value = this.source.next();
      if (!isPresent(value)) return null;
      const mapped = this.mapper(unwrapSome(value));
      if (isPresent(mapped)) return mapped;
    }
  }
  override nextBack(): Option<U> {
    while (true) {
      const value = pullBack(this.source);
      if (!isPresent(value)) return null;
      const mapped = this.mapper(unwrapSome(value));
      if (isPresent(mapped)) return mapped;
    }
  }
  override drop(): undefined {
    return this.source.drop();
  }
}

export class EnumerateIter<T> extends Iter<[number, T]> {
  private index = 0;
  constructor(private readonly source: Iter<T>) {
    super();
  }
  next(): Option<[number, T]> {
    const value = this.source.next();
    if (!isPresent(value)) return null;
    const pair: [number, T] = [this.index, unwrapSome(value)];
    this.index += 1;
    return some(pair);
  }
  override nextBack(): Option<[number, T]> {
    const remaining = this.source.len();
    const value = pullBack(this.source);
    return isPresent(value)
      ? some([this.index + remaining - 1, unwrapSome(value)])
      : null;
  }
  override sizeHint(): [number, Option<number>] {
    return this.source.sizeHint();
  }
  override len(): number {
    return this.source.len();
  }
  override drop(): undefined {
    return this.source.drop();
  }
}

export class ZipIter<T, U> extends Iter<[T, U]> {
  constructor(private readonly left: Iter<T>, private readonly right: Iter<U>) {
    super();
  }
  next(): Option<[T, U]> {
    const left = this.left.next();
    if (!isPresent(left)) return null;
    const right = this.right.next();
    return isPresent(right) ? some([unwrapSome(left), unwrapSome(right)]) : null;
  }
  override nextBack(): Option<[T, U]> {
    let leftLength = this.left.len();
    let rightLength = this.right.len();
    while (leftLength > rightLength) {
      pullBack(this.left);
      leftLength -= 1;
    }
    while (rightLength > leftLength) {
      pullBack(this.right);
      rightLength -= 1;
    }
    const left = pullBack(this.left);
    if (!isPresent(left)) return null;
    const right = pullBack(this.right);
    return isPresent(right) ? some([unwrapSome(left), unwrapSome(right)]) : null;
  }
  override len(): number {
    return Math.min(this.left.len(), this.right.len());
  }
  override drop(): undefined {
    this.left.drop();
    return this.right.drop();
  }
}

export class ChainIter<T> extends Iter<T> {
  private firstDone = false;
  private secondDone = false;
  private firstBackDone = false;
  private secondBackDone = false;
  constructor(
    private readonly first: Iter<T>,
    private readonly second: Iter<T>,
  ) {
    super();
  }
  next(): Option<T> {
    if (!this.firstDone) {
      const value = this.first.next();
      if (isPresent(value)) return value;
      this.firstDone = true;
    }
    if (this.secondDone) return null;
    const value = this.second.next();
    if (!isPresent(value)) this.secondDone = true;
    return value;
  }
  override nextBack(): Option<T> {
    if (!this.secondBackDone) {
      const value = pullBack(this.second);
      if (isPresent(value)) return value;
      this.secondBackDone = true;
    }
    if (this.firstBackDone) return null;
    const value = pullBack(this.first);
    if (!isPresent(value)) this.firstBackDone = true;
    return value;
  }
  override len(): number {
    return this.first.len() + this.second.len();
  }
  override discard(value: T): undefined {
    return this.first.discard(value);
  }
  override drop(): undefined {
    this.first.drop();
    return this.second.drop();
  }
}

export class TakeIter<T> extends Iter<T> {
  private backAligned = false;
  constructor(private readonly source: Iter<T>, private remaining: number) {
    super();
  }
  next(): Option<T> {
    if (this.remaining <= 0) return null;
    this.remaining -= 1;
    return this.source.next();
  }
  override nextBack(): Option<T> {
    if (this.remaining <= 0) return null;
    if (!this.backAligned) {
      this.backAligned = true;
      for (
        let excess = this.source.len() - this.remaining;
        excess > 0;
        excess -= 1
      ) {
        const value = pullBack(this.source);
        if (!isPresent(value)) return null;
        this.source.discard(unwrapSome(value));
      }
    }
    this.remaining -= 1;
    return pullBack(this.source);
  }
  override len(): number {
    return Math.min(this.remaining, this.source.len());
  }
  override discard(value: T): undefined {
    return this.source.discard(value);
  }
  override drop(): undefined {
    return this.source.drop();
  }
}

export class SkipIter<T> extends Iter<T> {
  private skipped = false;
  constructor(
    private readonly source: Iter<T>,
    private readonly amount: number,
    private readonly dropItem?: (value: T) => void,
  ) {
    super();
  }
  next(): Option<T> {
    if (!this.skipped) {
      this.skipped = true;
      for (let count = 0; count < this.amount; count += 1) {
        const value = this.source.next();
        if (!isPresent(value)) return null;
        this.discard(unwrapSome(value));
      }
    }
    return this.source.next();
  }
  override nextBack(): Option<T> {
    if (this.source.len() <= this.amount) return null;
    return pullBack(this.source);
  }
  override len(): number {
    return Math.max(this.source.len() - (this.skipped ? 0 : this.amount), 0);
  }
  override discard(value: T): undefined {
    if (this.dropItem === undefined) return this.source.discard(value);
    this.dropItem(value);
    return undefined;
  }
  override drop(): undefined {
    return this.source.drop();
  }
}

export class TakeWhileIter<T> extends Iter<T> {
  private done = false;
  constructor(
    private readonly source: Iter<T>,
    private readonly predicate: (value: T) => boolean,
    private readonly dropItem?: (value: T) => void,
  ) {
    super();
  }
  next(): Option<T> {
    if (this.done) return null;
    const value = this.source.next();
    if (!isPresent(value)) {
      this.done = true;
      return null;
    }
    if (!this.predicate(unwrapSome(value))) {
      this.done = true;
      this.discard(unwrapSome(value));
      return null;
    }
    return value;
  }
  override discard(value: T): undefined {
    if (this.dropItem === undefined) return this.source.discard(value);
    this.dropItem(value);
    return undefined;
  }
  override drop(): undefined {
    return this.source.drop();
  }
}

export class SkipWhileIter<T> extends Iter<T> {
  private skipping = true;
  constructor(
    private readonly source: Iter<T>,
    private readonly predicate: (value: T) => boolean,
    private readonly dropItem?: (value: T) => void,
  ) {
    super();
  }
  next(): Option<T> {
    while (true) {
      const value = this.source.next();
      if (!isPresent(value)) return null;
      if (!this.skipping || !this.predicate(unwrapSome(value))) {
        this.skipping = false;
        return value;
      }
      this.discard(unwrapSome(value));
    }
  }
  override discard(value: T): undefined {
    if (this.dropItem === undefined) return this.source.discard(value);
    this.dropItem(value);
    return undefined;
  }
  override drop(): undefined {
    return this.source.drop();
  }
}

export class MapWhileIter<T, U> extends Iter<U> {
  constructor(
    private readonly source: Iter<T>,
    private readonly mapper: (value: T) => Option<U>,
  ) {
    super();
  }
  next(): Option<U> {
    const value = this.source.next();
    return isPresent(value) ? this.mapper(unwrapSome(value)) : null;
  }
  override drop(): undefined {
    return this.source.drop();
  }
}

export class StepByIter<T> extends Iter<T> {
  private first = true;
  constructor(
    private readonly source: Iter<T>,
    private readonly step: number,
    private readonly dropItem?: (value: T) => void,
  ) {
    super();
  }
  next(): Option<T> {
    if (this.first) {
      this.first = false;
      return this.source.next();
    }
    for (let count = 1; count < this.step; count += 1) {
      const skipped = this.source.next();
      if (!isPresent(skipped)) return null;
      this.discard(unwrapSome(skipped));
    }
    return this.source.next();
  }
  override discard(value: T): undefined {
    if (this.dropItem === undefined) return this.source.discard(value);
    this.dropItem(value);
    return undefined;
  }
  override drop(): undefined {
    return this.source.drop();
  }
  override len(): number {
    const sourceLength = this.source.len();
    return this.first
      ? Math.ceil(sourceLength / this.step)
      : Math.floor(sourceLength / this.step);
  }
}

export class RevIter<T> extends Iter<T> {
  constructor(private readonly source: Iter<T> & DoubleEndedIter<T>) {
    super();
  }
  next(): Option<T> {
    return this.source.nextBack();
  }
  override nextBack(): Option<T> {
    return this.source.next();
  }
  override sizeHint(): [number, Option<number>] {
    return this.source.sizeHint();
  }
  override len(): number {
    return this.source.len();
  }
  override discard(value: T): undefined {
    return this.source.discard(value);
  }
  override drop(): undefined {
    return this.source.drop();
  }
}

export class FlatMapIter<T, U> extends Iter<U> {
  private front: Iter<U> | null = null;
  private back: Iter<U> | null = null;
  constructor(
    private readonly source: Iter<T>,
    private readonly mapper: (value: T) => Iterable<U>,
  ) {
    super();
  }
  next(): Option<U> {
    while (true) {
      if (this.front !== null) {
        const inner = this.front.next();
        if (isPresent(inner)) return inner;
        this.front = null;
      }
      const outer = this.source.next();
      if (!isPresent(outer)) return this.back?.next() ?? null;
      this.front = from(this.mapper(unwrapSome(outer)));
    }
  }
  override nextBack(): Option<U> {
    while (true) {
      if (this.back !== null) {
        const inner = pullBack(this.back);
        if (isPresent(inner)) return inner;
        this.back = null;
      }
      const outer = pullBack(this.source);
      if (!isPresent(outer)) {
        return this.front === null ? null : pullBack(this.front);
      }
      this.back = from(this.mapper(unwrapSome(outer)));
    }
  }
  override drop(): undefined {
    this.source.drop();
    this.front?.drop();
    this.back?.drop();
    return undefined;
  }
}

export class FlattenIter<T> extends Iter<T> {
  private front: Iter<T> | null = null;
  private back: Iter<T> | null = null;
  constructor(private readonly source: Iter<Iterable<T>>) {
    super();
  }
  next(): Option<T> {
    while (true) {
      if (this.front !== null) {
        const value = this.front.next();
        if (isPresent(value)) return value;
        this.front = null;
      }
      const next = this.source.next();
      if (!isPresent(next)) return this.back?.next() ?? null;
      this.front = from(unwrapSome(next));
    }
  }
  override nextBack(): Option<T> {
    while (true) {
      if (this.back !== null) {
        const value = pullBack(this.back);
        if (isPresent(value)) return value;
        this.back = null;
      }
      const next = pullBack(this.source);
      if (!isPresent(next)) {
        return this.front === null ? null : pullBack(this.front);
      }
      this.back = from(unwrapSome(next));
    }
  }
  override drop(): undefined {
    this.source.drop();
    this.front?.drop();
    this.back?.drop();
    return undefined;
  }
}

export class ScanIter<T, S, U> extends Iter<U> {
  private readonly state: Ref<S>;
  constructor(
    private readonly source: Iter<T>,
    state: S,
    private readonly mapper: (state: Ref<S>, value: T) => Option<U>,
  ) {
    super();
    this.state = cell(state);
  }
  next(): Option<U> {
    const value = this.source.next();
    if (!isPresent(value)) return null;
    return this.mapper(this.state, unwrapSome(value));
  }
  override drop(): undefined {
    return this.source.drop();
  }
}

export class InspectIter<T> extends Iter<T> {
  constructor(
    private readonly source: Iter<T>,
    private readonly inspector: (value: T) => void,
  ) {
    super();
  }
  next(): Option<T> {
    const value = this.source.next();
    if (isPresent(value)) this.inspector(unwrapSome(value));
    return value;
  }
  override nextBack(): Option<T> {
    const value = pullBack(this.source);
    if (isPresent(value)) this.inspector(unwrapSome(value));
    return value;
  }
  override sizeHint(): [number, Option<number>] {
    return this.source.sizeHint();
  }
  override len(): number {
    return this.source.len();
  }
  override discard(value: T): undefined {
    return this.source.discard(value);
  }
  override drop(): undefined {
    return this.source.drop();
  }
}

export class FuseIter<T> extends Iter<T> {
  private done = false;
  constructor(private readonly source: Iter<T>) {
    super();
  }
  next(): Option<T> {
    if (this.done) return null;
    const value = this.source.next();
    if (!isPresent(value)) this.done = true;
    return value;
  }
  override nextBack(): Option<T> {
    if (this.done) return null;
    const value = pullBack(this.source);
    if (!isPresent(value)) this.done = true;
    return value;
  }
  override sizeHint(): [number, Option<number>] {
    return this.done ? [0, 0] : this.source.sizeHint();
  }
  override len(): number {
    return this.done ? 0 : this.source.len();
  }
  override discard(value: T): undefined {
    return this.source.discard(value);
  }
  override drop(): undefined {
    return this.source.drop();
  }
}

export class CycleIter<T> extends Iter<T> {
  private readonly values: { readonly value: T }[] = [];
  private index = 0;
  private sourceDone = false;
  constructor(
    private readonly source: Iter<T>,
    private readonly cloneRecord: Clone<T>,
  ) {
    super();
  }
  next(): Option<T> {
    if (!this.sourceDone) {
      const value = this.source.next();
      if (isPresent(value)) {
        const unwrapped = unwrapSome(value);
        this.values.push({ value: this.cloneRecord.clone(unwrapped) });
        return value;
      }
      this.sourceDone = true;
    }
    if (this.values.length === 0) return null;
    const entry = this.values[this.index];
    if (entry === undefined) return null;
    this.index = (this.index + 1) % this.values.length;
    return some(this.cloneRecord.clone(entry.value));
  }
}

export class Peekable<T> extends Iter<T> {
  private cached: Option<T> = null;
  private hasCached = false;
  constructor(private readonly source: Iter<T>) {
    super();
  }
  override peek(): Option<T> {
    if (!this.hasCached) {
      this.cached = this.source.next();
      this.hasCached = true;
    }
    return this.cached;
  }
  next(): Option<T> {
    if (!this.hasCached) return this.source.next();
    const value = this.cached;
    this.cached = null;
    this.hasCached = false;
    return value;
  }
  nextIf(predicate: (value: T) => boolean): Option<T> {
    const value = this.peek();
    if (!isPresent(value) || !predicate(unwrapSome(value))) return null;
    return this.next();
  }
  nextIfEq(expected: T, eq: PartialEq<T>): Option<T> {
    return this.nextIf((value) => eq.eq(value, expected));
  }
  override nextBack(): Option<T> {
    const value = pullBack(this.source);
    return isPresent(value) ? value : this.next();
  }
  override sizeHint(): [number, Option<number>] {
    const [minimum, maximum] = this.source.sizeHint();
    const cached = this.hasCached && isPresent(this.cached) ? 1 : 0;
    return [
      minimum + cached,
      maximum === null ? null : some(unwrapSome(maximum) + cached),
    ];
  }
  override len(): number {
    return this.source.len() +
      (this.hasCached && isPresent(this.cached) ? 1 : 0);
  }
  override discard(value: T): undefined {
    return this.source.discard(value);
  }
  override drop(): undefined {
    this.source.drop();
    const cached = this.cached;
    this.cached = null;
    this.hasCached = false;
    if (isPresent(cached)) this.source.discard(unwrapSome(cached));
    return undefined;
  }
}
