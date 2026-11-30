// `try_find` and `try_reduce`, by what their closure gives: an `Option` or a `Result`, which a
// `ControlFlow` is held as. Each runs through the iterator's own of the method where its impl
// writes one, and stops at the first residual, which it gives back as its own.

import type { Option } from "../option/option.ts";
import { some, unwrapSome } from "../option/option.ts";
import type { Result } from "../result/result.ts";
import { type Iter, isPresent, proceed, stop } from "./iter.ts";

/** `try_find` whose predicate gives an `Option`: the first item it holds of, nothing at a `None`. */
export function tryFindOption<T>(
  self: Iter<T>,
  predicate: (value: T) => Option<boolean>,
  dropItem?: (value: T) => void,
): Option<Option<T>> {
  const flow = self.tryFind<null>((value) => {
    const holds = predicate(value);
    return holds === null ? stop(null) : proceed(holds);
  }, dropItem);
  return flow.tag === "Break" ? null : some(flow[0]);
}

/** `try_find` whose predicate gives a `Result`: the first item it holds of, the first `Err`. */
export function tryFindResult<T, E>(
  self: Iter<T>,
  predicate: (value: T) => Result<boolean, E>,
  dropItem?: (value: T) => void,
): Result<Option<T>, E> {
  const flow = self.tryFind<E>((value) => {
    const holds = predicate(value);
    return holds.ok ? proceed(holds.value) : stop(holds.error);
  }, dropItem);
  return flow.tag === "Break" ? { ok: false, error: flow[0] } : { ok: true, value: flow[0] };
}

/** `try_reduce` whose reducer gives an `Option`: the items reduced, nothing at a `None`. */
export function tryReduceOption<T>(self: Iter<T>, reducer: (accumulator: T, value: T) => Option<T>): Option<Option<T>> {
  const flow = self.tryReduce<null>((accumulated, value) => {
    const reduced = reducer(accumulated, value);
    return isPresent(reduced) ? proceed(unwrapSome(reduced)) : stop(null);
  });
  return flow.tag === "Break" ? null : some(flow[0]);
}

/** `try_reduce` whose reducer gives a `Result`: the items reduced, the first `Err`. */
export function tryReduceResult<T, E>(
  self: Iter<T>,
  reducer: (accumulator: T, value: T) => Result<T, E>,
): Result<Option<T>, E> {
  const flow = self.tryReduce<E>((accumulated, value) => {
    const reduced = reducer(accumulated, value);
    return reduced.ok ? proceed(reduced.value) : stop(reduced.error);
  });
  return flow.tag === "Break" ? { ok: false, error: flow[0] } : { ok: true, value: flow[0] };
}
