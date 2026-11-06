// Rust's `GenericShunt`, which `try_process` hands what makes a sum or a product of the payloads
// of an iterator of options or results: each payload, until an item is a `None` or an `Err`, which
// it keeps. The shunt owns the iterator, so whatever drops it drops what the iterator still holds.
import type { Option } from "../option/index.ts";
import { some, unwrapSome } from "../option/option.ts";
import type { Result } from "../result/index.ts";
import { isPresent, Iter } from "./iter.ts";

/** What an item gives the shunt: its payload, or the residual that stops it. */
type Branch<U, R> = { readonly stops: false; readonly value: U } | { readonly stops: true; readonly residual: R };

const optionBranch = <U>(item: Option<U>): Branch<U, null> =>
  isPresent(item) ? { stops: false, value: unwrapSome(item) } : { stops: true, residual: null };

const resultBranch = <U, E>(item: Result<U, E>): Branch<U, E> =>
  item.ok ? { stops: false, value: item.value } : { stops: true, residual: item.error };

export class ShuntIter<T, U, R> extends Iter<U> {
  residual: { readonly value: R } | undefined = undefined;

  constructor(
    readonly source: Iter<T>,
    readonly branch: (item: T) => Branch<U, R>,
  ) {
    super();
  }

  next(): Option<U> {
    if (this.residual !== undefined) return null;
    const item = this.source.next();
    if (!isPresent(item)) return null;
    const branched = this.branch(unwrapSome(item));
    if (!branched.stops) return some(branched.value);
    this.residual = { value: branched.residual };
    return null;
  }

  /** Rust's: nothing below, and no more than the iterator says, until an item stops it. */
  override sizeHint(): [number, Option<number>] {
    return this.residual === undefined ? [0, this.source.sizeHint()[1]] : [0, 0];
  }

  override drop(): undefined {
    return this.source.drop();
  }
}

/**
 * `try_process` of an iterator of options: what `gather` makes of their payloads, or `None` where
 * one is, the total it made then dropped by `abandon`.
 */
export function shuntedSome<U, S>(self: Iter<Option<U>>, gather: (payloads: Iter<U>) => S, abandon?: (total: S) => void): Option<S> {
  const shunt = new ShuntIter(self, optionBranch);
  const total = gather(shunt);
  if (shunt.residual === undefined) return some(total);
  abandon?.(total);
  return null;
}

/**
 * `try_process` of an iterator of results: what `gather` makes of their values, or the first
 * error, the total it made then dropped by `abandon`.
 */
export function shuntedOk<U, E, S>(self: Iter<Result<U, E>>, gather: (payloads: Iter<U>) => S, abandon?: (total: S) => void): Result<S, E> {
  const shunt = new ShuntIter(self, resultBranch<U, E>);
  const total = gather(shunt);
  if (shunt.residual === undefined) return { ok: true, value: total };
  abandon?.(total);
  return { ok: false, error: shunt.residual.value };
}
