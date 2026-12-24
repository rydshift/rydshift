// A deque's `Iter` and `IterMut`, as Rust's: two iterators of the slices of the ring, the one before
// its end and the one from its start, which `next` swaps once the first runs out and `next_back`
// once the second does. A fold steps through both without swapping. Only its `Debug` sees where
// the one gives way to the other.
import { debugTuple, fieldDebugTuple, finishDebugTuple } from "../../fmt/builders.ts";
import type { FmtResult, Formatter } from "../../fmt/fmt.ts";
import { listOf } from "../../iter/debug.ts";
import { ArrayIter, type ControlFlow, type Iter, proceed } from "../../iter/iter.ts";
import type { Debug } from "../../lang/traits.ts";
import type { Option } from "../../option/option.ts";
import { deref, type Ref } from "../../lang/ref.ts";

/** Rust's name of the iterator. */
export type Lending = "Iter" | "IterMut";

export class DequeIter<T> extends ArrayIter<T> {
  /**
   * Where the first iterator ends and the second begins among what is left; a swap from the
   * front moves it to the back, and one from the back to the front.
   */
  private split: number;

  constructor(values: readonly T[], split: number, readonly lending: Lending) {
    super(values);
    this.split = split;
  }

  override remade(values: readonly T[]): ArrayIter<T> {
    return new DequeIter(values, this.boundary() - this.front, this.lending);
  }

  override mapped<U>(each: (value: T) => U): ArrayIter<U> {
    return new DequeIter(this.asSlice().map(each), this.boundary() - this.front, this.lending);
  }

  /** The split, within what is left: a fold may have stepped past it from either end. */
  private boundary(): number {
    return Math.min(Math.max(this.split, this.front), this.back);
  }

  override next(): Option<T> {
    if (this.boundary() === this.front) this.split = this.back;
    return super.next();
  }

  override nextBack(): Option<T> {
    if (this.boundary() === this.back) this.split = this.front;
    return super.nextBack();
  }

  override advanceBy(count: number, dropItem?: (value: T) => void): number {
    const first = this.boundary() - this.front;
    if (count <= first) return super.advanceBy(count, dropItem);
    super.advanceBy(first, dropItem);
    this.split = this.back;
    return super.advanceBy(count - first, dropItem);
  }

  override advanceBackBy(count: number, dropItem?: (value: T) => void): number {
    const second = this.back - this.boundary();
    if (count <= second) return super.advanceBackBy(count, dropItem);
    super.advanceBackBy(second, dropItem);
    this.split = this.front;
    return super.advanceBackBy(count - second, dropItem);
  }

  override tryFold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> {
    let accumulated = initial;
    while (this.front < this.back) {
      const entry = this.values[this.front];
      this.front += 1;
      if (entry === undefined) continue;
      const flow = folder(accumulated, entry.value);
      if (flow.tag === "Break") return flow;
      accumulated = flow[0];
    }
    return proceed(accumulated);
  }

  override tryRfold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> {
    let accumulated = initial;
    while (this.front < this.back) {
      this.back -= 1;
      const entry = this.values[this.back];
      if (entry === undefined) continue;
      const flow = folder(accumulated, entry.value);
      if (flow.tag === "Break") return flow;
      accumulated = flow[0];
    }
    return proceed(accumulated);
  }

  /** `Iter(first, second)`: what each of the two iterators has left. */
  debug(item: Debug<T>, formatter: Formatter): FmtResult {
    const split = this.boundary();
    const part = (start: number, end: number) => this.values.slice(start, end).map((entry) => entry.value);
    const tuple = fieldDebugTuple(debugTuple(formatter, this.lending), part(this.front, split), listOf(item));
    return finishDebugTuple(fieldDebugTuple(tuple, part(split, this.back), listOf(item)));
  }
}

/** `Debug` of a deque's `IterMut`, whose items are its elements' places or the objects they are. */
export function debugDequeIterMut<T>(item: Debug<T>): Debug<Iter<T | Ref<T>>> {
  return debugDequeIter({ fmt: (value: T | Ref<T>, formatter) => item.fmt(deref(value), formatter) });
}

/** `Debug` of a deque's `Iter` and `IterMut`. */
export function debugDequeIter<T>(item: Debug<T>): Debug<Iter<T>> {
  return {
    fmt: (iterator, formatter) => {
      if (iterator instanceof DequeIter) return iterator.debug(item, formatter);
      throw new Error("rydshift: the `Debug` of a deque's iterator that no deque made");
    },
  };
}
