import { unwinding } from "../lang/panic.ts";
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

/** What a sum adds with, from what. */
export interface SumOps<T> {
  readonly sumIdentity: T;
  add(left: T, right: T): T;
}

/** What a product multiplies with, from what. */
export interface ProductOps<T> {
  readonly productIdentity: T;
  mul(left: T, right: T): T;
}

/** The record of an iterator of the program's; `P` is how the program holds a `usize`. */
export interface IteratorRecord<I, T, P extends number | bigint = number> {
  next(iterator: I): Option<T>;
  /** An iterator that overrides `size_hint` hands its own. */
  readonly sizeHint?: ((iterator: I) => [P, Option<P>]) | undefined;
  /** A double-ended iterator hands its `next_back`. */
  readonly nextBack?: ((iterator: I) => Option<T>) | undefined;
  /** An exact-size iterator that overrides `len` hands its own. */
  readonly len?: ((iterator: I) => P) | undefined;
}

/** How the runtime holds `usize::MAX`. */
export const USIZE_MAX = 2 ** 64;

/** `usize::saturating_add`. */
export function saturatingAdd(left: number, right: number): number {
  return left >= USIZE_MAX || right >= USIZE_MAX || left + right >= USIZE_MAX ? USIZE_MAX : left + right;
}

/** `usize::checked_add`. */
export function checkedAdd(left: number, right: number): Option<number> {
  if (left >= USIZE_MAX) return right === 0 ? some(left) : null;
  if (right >= USIZE_MAX) return left === 0 ? some(right) : null;
  return left + right > USIZE_MAX ? null : some(left + right);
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

/**
 * Calls `call` with `value`, which the caller holds and lends it: a panic that ends the call
 * drops the value before it goes on, as Rust drops the local that held it.
 */
export function lend<T, R>(value: T, drop: (value: T) => void, call: (value: T) => R): R {
  try {
    return call(value);
  } catch (error) {
    unwinding(error, () => drop(value));
    throw error;
  }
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
  front = 0;
  back: number;
  readonly values: readonly { readonly value: T }[];
  constructor(
    values: readonly T[],
    readonly dropValue?: (value: T) => void,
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

/** An iterator that, as a search's or a tree range's does in Rust, does not say how many it holds. */
export class UncountedIter<T> extends ArrayIter<T> {
  override sizeHint(): [number, Option<number>] {
    return [0, null];
  }
}

/**
 * The characters of a string, or what is read off each, with the size hint Rust's `Chars`
 * gives: from the bytes left, a character is at most four of them and at least one.
 */
export class TextIter<T> extends Iter<T> implements DoubleEndedIter<T> {
  front = 0;
  back: number;
  bytesLeft: number;
  constructor(
    readonly items: readonly T[],
    readonly widths: readonly number[],
  ) {
    super();
    this.back = items.length;
    this.bytesLeft = widths.reduce((total, width) => total + width, 0);
  }
  next(): Option<T> {
    if (this.front >= this.back) return null;
    const index = this.front;
    this.front += 1;
    return this.taken(index);
  }
  override nextBack(): Option<T> {
    if (this.front >= this.back) return null;
    this.back -= 1;
    return this.taken(this.back);
  }
  override sizeHint(): [number, Option<number>] {
    return [Math.ceil(this.bytesLeft / 4), some(this.bytesLeft)];
  }
  override len(): number {
    return this.back - this.front;
  }
  private taken(index: number): Option<T> {
    const item = this.items[index];
    const bytes = this.widths[index];
    if (item === undefined || bytes === undefined) return null;
    this.bytesLeft -= bytes;
    return some(item);
  }
}

export class SpliceIter<T> extends Iter<T> {
  nextIndex = 0;
  finished = false;
  readonly removed: readonly { readonly value: T }[];
  constructor(
    readonly values: T[],
    readonly start: number,
    removed: T[],
    readonly replacements: Iterable<T>,
    readonly dropValue?: (value: T) => void,
  ) {
    super();
    this.removed = removed.map((value) => ({ value }));
  }
  override sizeHint(): [number, Option<number>] {
    const remaining = this.removed.length - this.nextIndex;
    return [remaining, some(remaining)];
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
  constructor(readonly source: Iter<T>) {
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
    readonly iterator: I,
    readonly record: IteratorRecord<I, T>,
    readonly dropIterator?: (iterator: I) => void,
  ) {
    super();
  }
  /** What the iterator's own `size_hint` says, or Rust's default. */
  override sizeHint(): [number, Option<number>] {
    return this.record.sizeHint?.(this.iterator) ?? [0, null];
  }
  next(): Option<T> {
    return this.record.next(this.iterator);
  }
  override nextBack(): Option<T> {
    return this.record.nextBack === undefined ? super.nextBack() : this.record.nextBack(this.iterator);
  }
  /** The iterator's own `len`, or Rust's: the hint, which must be exact. */
  override len(): number {
    if (this.record.len !== undefined) return this.record.len(this.iterator);
    const [lower, upper] = this.sizeHint();
    if (!isPresent(upper) || unwrapSome(upper) !== lower) {
      const left = isPresent(upper) ? `Some(${unwrapSome(upper)})` : "None";
      panic(`assertion \`left == right\` failed\n  left: ${left}\n right: Some(${lower})`);
    }
    return lower;
  }
  override drop(): undefined {
    this.dropIterator?.(this.iterator);
    return undefined;
  }
}

export class IterableIter<T> extends Iter<T> {
  constructor(
    readonly iterator: Iterator<T>,
    readonly dropValue?: (value: T) => void,
  ) {
    super();
  }
  next(): Option<T> {
    const result = this.iterator.next();
    return result.done ? null : some(result.value);
  }
  override discard(value: T): undefined {
    this.dropValue?.(value);
    return undefined;
  }
  override drop(): undefined {
    if (this.dropValue === undefined) return undefined;
    for (let result = this.iterator.next(); !result.done; result = this.iterator.next()) {
      this.dropValue(result.value);
    }
    return undefined;
  }
}

export class FromFnIter<T> extends Iter<T> {
  constructor(readonly producer: () => Option<T>) {
    super();
  }
  next(): Option<T> {
    return this.producer();
  }
}
export class RepeatIter<T> extends Iter<T> {
  constructor(
    readonly value: T,
    readonly cloneRecord: Clone<T>,
  ) {
    super();
  }
  override sizeHint(): [number, Option<number>] {
    return [USIZE_MAX, null];
  }
  next(): Option<T> {
    return some(this.cloneRecord.clone(this.value));
  }
}

export class RepeatNIter<T> extends Iter<T> implements DoubleEndedIter<T> {
  constructor(
    /** The element and how many more times it is given; none once the last is given or dropped. */
    public held: { readonly value: T; remaining: number } | null,
    readonly cloneRecord: Clone<T>,
    readonly dropValue?: (value: T) => void,
  ) {
    super();
  }
  override discard(value: T): undefined {
    this.dropValue?.(value);
    return undefined;
  }
  override drop(): undefined {
    const held = this.held;
    this.held = null;
    if (held !== null) this.dropValue?.(held.value);
    return undefined;
  }
  next(): Option<T> {
    const held = this.held;
    if (held === null) return null;
    held.remaining -= 1;
    if (held.remaining > 0) return some(this.cloneRecord.clone(held.value));
    this.held = null;
    return some(held.value);
  }
  override nextBack(): Option<T> {
    return this.next();
  }
  override sizeHint(): [number, Option<number>] {
    const remaining = this.len();
    return [remaining, some(remaining)];
  }
  override len(): number {
    return this.held === null ? 0 : this.held.remaining;
  }
}

export class SuccessorsIter<T> extends Iter<T> {
  constructor(
    public pending: Option<T>,
    readonly successor: (value: T) => Option<T>,
    readonly dropValue?: (value: T) => void,
  ) {
    super();
  }
  override sizeHint(): [number, Option<number>] {
    return isPresent(this.pending) ? [1, null] : [0, some(0)];
  }
  next(): Option<T> {
    const current = this.pending;
    if (isPresent(current)) this.pending = this.successor(unwrapSome(current));
    return current;
  }
  override discard(value: T): undefined {
    this.dropValue?.(value);
    return undefined;
  }
  /** The value it would give next is its own, and goes with it. */
  override drop(): undefined {
    const pending = this.pending;
    this.pending = null;
    if (isPresent(pending)) this.dropValue?.(unwrapSome(pending));
    return undefined;
  }
}

export class MapIter<T, U> extends Iter<U> {
  constructor(
    readonly source: Iter<T>,
    readonly mapper: (value: T) => U,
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
    readonly source: Iter<T>,
    readonly predicate: (value: T) => boolean,
    readonly dropItem?: (value: T) => void,
  ) {
    super();
  }
  override sizeHint(): [number, Option<number>] {
    return [0, this.source.sizeHint()[1]];
  }
  next(): Option<T> {
    while (true) {
      const value = this.source.next();
      if (!isPresent(value)) return null;
      const inner = unwrapSome(value);
      if (lend(inner, (held) => this.discard(held), this.predicate)) return value;
      this.discard(inner);
    }
  }
  override nextBack(): Option<T> {
    while (true) {
      const value = pullBack(this.source);
      if (!isPresent(value)) return null;
      const inner = unwrapSome(value);
      if (lend(inner, (held) => this.discard(held), this.predicate)) return value;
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
    readonly source: Iter<T>,
    readonly mapper: (value: T) => Option<U>,
  ) {
    super();
  }
  override sizeHint(): [number, Option<number>] {
    return [0, this.source.sizeHint()[1]];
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

/**
 * `enumerate`, counting with `counted`: a number, or a bigint for a crate that holds `usize`
 * as one.
 */
export class EnumerateIter<T, C extends number | bigint = number> extends Iter<[C, T]> {
  index = 0;
  constructor(readonly source: Iter<T>, readonly counted: (index: number) => C) {
    super();
  }
  next(): Option<[C, T]> {
    const value = this.source.next();
    if (!isPresent(value)) return null;
    const pair: [C, T] = [this.counted(this.index), unwrapSome(value)];
    this.index += 1;
    return some(pair);
  }
  override nextBack(): Option<[C, T]> {
    const remaining = this.source.len();
    const value = pullBack(this.source);
    if (!isPresent(value)) return null;
    const pair: [C, T] = [this.counted(this.index + remaining - 1), unwrapSome(value)];
    return some(pair);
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
  constructor(readonly left: Iter<T>, readonly right: Iter<U>) {
    super();
  }
  override sizeHint(): [number, Option<number>] {
    const [leftLower, leftUpper] = this.left.sizeHint();
    const [rightLower, rightUpper] = this.right.sizeHint();
    const upper = leftUpper === null
      ? rightUpper
      : rightUpper === null
      ? leftUpper
      : some(Math.min(unwrapSome<number>(leftUpper), unwrapSome<number>(rightUpper)));
    return [Math.min(leftLower, rightLower), upper];
  }
  next(): Option<[T, U]> {
    const left = this.left.next();
    if (!isPresent(left)) return null;
    const right = this.right.next();
    if (isPresent(right)) return some([unwrapSome(left), unwrapSome(right)]);
    // The item whose partner ran out is dropped.
    this.left.discard(unwrapSome(left));
    return null;
  }
  override nextBack(): Option<[T, U]> {
    // The longer side's items past the shorter one's end are dropped first.
    let leftLength = this.left.len();
    let rightLength = this.right.len();
    while (leftLength > rightLength) {
      const extra = pullBack(this.left);
      if (isPresent(extra)) this.left.discard(unwrapSome(extra));
      leftLength -= 1;
    }
    while (rightLength > leftLength) {
      const extra = pullBack(this.right);
      if (isPresent(extra)) this.right.discard(unwrapSome(extra));
      rightLength -= 1;
    }
    const left = pullBack(this.left);
    if (!isPresent(left)) return null;
    const right = pullBack(this.right);
    if (isPresent(right)) return some([unwrapSome(left), unwrapSome(right)]);
    this.left.discard(unwrapSome(left));
    return null;
  }
  override len(): number {
    return Math.min(this.left.len(), this.right.len());
  }
  override drop(): undefined {
    this.left.drop();
    return this.right.drop();
  }
}

/**
 * Rust's `Chain`: the first iterator goes, dropped, once it ends from the front, and the second
 * once it ends from the back.
 */
export class ChainIter<T> extends Iter<T> {
  constructor(
    public first: Iter<T> | null,
    public second: Iter<T> | null,
  ) {
    super();
  }
  override sizeHint(): [number, Option<number>] {
    const first = this.first?.sizeHint() ?? null;
    const second = this.second?.sizeHint() ?? null;
    if (first === null) return second ?? [0, some(0)];
    if (second === null) return first;
    const upper = first[1] === null || second[1] === null
      ? null
      : checkedAdd(unwrapSome<number>(first[1]), unwrapSome<number>(second[1]));
    return [saturatingAdd(first[0], second[0]), upper];
  }
  next(): Option<T> {
    if (this.first !== null) {
      const value = this.first.next();
      if (isPresent(value)) return value;
      const ended = this.first;
      this.first = null;
      ended.drop();
    }
    return this.second === null ? null : this.second.next();
  }
  override nextBack(): Option<T> {
    if (this.second !== null) {
      const value = pullBack(this.second);
      if (isPresent(value)) return value;
      const ended = this.second;
      this.second = null;
      ended.drop();
    }
    return this.first === null ? null : pullBack(this.first);
  }
  override len(): number {
    return (this.first?.len() ?? 0) + (this.second?.len() ?? 0);
  }
  override discard(value: T): undefined {
    return (this.first ?? this.second)?.discard(value);
  }
  override drop(): undefined {
    this.first?.drop();
    this.second?.drop();
    return undefined;
  }
}

export class TakeIter<T> extends Iter<T> {
  backAligned = false;
  constructor(readonly source: Iter<T>, public remaining: number) {
    super();
  }
  override sizeHint(): [number, Option<number>] {
    if (this.remaining <= 0) return [0, some(0)];
    const [lower, upper] = this.source.sizeHint();
    const capped = upper !== null && unwrapSome<number>(upper) < this.remaining ? upper : some(this.remaining);
    return [Math.min(lower, this.remaining), capped];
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
  skipped = false;
  constructor(
    readonly source: Iter<T>,
    readonly amount: number,
    readonly dropItem?: (value: T) => void,
  ) {
    super();
  }
  override sizeHint(): [number, Option<number>] {
    const skipping = this.skipped ? 0 : this.amount;
    const [lower, upper] = this.source.sizeHint();
    return [
      Math.max(lower - skipping, 0),
      upper === null ? null : some(Math.max(unwrapSome<number>(upper) - skipping, 0)),
    ];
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
    if (this.len() === 0) return null;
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
  done = false;
  constructor(
    readonly source: Iter<T>,
    readonly predicate: (value: T) => boolean,
    readonly dropItem?: (value: T) => void,
  ) {
    super();
  }
  override sizeHint(): [number, Option<number>] {
    return this.done ? [0, some(0)] : [0, this.source.sizeHint()[1]];
  }
  next(): Option<T> {
    if (this.done) return null;
    const value = this.source.next();
    if (!isPresent(value)) {
      this.done = true;
      return null;
    }
    if (!lend(unwrapSome(value), (held) => this.discard(held), this.predicate)) {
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
  skipping = true;
  constructor(
    readonly source: Iter<T>,
    readonly predicate: (value: T) => boolean,
    readonly dropItem?: (value: T) => void,
  ) {
    super();
  }
  override sizeHint(): [number, Option<number>] {
    return [0, this.source.sizeHint()[1]];
  }
  next(): Option<T> {
    while (true) {
      const value = this.source.next();
      if (!isPresent(value)) return null;
      if (!this.skipping || !lend(unwrapSome(value), (held) => this.discard(held), this.predicate)) {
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
    readonly source: Iter<T>,
    readonly mapper: (value: T) => Option<U>,
  ) {
    super();
  }
  override sizeHint(): [number, Option<number>] {
    return [0, this.source.sizeHint()[1]];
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
  first = true;
  constructor(
    readonly source: Iter<T>,
    readonly step: number,
    readonly dropItem?: (value: T) => void,
  ) {
    super();
  }
  /** What is left, counted as Rust's `step_by` counts it: the first item, then one in each step. */
  override sizeHint(): [number, Option<number>] {
    const count = (length: number) =>
      this.first ? (length === 0 ? 0 : 1 + Math.floor((length - 1) / this.step)) : Math.floor(length / this.step);
    const [lower, upper] = this.source.sizeHint();
    return [count(lower), upper === null ? null : some(count(unwrapSome<number>(upper)))];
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
  constructor(readonly source: Iter<T> & DoubleEndedIter<T>) {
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

/**
 * What `flatten` and `flat_map` share, as Rust's `FlattenCompat`: a source that is fused, each
 * of its items made an iterator by `into`, and the inner iterators at the front and the back,
 * each dropped once it ends.
 */
export class Flattening<S, T> extends Iter<T> {
  front: Iter<T> | null = null;
  back: Iter<T> | null = null;
  constructor(
    public source: Iter<S> | null,
    /** Whether the source is dropped once it ends, as `Fuse` drops one that is not `FusedIterator`. */
    readonly end: FuseEnd,
    readonly into: (value: S) => Iterable<T>,
    readonly dropInner?: (value: T) => void,
    /** The length of every array the source gives, when it gives arrays of one length. */
    readonly fixedSize?: number,
  ) {
    super();
  }
  /** The source's next item, through its fuse. */
  private pull(back: boolean): Option<S> {
    if (this.source === null) return null;
    const value = back ? pullBack(this.source) : this.source.next();
    if (isPresent(value) || this.end === "keeps") return value;
    const ended = this.source;
    this.source = null;
    ended.drop();
    return value;
  }
  /** The next item of the inner iterator at the front or the back, from its front or its back; it is dropped once it ends. */
  private inner(slot: "front" | "back", fromBack: boolean): Option<T> {
    const iterator = this[slot];
    if (iterator === null) return null;
    const value = fromBack ? pullBack(iterator) : iterator.next();
    if (isPresent(value)) return value;
    this[slot] = null;
    iterator.drop();
    return value;
  }
  /**
   * What the inner iterators hold, and, where every item the source gives is an array of one
   * length, what the source's items will hold (`FlattenCompat::size_hint`).
   */
  override sizeHint(): [number, Option<number>] {
    const [frontLower, frontUpper] = this.front?.sizeHint() ?? [0, some(0)];
    const [backLower, backUpper] = this.back?.sizeHint() ?? [0, some(0)];
    const lower = saturatingAdd(frontLower, backLower);
    const inner = frontUpper === null || backUpper === null
      ? null
      : checkedAdd(unwrapSome<number>(frontUpper), unwrapSome<number>(backUpper));
    const [sourceLower, sourceUpper] = this.source?.sizeHint() ?? [0, some(0)];
    if (this.fixedSize !== undefined) {
      const fixed = this.fixedSize;
      const upper = inner === null || sourceUpper === null
        ? null
        : checkedAdd(unwrapSome<number>(inner), fixed * unwrapSome<number>(sourceUpper));
      return [saturatingAdd(Math.min(sourceLower * fixed, USIZE_MAX), lower), upper];
    }
    const sourceEmpty = sourceLower === 0 && sourceUpper !== null && unwrapSome<number>(sourceUpper) === 0;
    return [lower, sourceEmpty ? inner : null];
  }
  next(): Option<T> {
    while (true) {
      const value = this.inner("front", false);
      if (isPresent(value)) return value;
      const next = this.pull(false);
      if (!isPresent(next)) return this.inner("back", false);
      this.front = from(this.into(unwrapSome(next)), this.dropInner);
    }
  }
  override nextBack(): Option<T> {
    while (true) {
      const value = this.inner("back", true);
      if (isPresent(value)) return value;
      const next = this.pull(true);
      if (!isPresent(next)) return this.inner("front", true);
      this.back = from(this.into(unwrapSome(next)), this.dropInner);
    }
  }
  override drop(): undefined {
    this.source?.drop();
    this.front?.drop();
    this.back?.drop();
    return undefined;
  }
}

/** `flatten`: each item made an iterator by `into`, the identity where it already is one. */
export class FlattenIter<S, T> extends Flattening<S, T> {}

/**
 * `flat_map`: `flatten` of the program's closure mapped over the source, as Rust's is, and what
 * the closure gives made an iterator by `into`.
 */
export class FlatMapIter<T, V, U> extends Flattening<V, U> {
  declare source: MapIter<T, V> | null;
  constructor(
    source: MapIter<T, V> | null,
    end: FuseEnd,
    into: (value: V) => Iterable<U>,
    dropInner?: (value: U) => void,
    fixedSize?: number,
  ) {
    super(source, end, into, dropInner, fixedSize);
  }
}

export class ScanIter<T, S, U> extends Iter<U> {
  readonly state: Ref<S>;
  constructor(
    readonly source: Iter<T>,
    state: S,
    readonly mapper: (state: Ref<S>, value: T) => Option<U>,
  ) {
    super();
    this.state = cell(state);
  }
  override sizeHint(): [number, Option<number>] {
    return [0, this.source.sizeHint()[1]];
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
    readonly source: Iter<T>,
    readonly inspector: (value: T) => void,
  ) {
    super();
  }
  next(): Option<T> {
    const value = this.source.next();
    if (isPresent(value)) lend(unwrapSome(value), (held) => this.discard(held), this.inspector);
    return value;
  }
  override nextBack(): Option<T> {
    const value = pullBack(this.source);
    if (isPresent(value)) lend(unwrapSome(value), (held) => this.discard(held), this.inspector);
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

/**
 * What `fuse` does once its iterator ends: an iterator Rust knows to be fused it keeps and asks
 * again, any other it drops then.
 */
export type FuseEnd = "drops" | "keeps";

export class FuseIter<T> extends Iter<T> {
  constructor(
    public source: Iter<T> | null,
    readonly end: FuseEnd,
  ) {
    super();
  }
  private ended(value: Option<T>): Option<T> {
    if (isPresent(value) || this.end === "keeps" || this.source === null) return value;
    const ended = this.source;
    this.source = null;
    ended.drop();
    return value;
  }
  next(): Option<T> {
    return this.source === null ? null : this.ended(this.source.next());
  }
  override nextBack(): Option<T> {
    return this.source === null ? null : this.ended(pullBack(this.source));
  }
  override sizeHint(): [number, Option<number>] {
    return this.source === null ? [0, some(0)] : this.source.sizeHint();
  }
  override len(): number {
    return this.source === null ? 0 : this.source.len();
  }
  override discard(value: T): undefined {
    return this.source?.discard(value);
  }
  override drop(): undefined {
    return this.source?.drop();
  }
}

/**
 * Rust's `Cycle`: a clone of the iterator as it was made, and a clone of that run again each
 * time the one it runs ends.
 */
export class CycleIter<T> extends Iter<T> {
  constructor(
    readonly original: Iter<T>,
    public running: Iter<T>,
    /** The record of `Clone` of the iterator's type. */
    readonly cloneIterator: Clone<Iter<T>>,
  ) {
    super();
  }
  override sizeHint(): [number, Option<number>] {
    const [lower, upper] = this.original.sizeHint();
    if (lower !== 0) return [USIZE_MAX, null];
    return upper !== null && unwrapSome<number>(upper) === 0 ? [0, some(0)] : [0, null];
  }
  next(): Option<T> {
    const value = this.running.next();
    if (isPresent(value)) return value;
    const ended = this.running;
    this.running = this.cloneIterator.clone(this.original);
    ended.drop();
    return this.running.next();
  }
  override discard(value: T): undefined {
    return this.running.discard(value);
  }
  override drop(): undefined {
    this.original.drop();
    return this.running.drop();
  }
}

export class Peekable<T> extends Iter<T> {
  cached: Option<T> = null;
  hasCached = false;
  constructor(
    readonly source: Iter<T>,
    readonly dropItem?: (value: T) => void,
  ) {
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
  /** The next item when it satisfies `predicate`, which is put back otherwise. The item is taken out to be tested, as Rust does, so a panic of the test drops it. */
  nextIf(predicate: (value: T) => boolean): Option<T> {
    const value = this.next();
    if (isPresent(value) && lend(unwrapSome(value), (held) => this.discard(held), predicate)) return value;
    this.cached = value;
    this.hasCached = true;
    return null;
  }
  nextIfEq(expected: T, eq: PartialEq<T>): Option<T> {
    return this.nextIf((value) => eq.eq(value, expected));
  }
  /** As Rust's: an end it peeked at ends it from the back too. */
  override nextBack(): Option<T> {
    if (this.hasCached && !isPresent(this.cached)) return null;
    const value = pullBack(this.source);
    return isPresent(value) ? value : this.next();
  }
  override sizeHint(): [number, Option<number>] {
    if (this.hasCached && !isPresent(this.cached)) return [0, some(0)];
    const [minimum, maximum] = this.source.sizeHint();
    const cached = this.hasCached ? 1 : 0;
    return [
      saturatingAdd(minimum, cached),
      maximum === null ? null : checkedAdd(unwrapSome<number>(maximum), cached),
    ];
  }
  override len(): number {
    return this.source.len() +
      (this.hasCached && isPresent(this.cached) ? 1 : 0);
  }
  override discard(value: T): undefined {
    if (this.dropItem === undefined) return this.source.discard(value);
    this.dropItem(value);
    return undefined;
  }
  override drop(): undefined {
    this.source.drop();
    const cached = this.cached;
    this.cached = null;
    this.hasCached = false;
    if (isPresent(cached)) this.discard(unwrapSome(cached));
    return undefined;
  }
}
