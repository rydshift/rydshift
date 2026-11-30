// A deque drain, as Rust's: while it lives the deque holds only what is before the drained
// elements; it reads the elements where they are, and its drop drops those it did not give, then
// joins what was before them and after them by moving the shorter part. Forgetting it leaves only
// the prefix, as Rust's leaking drain does. Zero-sized elements, which the deque holds in order,
// are set aside while it lives.
import { type DoubleEndedIter, Iter } from "../../iter/iter.ts";
import { unwinding } from "../../lang/panic.ts";
import type { Option } from "../../option/option.ts";
import { some } from "../../option/option.ts";
import type { RangeBounds } from "../../ops/range.ts";
import { sliceRange } from "../../slice/range.ts";
import { stdAt } from "../../lang/std-site.ts";
import { VEC_DEQUE_DRAIN_RANGE } from "../../lang/std-locations.ts";
import { dropEach, hasElement } from "../../vec/element.ts";
import { element, held, slot, type VecDeque, wrapCopy, zeroSized } from "./vec-deque.ts";

export class DequeDrain<T> extends Iter<T> implements DoubleEndedIter<T> {
  readonly start: number;
  readonly drainLength: number;
  readonly tailLength: number;
  index: number;
  remaining: number;
  /** The zero-sized elements drained, and those after them. */
  readonly zeroDrained: T[] = [];
  readonly zeroTail: T[] = [];

  constructor(readonly deque: VecDeque<T>, start: number, end: number, readonly dropValue?: (value: T) => void) {
    super();
    const original = deque.len;
    this.start = start;
    this.drainLength = end - start;
    this.tailLength = original - end;
    this.index = start;
    this.remaining = end - start;
    if (zeroSized(deque)) {
      for (let index = start; index < end; index += 1) this.zeroDrained.push(element(deque, index));
      for (let index = end; index < original; index += 1) this.zeroTail.push(element(deque, index));
      deque.ring.length = start;
    }
    deque.len = start;
  }

  /** The element `position` of the deque as it was, taken out of its slot. */
  taken(position: number): T {
    if (zeroSized(this.deque)) {
      const offset = position - this.start;
      const value = this.zeroDrained[offset];
      if (hasElement(this.zeroDrained, offset, value)) return value;
      throw new Error("rydshift: a deque's element is missing");
    }
    const ringPosition = slot(this.deque, position);
    const value = held(this.deque, ringPosition);
    delete this.deque.ring[ringPosition];
    return value;
  }

  next(): Option<T> {
    if (this.remaining === 0) return null;
    const value = this.taken(this.index);
    this.index += 1;
    this.remaining -= 1;
    return some(value);
  }

  override nextBack(): Option<T> {
    if (this.remaining === 0) return null;
    this.remaining -= 1;
    return some(this.taken(this.index + this.remaining));
  }

  override sizeHint(): [number, Option<number>] {
    return [this.remaining, some(this.remaining)];
  }

  override len(): number {
    return this.remaining;
  }

  override get trustedLen(): boolean {
    return true;
  }

  override drop(): undefined {
    try {
      const dropValue = this.dropValue;
      if (dropValue !== undefined) {
        const left: T[] = [];
        while (this.remaining > 0) {
          left.push(this.taken(this.index));
          this.index += 1;
          this.remaining -= 1;
        }
        dropEach(left, dropValue);
      }
    } catch (error) {
      unwinding(error, () => this.joined());
      throw error;
    }
    return this.joined();
  }

  /** Rust's `join_head_and_tail_wrapping`: the part before the drained elements moved up to what
   * follows them, or that part moved down to it, whichever is shorter. */
  joined(): undefined {
    const deque = this.deque;
    const headLength = deque.len;
    const newLength = headLength + this.tailLength;
    if (zeroSized(deque)) {
      deque.ring.push(...this.zeroTail);
      deque.len = newLength;
      return undefined;
    }
    if (headLength !== 0 && this.tailLength !== 0) {
      if (headLength < this.tailLength) {
        wrapCopy(deque, deque.head, slot(deque, this.drainLength), headLength);
      } else {
        wrapCopy(deque, slot(deque, headLength + this.drainLength), slot(deque, headLength), this.tailLength);
      }
    }
    if (newLength === 0) deque.head = 0;
    else if (headLength < this.tailLength) deque.head = slot(deque, this.drainLength);
    deque.len = newLength;
    return undefined;
  }
}

/** `drain`: the named elements, whose iterator drops what it does not give, then joins what is
 * before them and after them as Rust's does. */
export function drain<T>(self: VecDeque<T>, bounds: RangeBounds<number>, dropValue?: (value: T) => void): DequeDrain<T> {
  const [start, end] = sliceRange(bounds, self.len, stdAt(VEC_DEQUE_DRAIN_RANGE));
  return new DequeDrain(self, start, end, dropValue);
}
