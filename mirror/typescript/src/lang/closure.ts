import type { Clone } from "./traits.ts";
import type { Iter } from "../iter/iter.ts";
import { map } from "../iter/adapters.ts";
import type { Rc, Weak } from "../rc/rc.ts";
import { isRef, ref } from "./ref.ts";
import type { LazyCell, OnceCell } from "../cell/once.ts";
import { bufferOf, made as madeIn } from "../vec/capacity.ts";
import { checked, length, set, type Slice } from "../vec/indexing.ts";
import type { Range, RangeFrom, RangeInclusive, RangeTo, RangeToInclusive } from "../ops/index.ts";
import { RangeFromImpl, RangeImpl, RangeInclusiveImpl, RangeToImpl, RangeToInclusiveImpl } from "../ops/range.ts";

/** What each closure that owns captured values drops when it is dropped. */
const owned = new WeakMap<object, () => void>();

/**
 * `call`, a closure that owns the values it captured by move, which `drop` drops. The owner of
 * the closure drops them through it, once.
 */
export function owning<F extends object>(call: F, drop: () => void): F {
  owned.set(call, drop);
  return call;
}

/** Drops what a callable owns. A function, or a closure that owns nothing, has nothing. */
export function drop(call: unknown): undefined {
  if (typeof call !== "function") return undefined;
  const drop = owned.get(call);
  if (drop === undefined) return undefined;
  owned.delete(call);
  drop();
  return undefined;
}

/** Whether `call` is a closure that owns values it captured by move. */
export function owns(call: object): boolean {
  return owned.has(call);
}

/** Where a closure that holds values a clone copies keeps the function that makes it again. */
export const REMAKE: unique symbol = Symbol("rydshift.closure.remake");

/**
 * The glue of a `T`, which is only ever handed the value it was handed beside: a method's
 * parameters are bivariant, so the glue of any `T` handed as one fits.
 */
export type Glue<T> = { drop(value: T): void }["drop"];

/** A closure that holds values a clone copies, with the function that makes it again from clones of them. */
export type Remade<F> = F & { readonly [REMAKE]: () => Remade<F> };

/** `call`, a closure that holds values a clone copies, which `remake` makes again from clones of them. */
export function remade<F extends object>(call: F, remake: () => Remade<F>): Remade<F> {
  return Object.assign(call, { [REMAKE]: remake });
}

/** Whether `call` is a closure that holds values a clone copies. */
function isRemade<F extends object>(call: F): call is Remade<F> {
  return REMAKE in call;
}

/** A clone of `call`: made again where it holds values a clone copies, and itself otherwise. */
export function cloned<F extends object>(call: F): F {
  return isRemade(call) ? call[REMAKE]() : call;
}

/**
 * What `wrap` makes of `inner`: a function that calls it with integers converted between how the
 * runtime holds them and how the crate does. A drop of it drops what `inner` owns, and a clone
 * of it is what `wrap` makes of a clone of `inner`, where a clone makes `inner` again.
 */
export function crossed<F extends object, G extends object>(inner: F, wrap: (call: F) => G): G {
  const wrapper = wrap(inner);
  if (owned.has(inner)) owned.set(wrapper, () => { drop(inner); });
  if (isRemade(inner)) Object.assign(wrapper, { [REMAKE]: () => crossed(inner[REMAKE](), wrap) });
  return wrapper;
}

/** The record of `Clone` of a closure that holds values a clone copies. */
export function cloneRemade<F>(): Clone<Remade<F>> {
  return { clone: (call) => call[REMAKE]() };
}

/** The record of `Clone` of what holds nothing a clone copies: a function, a closure that only borrows, or one the runtime made. */
export function cloneShared<F>(): Clone<F> {
  return { clone: (call) => call };
}

/**
 * A vector or an array moved into generic code that takes its elements as functions: each element
 * as the function `callable` makes of it, in a buffer of the same room.
 */
export function callablesOf<T, U>(values: T[], callable: (value: T) => U): U[] {
  const buffer = bufferOf(values);
  const mapped = values.map(callable);
  return buffer === undefined ? mapped : madeIn(mapped, buffer.layout, buffer.cap);
}

/** The value of the program's each function made of one holds, by the function. */
const callables = new WeakMap<object, unknown>();

/**
 * `made`, the function generic code takes for `held`, a value of the program's that implements a
 * function trait: what generic code gives back of it is `held` again.
 */
export function callable<F extends object>(made: F, held: unknown, drop?: () => void): F {
  callables.set(made, held);
  if (drop !== undefined) drops.set(made, drop);
  return made;
}

/** What drops the value of the program's each function made of one holds, where it has glue. */
const drops = new WeakMap<object, () => void>();

/** What `value`, which generic code gives back, is: the value of the program's a function made of one holds, or itself. */
export function heldBy(value: unknown): unknown {
  return typeof value === "function" && callables.has(value) ? callables.get(value) : value;
}

/**
 * `record`, of another trait of a value of the program's that generic code takes as a function:
 * each member reads the value the function made of it holds, through a borrow too, and each
 * member named in `remaking`, which makes a value of that type, gives back the function `remake`
 * makes of what it made.
 */
export function heldRecord<R extends object>(record: R, remake: (value: unknown) => unknown, remaking: readonly string[]): R {
  const held = (value: unknown): unknown => {
    // A tuple that holds one is read as the tuple of what each holds.
    if (Array.isArray(value)) return value.map(held);
    if (typeof value !== "object" || value === null || !isRef(value)) return heldBy(value);
    return ref(() => heldBy(value.v), (written: unknown) => {
      Reflect.set(value, "v", remake(written));
    });
  };
  return new Proxy(record, {
    get(target, key, receiver) {
      const member: unknown = Reflect.get(target, key, receiver);
      if (typeof member === "object" && member !== null) return heldRecord(member, remake, remaking);
      if (typeof member !== "function") return member;
      return (...handed: unknown[]) => {
        const made: unknown = Reflect.apply(member, target, handed.map(held));
        return typeof key === "string" && remaking.includes(key) ? remake(made) : made;
      };
    },
  });
}

/** A `Poll` or a `Bound` holding what `mapping` makes of what `value` holds, where it holds one. */
export function variantOf<T>(
  value: { readonly tag: string } | { readonly tag: string; readonly 0: T },
  mapping: (held: T) => unknown,
): object {
  if (!(0 in value)) return value;
  return { tag: value.tag, 0: mapping(value[0]) };
}

/** `iterator`, each item it yields made what `mapping` makes of it as it is stepped. */
export function itemsOf<T>(iterator: Iter<T>, mapping: (value: T) => unknown): Iter<unknown> {
  return map(iterator, mapping);
}

/** The functions made of a value of the program's whose value a call by `FnOnce` took. */
const taken = new WeakSet<object>();

/** What a call by `FnOnce` of `made`, a function made of a value of the program's, takes: the value, which it holds no more. */
export function takenBy<T>(made: object, held: T): T {
  callables.delete(made);
  drops.delete(made);
  taken.add(made);
  return held;
}

/**
 * The glue of a value of the program's, for generic code that takes it as a function: what a
 * function made of one holds is dropped as itself, one a call by `FnOnce` took is not dropped
 * again, and a value generic code made itself is dropped as it is.
 */
export function heldGlue<T>(glue: (value: T) => void): (value: T) => void {
  return (value) => {
    if (typeof value === "function") {
      if (taken.has(value)) return;
      const drop = drops.get(value);
      if (drop !== undefined) {
        drops.delete(value);
        drop();
        return;
      }
      if (callables.has(value)) return;
    }
    glue(value);
  };
}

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
