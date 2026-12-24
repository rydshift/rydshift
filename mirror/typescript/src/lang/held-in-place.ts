import type { LazyCell, OnceCell } from "../cell/once.ts";
import type { Range, RangeFrom, RangeInclusive, RangeTo, RangeToInclusive } from "../ops/range-types.ts";
import { RangeFromImpl, RangeImpl, RangeInclusiveImpl, RangeToImpl, RangeToInclusiveImpl } from "../ops/range.ts";
import type { Rc, Weak } from "../rc/rc.ts";
import { checked, length, set, type Slice } from "../vec/indexing.ts";

/**
 * Turns each element of `values` into what `mapping` makes of it, in place: a value of the
 * program's into the function generic code takes for it, or back, which the array holds whatever
 * its element type says.
 */
export function mapInPlace<T>(values: T[], mapping: (value: T) => unknown): undefined {
  for (let index = 0; index < values.length; index += 1) {
    const value = values[index];
    if (value !== undefined) Reflect.set(values, index, mapping(value));
  }
}

/**
 * Turns the value an `Rc` or an `Arc` shares into what `mapping` makes of it, in place: every
 * pointer to the allocation reads what it holds now.
 */
export function mapShared<T>(shared: Rc<T>, mapping: (value: T) => unknown): undefined {
  Reflect.set(shared.allocation, "value", mapping(shared.allocation.value));
}

/** Turns the value a `Weak` points to, where its allocation still holds one, in place. */
export function mapWeak<T>(weak: Weak<T>, mapping: (value: T) => unknown): undefined {
  if (weak.allocation !== null) Reflect.set(weak.allocation, "value", mapping(weak.allocation.value));
}

/** Turns the value a cell or a lock holds into what `mapping` makes of it, in place. */
export function mapHeld<T>(holder: { value: T }, mapping: (value: T) => unknown): undefined {
  Reflect.set(holder, "value", mapping(holder.value));
}

/** Turns the value `Reverse`, `AssertUnwindSafe` or a `Cow` holds as its `0`, in place. */
export function mapFirst<T>(holder: { 0: T }, mapping: (value: T) => unknown): undefined {
  Reflect.set(holder, 0, mapping(holder[0]));
}

/**
 * Turns each end a range holds in place: both of a `Range` and a `RangeInclusive`, the start of a
 * `RangeFrom`, and the end of a `RangeTo` and a `RangeToInclusive`.
 */
export function mapRangeEnds<T>(
  range: Range<T> | RangeInclusive<T> | RangeFrom<T> | RangeTo<T> | RangeToInclusive<T>,
  mapping: (value: T) => unknown,
): undefined {
  if (range instanceof RangeInclusiveImpl) {
    range.turnEnds(mapping);
  } else if (range instanceof RangeFromImpl) {
    Reflect.set(range, "start", mapping(range.start));
  } else if (range instanceof RangeToImpl || range instanceof RangeToInclusiveImpl) {
    Reflect.set(range, "end", mapping(range.end));
  } else if (range instanceof RangeImpl) {
    Reflect.set(range, "start", mapping(range.start));
    Reflect.set(range, "end", mapping(range.end));
  } else {
    throw new TypeError("a range of no kind the runtime makes");
  }
}

/**
 * Turns what an io `Cursor`, `Take` or `BufReader` holds, in place: each reaches it by the bound
 * the call hands, which reads it as any value handed alone.
 */
export function mapInner<T>(holder: { inner: T }, mapping: (value: T) => unknown): undefined {
  Reflect.set(holder, "inner", mapping(holder.inner));
}

/** Turns the reader an io `Chain` reads first, in place. */
export function mapChainFirst<T>(chain: { first: T }, mapping: (value: T) => unknown): undefined {
  Reflect.set(chain, "first", mapping(chain.first));
}

/** Turns the reader an io `Chain` reads second, in place. */
export function mapChainSecond<T>(chain: { second: T }, mapping: (value: T) => unknown): undefined {
  Reflect.set(chain, "second", mapping(chain.second));
}

/** Turns the value a once cell holds, where it holds one, in place. */
export function mapOnce<T>(cell: OnceCell<T>, mapping: (value: T) => unknown): undefined {
  if (cell.slot.full) Reflect.set(cell.slot, "value", mapping(cell.slot.value));
}

/** Turns the value a lazy cell made, where it made one, in place; what makes it is called as it is. */
export function mapLazy<T>(cell: LazyCell<T>, mapping: (value: T) => unknown): undefined {
  if (cell.state.tag === "init") Reflect.set(cell.state, "value", mapping(cell.state.value));
}

/** Turns each element of the slice `values` into what `mapping` makes of it, in place. */
export function mapSliceInPlace<T>(values: Slice<T>, mapping: (value: T) => unknown): undefined {
  const written: Slice<unknown> = values;
  for (let index = 0; index < length(values); index += 1) set(written, index, mapping(checked(values, index)));
}
