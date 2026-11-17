import type { Clone } from "./traits.ts";
import { bufferOf, made as madeIn } from "../vec/capacity.ts";
import { checked, length, set, type Slice } from "../vec/indexing.ts";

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

/** Turns each element of the slice `values` into what `mapping` makes of it, in place. */
export function mapSliceInPlace<T>(values: Slice<T>, mapping: (value: T) => unknown): undefined {
  const written: Slice<unknown> = values;
  for (let index = 0; index < length(values); index += 1) set(written, index, mapping(checked(values, index)));
}
