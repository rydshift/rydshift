// Rust's `GenericShunt`: what `try_process` hands what collects, sums or multiplies the payloads of
// an iterator of options or results, each payload until an item is a `None` or an `Err`, which it
// keeps. The shunt owns the iterator, so whatever drops it drops what the iterator still holds.

import { stdAt } from "../lang/std-site.ts";
import { GENERIC_SHUNT_SIZE_HINT, GENERIC_SHUNT_TRY_FOLD_TRY_FOLD } from "../lang/std-locations.ts";
import type { Option } from "../option/option.ts";
import { some, unwrapSome } from "../option/option.ts";
import type { Result } from "../result/result.ts";
import type { Buffer } from "../vec/capacity.ts";
import { type ControlFlow, Iter, folded, isPresent, owning, proceed, stop } from "./iter.ts";

/** An item's payload, or the residual that stops the collection: a `None`, an error. */
export type Step<U, R> = { readonly stops: false; readonly value: U } | { readonly stops: true; readonly residual: R };

export const optionStep = <U>(item: Option<U>): Step<U, null> =>
  isPresent(item) ? { stops: false, value: unwrapSome(item) } : { stops: true, residual: null };

export const resultStep = <U, E>(item: Result<U, E>): Step<U, Result<never, E>> =>
  item.ok ? { stops: false, value: item.value } : { stops: true, residual: item };

/**
 * The payloads of the source's items until one stops them, whose residual it keeps. Each step of
 * it is a `try_fold` of the source, which the payload it gives stops.
 */
export class ShuntIter<T, U, R> extends Iter<U> {
  residual: { readonly value: R } | undefined;
  constructor(
    readonly source: Iter<T>,
    readonly step: (item: T) => Step<U, R>,
    readonly dropPayload?: (value: U) => void,
  ) {
    super();
  }
  /** `InPlaceIterable`: a vector of the payloads may reuse the buffer of the vector it adapts. */
  override get inPlace(): Buffer | undefined {
    return this.source.inPlace;
  }
  /** `try_for_each(ControlFlow::Break)`: the first payload a `try_fold` of the source stops at. */
  next(): Option<U> {
    const flow = this.tryFold<undefined, U>(undefined, (_unit, value) => stop(value));
    return flow.tag === "Break" ? some(flow[0]) : null;
  }
  override sizeHint(): [number, Option<number>] {
    if (this.residual !== undefined) return [0, some(0)];
    return [0, this.source.sizeHint(stdAt(GENERIC_SHUNT_SIZE_HINT))[1]];
  }
  override tryFold<A, B>(initial: A, folder: (accumulated: A, value: U) => ControlFlow<B, A>): ControlFlow<B, A> {
    const flow = this.source.tryFold<A, ControlFlow<B, A>>(initial, (accumulated, item) => {
      const stepped = this.step(item);
      if (stepped.stops) {
        this.residual = { value: stepped.residual };
        return stop(proceed(accumulated));
      }
      const result = folder(accumulated, stepped.value);
      return result.tag === "Break" ? stop(result) : proceed(result[0]);
    }, undefined, stdAt(GENERIC_SHUNT_TRY_FOLD_TRY_FOLD));
    return flow.tag === "Break" ? flow[0] : proceed(flow[0]);
  }
  /** As Rust's: a `try_fold` that cannot stop, which takes it. */
  override fold<A>(initial: A, folder: (accumulated: A, value: U) => A): A {
    const result = owning(this, () => folded(this.tryFold<A, never>(initial, (accumulated, value) => proceed(folder(accumulated, value)))));
    this.drop();
    return result;
  }
  override discard(value: U): undefined {
    this.dropPayload?.(value);
    return undefined;
  }
  override drop(): undefined {
    return this.source.drop();
  }
}

/**
 * `try_process`: what `gather` makes of `shunt`'s payloads, then the residual that stopped it, what
 * it made then dropped with `dropBuilt`, or what it made.
 */
export function shunted<T, U, R, C>(
  shunt: ShuntIter<T, U, R>,
  gather: (payloads: ShuntIter<T, U, R>) => C,
  dropBuilt?: (built: C) => void,
): { readonly stopped: false; readonly built: C } | { readonly stopped: true; readonly residual: R } {
  const built = gather(shunt);
  const stopped = shunt.residual;
  if (stopped === undefined) return { stopped: false, built };
  dropBuilt?.(built);
  return { stopped: true, residual: stopped.value };
}

/**
 * `try_process` of an iterator of options: what `gather` makes of their payloads, or `None` where
 * one is, the total it made then dropped by `abandon`.
 */
export function shuntedSome<U, S>(self: Iter<Option<U>>, gather: (payloads: Iter<U>) => S, abandon?: (total: S) => void): Option<S> {
  const made = shunted(new ShuntIter(self, optionStep<U>), gather, abandon);
  return made.stopped ? null : some(made.built);
}

/**
 * `try_process` of an iterator of results: what `gather` makes of their values, or the first
 * error, the total it made then dropped by `abandon`.
 */
export function shuntedOk<U, E, S>(self: Iter<Result<U, E>>, gather: (payloads: Iter<U>) => S, abandon?: (total: S) => void): Result<S, E> {
  const made = shunted(new ShuntIter(self, resultStep<U, E>), gather, abandon);
  return made.stopped ? made.residual : { ok: true, value: made.built };
}
