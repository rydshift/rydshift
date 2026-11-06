// A sum of durations, as Rust's `Sum` of `Duration` adds them.
import { isPresent, type Iter } from "../iter/iter.ts";
import { LITERAL, panic, withCleanup } from "../lang/panic.ts";
import { stdLocations } from "../lang/std-locations.ts";
import type { Option } from "../option/index.ts";
import { some, unwrapSome } from "../option/option.ts";
import type { Result } from "../result/index.ts";
import { err, ok } from "../result/result.ts";
import { Duration, NANOS_PER_SECOND, U64_MAX } from "./duration.ts";

const SUM_OVERFLOW = "sum over duration iterator should not overflow u64::MAX";

/**
 * The seconds and the nanoseconds of the durations `next` takes, as Rust's `sum_durations!` adds
 * them: apart, each step that overflows the seconds a panic. The iterator is dropped once it ends,
 * before the nanoseconds carry, as Rust's `for` drops it.
 */
function summed(iterator: { drop(): undefined }, next: () => Duration | null): { secs: bigint; nanos: bigint } {
  let secs = 0n;
  let nanos = 0n;
  withCleanup(() => {
    for (let entry = next(); entry !== null; entry = next()) {
      secs += entry.secs;
      if (secs > U64_MAX) panic(SUM_OVERFLOW, LITERAL, "report", stdLocations().iterators.durationSum);
      const added = nanos + BigInt(entry.nanos);
      if (added > U64_MAX) {
        secs += nanos / NANOS_PER_SECOND;
        if (secs > U64_MAX) panic(SUM_OVERFLOW, LITERAL, "report", stdLocations().iterators.durationSum);
        nanos = nanos % NANOS_PER_SECOND + BigInt(entry.nanos);
      } else {
        nanos = added;
      }
    }
  }, () => iterator.drop());
  secs += nanos / NANOS_PER_SECOND;
  if (secs > U64_MAX) panic(SUM_OVERFLOW, LITERAL, "report", stdLocations().iterators.durationSum);
  return { secs, nanos: nanos % NANOS_PER_SECOND };
}

export function sum(iterator: Iter<Duration>): Duration {
  const total = summed(iterator, () => {
    const item = iterator.next();
    return isPresent(item) ? unwrapSome(item) : null;
  });
  return new Duration(total.secs, Number(total.nanos));
}

/** A sum of options of durations: the sum of Rust's shunt, which ends at the first `None`. */
export function sumSome(iterator: Iter<Option<Duration>>): Option<Duration> {
  let stopped = false;
  const total = summed(iterator, () => {
    const item = iterator.next();
    if (!isPresent(item)) return null;
    const held = unwrapSome(item);
    if (isPresent(held)) return unwrapSome(held);
    stopped = true;
    return null;
  });
  return stopped ? null : some(new Duration(total.secs, Number(total.nanos)));
}

/** A sum of results of durations, which ends at the first `Err`, which it is. */
export function sumOk<E>(iterator: Iter<Result<Duration, E>>): Result<Duration, E> {
  const failure: { first: { readonly error: E } | null } = { first: null };
  const total = summed(iterator, () => {
    const item = iterator.next();
    if (!isPresent(item)) return null;
    const held = unwrapSome(item);
    if (held.ok) return held.value;
    failure.first = { error: held.error };
    return null;
  });
  return failure.first === null
    ? ok(new Duration(total.secs, Number(total.nanos)))
    : err(failure.first.error);
}

export const Sum = { sum: sum };
