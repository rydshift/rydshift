import type { Clone } from "./traits.ts";
import { ArrayIter, Iter } from "../iter/iter.ts";
import { map } from "../iter/adapters.ts";
import { type Future, holdUnpolled } from "../future/future.ts";
import type { Rc, Weak } from "../rc/rc.ts";
import { isRef, ref, type Ref } from "./ref.ts";
import type { LazyCell, OnceCell } from "../cell/once.ts";
import { bufferOf, made as madeIn } from "../vec/capacity.ts";
import { checked, length, set, type Slice } from "../vec/indexing.ts";
import type { Range, RangeFrom, RangeInclusive, RangeTo, RangeToInclusive } from "../ops/range-types.ts";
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

/**
 * `call`, an async closure that owns the values it captured by move, which its future may borrow.
 * A call that consumes the closure drops it while the future it gave is not yet polled, and the
 * values are that future's from then on; every other drop of the closure is after its futures'.
 */
export function owningAsync<Arguments extends unknown[], Output>(
  call: (...values: Arguments) => Future<Output>,
  drop: () => void,
): (...values: Arguments) => Future<Output> {
  let made: Future<Output> | undefined;
  return owning(
    (...values: Arguments) => (made = call(...values)),
    () => {
      if (made === undefined || !holdUnpolled(made, drop)) drop();
    },
  );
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

/**
 * `borrow`, a `&mut` of a function, as the function generic code takes for it: each call is of the
 * function its place holds then, and what generic code gives back of it is `borrow` again.
 */
export function borrowed<F>(borrow: F | Ref<F>): F;
export function borrowed(borrow: unknown): unknown {
  return callable((...handed: unknown[]): unknown => Reflect.apply(reached(borrow), undefined, handed), borrow);
}

/** The function `borrow` reaches, through however many borrows. */
function reached(borrow: unknown): (...handed: unknown[]) => unknown {
  let value = borrow;
  while (isRef(value)) value = value.v;
  if (!isFunction(value)) throw new TypeError("rydshift: a borrow of a function reaches no function");
  return value;
}

function isFunction(value: unknown): value is (...handed: unknown[]) => unknown {
  return typeof value === "function";
}

/** What drops the value of the program's each function made of one holds, where it has glue. */
const drops = new WeakMap<object, () => void>();

/** What `value`, which generic code gives back, is: the value of the program's a function made of one holds, or itself. */
export function heldBy(value: unknown): unknown {
  return typeof value === "function" && callables.has(value) ? callables.get(value) : value;
}

/**
 * Where in what a member of a record gives the values of the program's type are, each of which
 * generic code holds as the function made of it: the value itself, what an `Option`'s `Some`
 * holds, what a `ControlFlow` goes on with, what a `Result`'s `Ok` and `Err` hold, each element of
 * an array, each item of an iterator or an iterable generic code hands, or each part of a tuple,
 * `null` for a part that holds none.
 */
export type HeldShape =
  | "held"
  | { readonly some: HeldShape }
  | { readonly continued: HeldShape }
  | { readonly items: HeldShape }
  | { readonly result: readonly [HeldShape | null, HeldShape | null] }
  | { readonly each: HeldShape }
  | { readonly parts: readonly (HeldShape | null)[] };

/** `made`, of `shape`, with each value of the program's type the function `remake` makes of it. */
function remadeAs(made: unknown, shape: HeldShape, remake: (value: unknown) => unknown): unknown {
  if (shape === "held") return remake(made);
  if ("items" in shape) return made;
  if ("some" in shape) return made === null || made === undefined ? made : remadeAs(made, shape.some, remake);
  if ("each" in shape) return Array.isArray(made) ? made.map((part: unknown) => remadeAs(part, shape.each, remake)) : made;
  if ("parts" in shape) {
    if (!Array.isArray(made)) return made;
    return made.map((part: unknown, index: number) => {
      const partShape = shape.parts[index];
      return partShape === null || partShape === undefined ? part : remadeAs(part, partShape, remake);
    });
  }
  if (typeof made !== "object" || made === null) return made;
  if ("continued" in shape) {
    return Reflect.get(made, "tag") === "Continue" ? { tag: "Continue", "0": remadeAs(Reflect.get(made, "0"), shape.continued, remake) } : made;
  }
  const [okShape, errShape] = shape.result;
  const ok: unknown = Reflect.get(made, "ok");
  if (ok === true && okShape !== null) return { ok: true, value: remadeAs(Reflect.get(made, "value"), okShape, remake) };
  if (ok === false && errShape !== null) return { ok: false, error: remadeAs(Reflect.get(made, "error"), errShape, remake) };
  return made;
}

/**
 * How a closure generic code hands a member crosses: each argument the impl calls it with made
 * functions where its shape says, and what it gives read back where `result` says.
 */
export interface CalledShape {
  readonly params: readonly (HeldShape | null)[];
  readonly result: HeldShape | null;
}

/** `value`, of `shape`, with each function generic code holds the value it was made of. */
function ownedAs(value: unknown, shape: HeldShape): unknown {
  if (shape === "held") return heldBy(value);
  // An iterable is read item by item as the impl steps it.
  if ("items" in shape) {
    if (Array.isArray(value)) return value.map((item: unknown) => ownedAs(item, shape.items));
    return value instanceof Iter ? map(value, (item: unknown) => ownedAs(item, shape.items)) : value;
  }
  if ("some" in shape) return value === null || value === undefined ? value : ownedAs(value, shape.some);
  if ("each" in shape) return Array.isArray(value) ? value.map((part: unknown) => ownedAs(part, shape.each)) : value;
  if ("parts" in shape) {
    if (!Array.isArray(value)) return value;
    return value.map((part: unknown, index: number) => {
      const partShape = shape.parts[index];
      return partShape === null || partShape === undefined ? part : ownedAs(part, partShape);
    });
  }
  if (typeof value !== "object" || value === null) return value;
  if ("continued" in shape) {
    return Reflect.get(value, "tag") === "Continue" ? { tag: "Continue", "0": ownedAs(Reflect.get(value, "0"), shape.continued) } : value;
  }
  const [okShape, errShape] = shape.result;
  const ok: unknown = Reflect.get(value, "ok");
  if (ok === true && okShape !== null) return { ok: true, value: ownedAs(Reflect.get(value, "value"), okShape) };
  if (ok === false && errShape !== null) return { ok: false, error: ownedAs(Reflect.get(value, "error"), errShape) };
  return value;
}

/**
 * `record`, of another trait of a value of the program's that generic code takes as a function:
 * each member reads the value the function made of it holds, through a borrow, in an array or a
 * tuple, or in a `Result`, and each member `shapes` names gives back, of what it gives, the
 * function `remake` makes of each value of that type where its shape says. A borrow `lent` names,
 * by its member and position, of what holds values of the type, lends what each holds, and what
 * the impl leaves in it is made functions again however the call ends. A closure `called` names
 * crosses as its `CalledShape` says.
 */
export function heldRecord<R extends object>(
  record: R,
  remake: (value: unknown) => unknown,
  shapes: Readonly<Record<string, HeldShape>>,
  lent: Readonly<Record<string, readonly (HeldShape | null)[]>> = {},
  called: Readonly<Record<string, readonly (CalledShape | null)[]>> = {},
): R {
  const held = (value: unknown): unknown => {
    // A tuple or an array that holds one is read as the tuple of what each holds.
    if (Array.isArray(value)) return value.map(held);
    if (typeof value !== "object" || value === null) return heldBy(value);
    if (isRef(value)) {
      return ref(() => heldBy(value.v), (written: unknown) => {
        Reflect.set(value, "v", remake(written));
      });
    }
    // A result that holds one is read as the result of what it holds.
    const ok: unknown = Reflect.get(value, "ok");
    if (ok === true || ok === false) {
      const inner: unknown = Reflect.get(value, ok ? "value" : "error");
      const reached = held(inner);
      if (reached !== inner) return ok ? { ok: true, value: reached } : { ok: false, error: reached };
    }
    return heldBy(value);
  };
  return new Proxy(record, {
    get(target, key, receiver) {
      const member: unknown = Reflect.get(target, key, receiver);
      if (typeof member === "object" && member !== null) return heldRecord(member, remake, shapes, lent, called);
      if (typeof member !== "function") return member;
      return (...handed: unknown[]) => {
        const lentShapes = typeof key === "string" ? lent[key] : undefined;
        const writeBacks: (() => void)[] = [];
        const calledShapes = typeof key === "string" ? called[key] : undefined;
        const crossed = handed.map((value: unknown, index: number) => {
          const calledShape = calledShapes?.[index];
          if (calledShape !== null && calledShape !== undefined && typeof value === "function") {
            return (...passed: unknown[]): unknown => {
              const remadeArguments = passed.map((argument: unknown, position: number) => {
                const argumentShape = calledShape.params[position];
                return argumentShape === null || argumentShape === undefined ? argument : remadeAs(argument, argumentShape, remake);
              });
              const given: unknown = Reflect.apply(value, undefined, remadeArguments);
              return calledShape.result === null ? given : ownedAs(given, calledShape.result);
            };
          }
          const shape = lentShapes?.[index];
          if (shape === null || shape === undefined) return held(value);
          // An iterable the impl consumes is read through, and nothing is written back.
          if (typeof shape === "object" && "items" in shape) return ownedAs(value, shape);
          if (typeof value === "object" && value !== null && isRef(value)) {
            return ref(() => ownedAs(value.v, shape), (written: unknown) => {
              Reflect.set(value, "v", remadeAs(written, shape, remake));
            });
          }
          // A vector is the place of its elements, which take back what the impl leaves in it.
          if (Array.isArray(value)) {
            const lentElements = ownedAs(value, shape);
            writeBacks.push(() => {
              const left = remadeAs(lentElements, shape, remake);
              if (Array.isArray(left)) value.splice(0, value.length, ...left);
            });
            return lentElements;
          }
          return held(value);
        });
        let made: unknown;
        try {
          made = Reflect.apply(member, target, crossed);
        } finally {
          for (const writeBack of writeBacks) writeBack();
        }
        const shape = typeof key === "string" ? shapes[key] : undefined;
        return shape === undefined ? made : remadeAs(made, shape, remake);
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

/**
 * Turns what `iterator`, a slice's or an option's by mutable reference, has left to give into
 * what `mapping` makes of it, in place: it stays the iterator it is.
 */
export function mapRemaining<T, I extends Iter<T>>(iterator: I & Iter<T>, mapping: (value: T) => unknown): I {
  if (!(iterator instanceof ArrayIter)) throw new TypeError("a mutable iterator of no kind the runtime makes");
  for (const entry of iterator.values.slice(iterator.front, iterator.back)) Reflect.set(entry, "value", mapping(entry.value));
  return iterator;
}

/** Each function that takes its arguments as any code hands them, by the function it calls. */
const adapters = new WeakMap<object, object>();

/** What `wrap` makes of `call`, made once, so that one function has one such function. */
export function adapted<F extends object, G extends object>(call: F, wrap: (call: F) => G): G {
  const known = adapters.get(call);
  if (isAdapter<G>(known)) return known;
  const made = wrap(call);
  adapters.set(call, made);
  return made;
}

/** Whether a function was made of the one it is asked of, which `wrap` makes alike each time. */
function isAdapter<G extends object>(known: object | undefined): known is G {
  return known !== undefined;
}

/** `made`, a function that calls `called`, which owns and holds what that does. */
export function standingFor<F extends object>(made: F, called: object): F {
  const dropOwned = owned.get(called);
  if (dropOwned !== undefined) owned.set(made, dropOwned);
  if (callables.has(called)) callables.set(made, callables.get(called));
  const dropHeld = drops.get(called);
  if (dropHeld !== undefined) drops.set(made, dropHeld);
  return made;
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
      const dropHeld = drops.get(value);
      if (dropHeld !== undefined) {
        drops.delete(value);
        dropHeld();
        return;
      }
      if (callables.has(value)) return;
      // One the crate wrote to call a function made of a value drops it through that function.
      if (owned.has(value)) {
        drop(value);
        return;
      }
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
