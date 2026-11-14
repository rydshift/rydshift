import type { Clone } from "./traits.ts";
import { bufferOf, made as madeIn } from "../vec/capacity.ts";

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
export function callable<F extends object>(made: F, held: unknown): F {
  callables.set(made, held);
  return made;
}

/** What `value`, which generic code gives back, is: the value of the program's a function made of one holds, or itself. */
export function heldBy(value: unknown): unknown {
  return typeof value === "function" && callables.has(value) ? callables.get(value) : value;
}
