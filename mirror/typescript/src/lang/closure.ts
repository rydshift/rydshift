import type { Clone } from "./traits.ts";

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

/** The record of `Clone` of a closure that holds values a clone copies. */
export function cloneRemade<F>(): Clone<Remade<F>> {
  return { clone: (call) => call[REMAKE]() };
}

/** The record of `Clone` of what holds nothing a clone copies: a function, a closure that only borrows, or one the runtime made. */
export function cloneShared<F>(): Clone<F> {
  return { clone: (call) => call };
}
