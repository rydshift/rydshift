// `Try`, `FromResidual` and `Residual` as generic code holds them, and the standard library's
// impls of them: of `Option`, `Result` and `ControlFlow`, which is held as a `Result` is,
// `Continue` first, and of a `Poll` of a `Result` or of an optional `Result`. A residual is the
// type of the family that holds no output: `None`, an `Err`.

import type { Option } from "../option/option.ts";
import { some, unwrapSome } from "../option/option.ts";
import type { Poll } from "../future/future.ts";
import type { Location } from "../lang/location.ts";
import type { Result } from "./result.ts";

/** `Try` of `S`: what it goes on with, `O`, and what stops it, `R`, of which it is made again. */
export interface TryRecord<S, O, R> {
  fromOutput(output: O): S;
  /** The `ControlFlow` of what it goes on with or stops at, held as a `Result` is. */
  branch(value: S): Result<O, R>;
  /** Of a call that hands its location, which an impl that tracks its caller reports. */
  fromResidual(residual: R, at?: Location): S;
}

/** `FromResidual<R>` of `S`. */
export interface FromResidualRecord<S, R> {
  fromResidual(residual: R, at?: Location): S;
}

/** `Residual<O>`: the `Try` of the type of its family that goes on with `O`. */
export interface ResidualRecord<O, T, R> {
  readonly tryType_0: TryRecord<T, O, R>;
}

/** What an error converts to, by the `From` the impl is bound by, or itself. */
type Converting<E, F> = { from(value: E, at?: Location): F } | undefined;

/** `error` converted, where `Result`'s `from_residual` reports what it converts at `at`. */
function converted<E, F>(conversion: Converting<E, F>, error: E, at: Location | undefined): F;
function converted<E, F>(conversion: Converting<E, F>, error: E, at: Location | undefined): E | F {
  return conversion === undefined ? error : conversion.from(error, at);
}

const ready = <T>(value: T): Poll<T> => ({ tag: "Ready", 0: value });
const pending = <T>(): Poll<T> => ({ tag: "Pending" });
const failed = <E>(error: E): Result<never, E> => ({ ok: false, error });

export function tryOption<T>(): TryRecord<Option<T>, T, null> {
  return {
    fromOutput: (output) => some(output),
    branch: (value) => (value === null ? failed(null) : { ok: true, value: unwrapSome<T>(value) }),
    fromResidual: () => null,
  };
}

/** `Try` of `Result<T, E>`, or of `ControlFlow<E, T>`, held alike. */
export function tryResult<T, E>(): TryRecord<Result<T, E>, T, Result<never, E>> {
  return {
    fromOutput: (output) => ({ ok: true, value: output }),
    branch: (value) => (value.ok ? { ok: true, value: value.value } : failed(failed(value.error))),
    fromResidual: (residual) => failed(residual.ok ? residual.value : residual.error),
  };
}

export function tryPollResult<T, E>(): TryRecord<Poll<Result<T, E>>, Poll<T>, Result<never, E>> {
  return {
    fromOutput: (output) => (output.tag === "Pending" ? pending() : ready({ ok: true, value: output[0] })),
    branch: (value) => {
      if (value.tag === "Pending") return { ok: true, value: pending() };
      const held = value[0];
      return held.ok ? { ok: true, value: ready(held.value) } : failed(failed(held.error));
    },
    fromResidual: (residual) => ready(failed(residual.ok ? residual.value : residual.error)),
  };
}

export function tryPollOptionResult<T, E>(): TryRecord<Poll<Option<Result<T, E>>>, Poll<Option<T>>, Result<never, E>> {
  return {
    fromOutput: (output) => {
      if (output.tag === "Pending") return pending();
      const held = output[0];
      return ready<Option<Result<T, E>>>(held === null ? null : some<Result<T, E>>({ ok: true, value: unwrapSome<T>(held) }));
    },
    branch: (value) => {
      if (value.tag === "Pending") return { ok: true, value: pending() };
      const held = value[0];
      if (held === null) return { ok: true, value: ready<Option<T>>(null) };
      const result = unwrapSome<Result<T, E>>(held);
      return result.ok ? { ok: true, value: ready(some<T>(result.value)) } : failed(failed(result.error));
    },
    fromResidual: (residual) => ready(some(failed(residual.ok ? residual.value : residual.error))),
  };
}

export function fromResidualOption<T>(): FromResidualRecord<Option<T>, null> {
  return { fromResidual: () => null };
}

/** `FromResidual<Result<Infallible, E>>` of `Result<T, F>`, of `ControlFlow<F, T>` too. */
export function fromResidualResult<T, F, E>(conversion: Converting<E, F>): FromResidualRecord<Result<T, F>, Result<never, E>> {
  return {
    fromResidual: (residual, at) => failed(converted(conversion, residual.ok ? residual.value : residual.error, at)),
  };
}

export function fromResidualPollResult<T, F, E>(
  conversion: Converting<E, F>,
): FromResidualRecord<Poll<Result<T, F>>, Result<never, E>> {
  return {
    fromResidual: (residual, at) =>
      ready(failed(converted(conversion, residual.ok ? residual.value : residual.error, at))),
  };
}

export function fromResidualPollOptionResult<T, F, E>(
  conversion: Converting<E, F>,
): FromResidualRecord<Poll<Option<Result<T, F>>>, Result<never, E>> {
  return {
    fromResidual: (residual, at) =>
      ready(some(failed(converted(conversion, residual.ok ? residual.value : residual.error, at)))),
  };
}

export function residualOption<O>(): ResidualRecord<O, Option<O>, null> {
  return { tryType_0: tryOption<O>() };
}

/** `Residual<O>` of `Result<Infallible, E>`, and of `ControlFlow<E, Infallible>`, held alike. */
export function residualResult<E, O>(): ResidualRecord<O, Result<O, E>, Result<never, E>> {
  return { tryType_0: tryResult<O, E>() };
}
