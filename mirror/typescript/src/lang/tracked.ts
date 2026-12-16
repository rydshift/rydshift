// A closure of the program's that tracks its caller, handed to a function of the standard library
// that calls it from more than one of its lines: each of the runtime's calls hands it the line
// Rust's makes the same call from. One is marked where it is made, so that generic code of another
// crate's hands it the line the library calls it from too.
import { crossed } from "./closure.ts";
import type { Location } from "./location.ts";
import { stdAt, type StdSite } from "./std-site.ts";
import {
  FN_CALL,
  FN_MUT_CALL_MUT,
  FN_MUT_REF_CALL_MUT,
  FN_MUT_REF_CALL_ONCE,
  FN_ONCE_CALL_ONCE,
  FN_REF_CALL,
  FN_REF_CALL_MUT,
  FN_REF_CALL_ONCE,
  MAP_CLOSURE_CALL,
} from "./std-locations.ts";

/**
 * A function the runtime calls, which is only ever handed what it was made for: a method's
 * parameters are bivariant, so one that takes a narrower argument is one that takes a wider.
 */
export type Callable<Args extends unknown[], R> = { call(...args: Args): R }["call"];

/** A callable that takes where it is called, and the line of the `Fn` trait's method. */
export type Tracked<Args extends unknown[], R> = Callable<[...Args, Location, Location], R>;

/** Where a callable made of one that tracks its caller keeps that one. */
const TRACKED: unique symbol = Symbol("rydshift.tracked");

/** A callable made of one that tracks its caller. */
export type Located<Args extends unknown[], R> = Callable<Args, R> & { readonly [TRACKED]: Tracked<Args, R> };

/**
 * The callable the standard library is handed of `called`, which tracks its caller. Called as any
 * other it is handed the line of `<&mut F as FnOnce>::call_once`, where most of the library's
 * calls reach it; `at` hands it another. A drop of it drops what `called` owns, and a clone of it
 * is made of a clone of `called`.
 */
export function tracking<Args extends unknown[], R>(called: Tracked<Args, R>): Located<Args, R> {
  return crossed(called, locatedByDefault);
}

/** The callable `F` is without the two locations it takes last, where it takes them. */
export type Untracked<F> = F extends (...args: [...infer Args, Location, Location]) => infer R ? Callable<Args, R> : F;

/**
 * `tracking` as generated code holds what it makes: of the type of `called`, and of the callable
 * without its locations, which a call without them calls and the standard library is handed.
 */
export function heldTracking<F extends object>(called: F): F & Untracked<F>;
export function heldTracking<Args extends unknown[], R>(called: Tracked<Args, R>): Located<Args, R> {
  return tracking(called);
}

/** `called`, handed the lines most of the library's calls reach it from where it is called as any other. */
function locatedByDefault<Args extends unknown[], R>(called: Tracked<Args, R>): Located<Args, R> {
  return Object.assign(
    (...args: Args): R => called(...args, stdAt(MAP_CLOSURE_CALL), stdAt(FN_MUT_CALL_MUT)),
    { [TRACKED]: called },
  );
}

/**
 * `called`, a closure of the program's that tracks its caller, marked as one, so that generic code
 * another crate wrote, which does not know it tracks, hands it the lines the library calls it from.
 */
export function tracked<F extends object>(called: F): F {
  return Object.assign(called, { [TRACKED]: called });
}

/**
 * `callable`, of a type parameter, as the standard library calls it from one line, `caller`,
 * through the function trait whose method's line is `traitCaller`: one that tracks its caller is
 * handed them, and any other is handed as it is. It is of the type of `callable`, as generated code
 * holds it, whose locations are optional trailing parameters.
 */
export function located<F extends object>(callable: F, caller: Location, traitCaller: Location): F;
export function located<Args extends unknown[], R>(
  callable: Callable<Args, R>,
  caller: Location,
  traitCaller: Location,
): Callable<Args, R> {
  if (!tracks(callable)) return callable;
  const called = callable[TRACKED];
  return crossed(callable, () => (...args: Args): R => called(...args, caller, traitCaller));
}

/** Whether `callable` was made of one that tracks its caller. */
export function tracks<Args extends unknown[], R>(callable: Callable<Args, R>): callable is Located<Args, R> {
  return TRACKED in callable;
}

/** What `callable` tracks, where it tracks its caller. */
export function trackedOf<Args extends unknown[], R>(callable: Callable<Args, R>): Tracked<Args, R> | undefined {
  return tracks(callable) ? callable[TRACKED] : undefined;
}

/** `callable`, as the standard library calls it from `site`: one that tracks its caller is handed it. */
export function at<Args extends unknown[], R>(callable: Callable<Args, R>, site: StdSite): Callable<Args, R> {
  if (!tracks(callable)) return callable;
  const called = callable[TRACKED];
  return (...args: Args): R => called(...args, stdAt(site), stdAt(FN_MUT_CALL_MUT));
}

/** A call of `callable` from `site`, as `at` makes it, without a callable of its own. */
export function calledAt<Args extends unknown[], R>(callable: Callable<Args, R>, site: StdSite, ...args: Args): R {
  if (!tracks(callable)) return callable(...args);
  return callable[TRACKED](...args, stdAt(site), stdAt(FN_MUT_CALL_MUT));
}

/**
 * The line of the impl of the function traits for a borrow, `&F` where `shared` and `&mut F`
 * otherwise, that forwards a call made through the trait method whose line is `through`: where a
 * borrow of a closure that tracks its caller reports it is called.
 */
export function forwarded(through: Location, shared: boolean): Location {
  if (placedAt(through, FN_CALL)) return stdAt(FN_REF_CALL);
  if (placedAt(through, FN_MUT_CALL_MUT)) return stdAt(shared ? FN_REF_CALL_MUT : FN_MUT_REF_CALL_MUT);
  if (placedAt(through, FN_ONCE_CALL_ONCE)) return stdAt(shared ? FN_REF_CALL_ONCE : FN_MUT_REF_CALL_ONCE);
  throw new Error(`rydshift: a borrow of a tracked closure called through no function trait, at ${through.file}:${through.line}`);
}

/** Whether `location` is where the program placed `site`. */
function placedAt(location: Location, site: StdSite): boolean {
  const placed = stdAt(site);
  return location.file === placed.file && location.line === placed.line && location.column === placed.column;
}
