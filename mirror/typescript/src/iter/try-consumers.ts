// `try_find` and `try_reduce`, by what their closure gives: an `Option` or a `Result`, which a
// `ControlFlow` is held as. Each stops at the first residual, which it gives back as its own.

import type { Option } from "../option/index.ts";
import { some, unwrapSome } from "../option/option.ts";
import type { Result } from "../result/index.ts";
import { type Iter, isPresent, lend, proceed, stop } from "./iter.ts";

/** `try_find` whose predicate gives an `Option`: the first item it holds of, nothing at a `None`. */
export function tryFindOption<T>(
  self: Iter<T>,
  predicate: (value: T) => Option<boolean>,
  dropItem?: (value: T) => void,
): Option<Option<T>> {
  const flow = self.tryFold<undefined, Option<T>>(undefined, (_unit, value) => {
    const holds = lend(value, (held) => self.release(held, dropItem), predicate);
    if (isPresent(holds) && unwrapSome(holds)) return stop(some(value));
    self.release(value, dropItem);
    return isPresent(holds) ? proceed(undefined) : stop(null);
  });
  if (flow.tag === "Continue") return some(null);
  return isPresent(flow[0]) ? some(flow[0]) : null;
}

/** `try_find` whose predicate gives a `Result`: the first item it holds of, the first `Err`. */
export function tryFindResult<T, E>(
  self: Iter<T>,
  predicate: (value: T) => Result<boolean, E>,
  dropItem?: (value: T) => void,
): Result<Option<T>, E> {
  const flow = self.tryFold<undefined, Result<Option<T>, E>>(undefined, (_unit, value) => {
    const holds = lend(value, (held) => self.release(held, dropItem), predicate);
    if (holds.ok && holds.value) return stop({ ok: true, value: some(value) });
    self.release(value, dropItem);
    return holds.ok ? proceed(undefined) : stop(holds);
  });
  return flow.tag === "Break" ? flow[0] : { ok: true, value: null };
}

/** `try_reduce` whose reducer gives an `Option`: the items reduced, nothing at a `None`. */
export function tryReduceOption<T>(self: Iter<T>, reducer: (accumulator: T, value: T) => Option<T>): Option<Option<T>> {
  const first = self.next();
  if (!isPresent(first)) return some(null);
  const flow = self.tryFold<T, null>(unwrapSome(first), (accumulated, value) => {
    const reduced = reducer(accumulated, value);
    return isPresent(reduced) ? proceed(unwrapSome(reduced)) : stop(null);
  });
  return flow.tag === "Break" ? null : some(some(flow[0]));
}

/** `try_reduce` whose reducer gives a `Result`: the items reduced, the first `Err`. */
export function tryReduceResult<T, E>(
  self: Iter<T>,
  reducer: (accumulator: T, value: T) => Result<T, E>,
): Result<Option<T>, E> {
  const first = self.next();
  if (!isPresent(first)) return { ok: true, value: null };
  const flow = self.tryFold<T, Result<never, E>>(unwrapSome(first), (accumulated, value) => {
    const reduced = reducer(accumulated, value);
    return reduced.ok ? proceed(reduced.value) : stop(reduced);
  });
  return flow.tag === "Break" ? flow[0] : { ok: true, value: some(flow[0]) };
}
