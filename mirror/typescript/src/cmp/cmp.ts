import type {
  Clone,
  Debug,
  Hash,
  Ord,
  PartialEq,
  PartialOrd,
} from "../lang/traits.ts";
import type { Formatter } from "../fmt/fmt.ts";
import type { Hasher } from "../hash/hash.ts";
import type { Ordering } from "./index.ts";
import { drop as dropClosure } from "../lang/closure.ts";
import { LITERAL, panic, unwinding, withCleanup } from "../lang/panic.ts";
import type { Location } from "../lang/location.ts";
import { type LibraryLocations, stdLocations } from "../lang/std-locations.ts";
import { dropEach } from "../vec/element.ts";
import { debugTuple as debugTupleFormatter, fieldDebugTuple, finishDebugTuple } from "../fmt/builders.ts";

export class Reverse<T> {
  0: T;
  constructor(value: T) {
    this[0] = value;
  }
}

export function newReverse<T>(value: T): Reverse<T> {
  return new Reverse(value);
}

export function PartialEqReverse<T>(inner: PartialEq<T>): PartialEq<Reverse<T>> {
  return { eq: (left, right) => inner.eq(left[0], right[0], stdLocations().library.reverseEqValue) };
}

/** `Reverse` compares the other way, each method by the wrapped type's own. */
export function PartialOrdReverse<T>(inner: PartialOrd<T>): PartialOrd<Reverse<T>> {
  return forwardPartialOrd(inner, (left, right, compare) => compare(right[0], left[0]), "reverse");
}

export function OrdReverse<T>(inner: Ord<T>): Ord<Reverse<T>> {
  return { cmp: (left, right) => inner.cmp(right[0], left[0]) };
}

export function HashReverse<T>(inner: Hash<T>): Hash<Reverse<T>> {
  return { hash: (value, state: Hasher) => inner.hash(value[0], state) };
}

export function CloneReverse<T>(inner: Clone<T>): Clone<Reverse<T>> {
  return { clone: (value) => new Reverse(inner.clone(value[0], stdLocations().library.reverseCloneValue)) };
}

export function DebugReverse<T>(inner: Debug<T>): Debug<Reverse<T>> {
  return {
    fmt: (value, formatter: Formatter) => {
      const builder = debugTupleFormatter(formatter, "Reverse");
      fieldDebugTuple(builder, value[0], inner);
      finishDebugTuple(builder);
    },
  };
}

/** A wrapper whose comparisons call the wrapped type's inside the library, each at a site of its own. */
export type Wrapper = "ref" | "mutRef" | "rc" | "cell" | "box" | "reverse";

const EQ: Record<Wrapper, keyof LibraryLocations> = {
  ref: "refEqValue",
  mutRef: "mutRefEqValue",
  rc: "rcEqValue",
  cell: "cellEqValue",
  box: "boxEqValue",
  reverse: "reverseEqValue",
};
const PARTIAL_CMP: Record<Wrapper, keyof LibraryLocations> = {
  ref: "refPartialCmpValue",
  mutRef: "mutRefPartialCmpValue",
  rc: "rcPartialCmpValue",
  cell: "cellPartialCmpValue",
  box: "boxPartialCmpValue",
  reverse: "reversePartialCmpValue",
};
const LT: Record<Wrapper, keyof LibraryLocations> = {
  ref: "refLtValue",
  mutRef: "mutRefLtValue",
  rc: "rcLtValue",
  cell: "cellLtValue",
  box: "boxLtValue",
  reverse: "reverseLtValue",
};
const LE: Record<Wrapper, keyof LibraryLocations> = {
  ref: "refLeValue",
  mutRef: "mutRefLeValue",
  rc: "rcLeValue",
  cell: "cellLeValue",
  box: "boxLeValue",
  reverse: "reverseLeValue",
};
const GT: Record<Wrapper, keyof LibraryLocations> = {
  ref: "refGtValue",
  mutRef: "mutRefGtValue",
  rc: "rcGtValue",
  cell: "cellGtValue",
  box: "boxGtValue",
  reverse: "reverseGtValue",
};
const GE: Record<Wrapper, keyof LibraryLocations> = {
  ref: "refGeValue",
  mutRef: "mutRefGeValue",
  rc: "rcGeValue",
  cell: "cellGeValue",
  box: "boxGeValue",
  reverse: "reverseGeValue",
};

/** Where `wrapper`'s `eq` calls the wrapped type's. */
export function wrappedEqAt(wrapper: Wrapper): Location {
  return stdLocations().library[EQ[wrapper]];
}

/** `PartialEq::ne` of the record's type: its own, or `!eq`, which the library's default calls. */
export function notEqual<T, U>(record: PartialEq<T, U>, left: T, right: U, at?: Location): boolean {
  return record.ne !== undefined
    ? record.ne(left, right, at)
    : !record.eq(left, right, stdLocations().library.partialEqNeEq);
}

/** `PartialOrd::lt` of the record's type: its own, or `partial_cmp` giving `Less`. */
export function lessThan<T, U>(record: PartialOrd<T, U>, left: T, right: U, at?: Location): boolean {
  return record.lt !== undefined
    ? record.lt(left, right, at)
    : record.partialCmp(left, right, stdLocations().library.partialOrdLtPartialCmp) === "Less";
}

/** `PartialOrd::le`: its own, or `partial_cmp` giving `Less` or `Equal`. */
export function lessOrEqual<T, U>(record: PartialOrd<T, U>, left: T, right: U, at?: Location): boolean {
  if (record.le !== undefined) return record.le(left, right, at);
  const ordering = record.partialCmp(left, right, stdLocations().library.partialOrdLePartialCmp);
  return ordering === "Less" || ordering === "Equal";
}

/** `PartialOrd::gt`: its own, or `partial_cmp` giving `Greater`. */
export function greaterThan<T, U>(record: PartialOrd<T, U>, left: T, right: U, at?: Location): boolean {
  return record.gt !== undefined
    ? record.gt(left, right, at)
    : record.partialCmp(left, right, stdLocations().library.partialOrdGtPartialCmp) === "Greater";
}

/** `PartialOrd::ge`: its own, or `partial_cmp` giving `Greater` or `Equal`. */
export function greaterOrEqual<T, U>(record: PartialOrd<T, U>, left: T, right: U, at?: Location): boolean {
  if (record.ge !== undefined) return record.ge(left, right, at);
  const ordering = record.partialCmp(left, right, stdLocations().library.partialOrdGePartialCmp);
  return ordering === "Greater" || ordering === "Equal";
}

/**
 * The `PartialOrd` record of a wrapper that compares as what `read` gives of it, as `Rc`,
 * `Cell` and references do: every method forwards, so the wrapped type's own `lt` is the
 * wrapper's, called at the wrapper's site in the library where it has one.
 */
export function forwardPartialOrd<W, T>(
  inner: PartialOrd<T>,
  read: <R>(left: W, right: W, compare: (left: T, right: T) => R) => R,
  wrapper?: Wrapper,
): PartialOrd<W> {
  const site = (sites: Record<Wrapper, keyof LibraryLocations>): Location | undefined =>
    wrapper === undefined ? undefined : stdLocations().library[sites[wrapper]];
  return {
    partialCmp: (left, right) => read(left, right, (leftValue, rightValue) => inner.partialCmp(leftValue, rightValue, site(PARTIAL_CMP))),
    lt: (left, right) => read(left, right, (leftValue, rightValue) => lessThan(inner, leftValue, rightValue, site(LT))),
    le: (left, right) => read(left, right, (leftValue, rightValue) => lessOrEqual(inner, leftValue, rightValue, site(LE))),
    gt: (left, right) => read(left, right, (leftValue, rightValue) => greaterThan(inner, leftValue, rightValue, site(GT))),
    ge: (left, right) => read(left, right, (leftValue, rightValue) => greaterOrEqual(inner, leftValue, rightValue, site(GE))),
  };
}

/**
 * Drops `dropped` in order, as a function drops the parameters it does not give back. The value
 * it gives back is not dropped when one of these panics: Rust leaks it.
 */
function dropRest<T>(dropped: readonly T[], dropValue?: (value: T) => void): void {
  if (dropValue !== undefined) dropEach(dropped, dropValue);
}

/** Runs `decide`; a panic in it drops `held`, in that order, before it goes on. */
function holding<T, R>(held: readonly T[], decide: () => R, dropValue?: (value: T) => void): R {
  try {
    return decide();
  } catch (error) {
    unwinding(error, () => dropRest(held, dropValue));
    throw error;
  }
}

/** `Ord::max`: the type's own, or `other < self` keeping `self`, so of equal values the second. */
export function max<T>(left: T, right: T, ord: Ord<T>, order: PartialOrd<T>, dropValue?: (value: T) => void): T {
  if (ord.max !== undefined) return ord.max(left, right);
  const keepLeft = holding([right, left], () => lessThan(order, right, left, stdLocations().library.ordMaxCompare), dropValue);
  dropRest([keepLeft ? right : left], dropValue);
  return keepLeft ? left : right;
}

/** `Ord::min`: the type's own, or `other < self` keeping `other`, so of equal values the first. */
export function min<T>(left: T, right: T, ord: Ord<T>, order: PartialOrd<T>, dropValue?: (value: T) => void): T {
  if (ord.min !== undefined) return ord.min(left, right);
  const keepRight = holding([right, left], () => lessThan(order, right, left, stdLocations().library.ordMinCompare), dropValue);
  dropRest([keepRight ? left : right], dropValue);
  return keepRight ? right : left;
}

/** `Ord::clamp`: the type's own, or `min <= max` asserted, then `self < min` and `self > max`. */
export function clamp<T>(value: T, low: T, high: T, ord: Ord<T>, order: PartialOrd<T>, dropValue?: (value: T) => void, at?: Location): T {
  if (ord.clamp !== undefined) return ord.clamp(value, low, high, at);
  const all = [high, low, value];
  const sites = stdLocations().library;
  if (!holding(all, () => lessOrEqual(order, low, high, sites.ordClampBounds), dropValue)) {
    holding(all, () => panic("assertion failed: min <= max", LITERAL, "report", sites.ordClampDefault), dropValue);
  }
  if (holding(all, () => lessThan(order, value, low, sites.ordClampBelow), dropValue)) {
    dropRest([high, value], dropValue);
    return low;
  }
  if (holding(all, () => greaterThan(order, value, high, sites.ordClampAbove), dropValue)) {
    dropRest([low, value], dropValue);
    return high;
  }
  dropRest([high, low], dropValue);
  return value;
}

/** `cmp::max_by`: the first when `compare` finds it greater, else the second. */
export function maxBy<T>(left: T, right: T, compare: (left: T, right: T) => Ordering, dropValue?: (value: T) => void): T {
  const keepLeft = holding([right, left], () => compared(left, right, compare) === "Greater", dropValue);
  dropRest([keepLeft ? right : left], dropValue);
  return keepLeft ? left : right;
}

/** `cmp::min_by`: the first unless `compare` finds it greater. */
export function minBy<T>(left: T, right: T, compare: (left: T, right: T) => Ordering, dropValue?: (value: T) => void): T {
  const keepRight = holding([right, left], () => compared(left, right, compare) === "Greater", dropValue);
  dropRest([keepRight ? left : right], dropValue);
  return keepRight ? right : left;
}

/** `compare(left, right)`, which it takes by value: what the closure owns drops as that call ends. */
function compared<T>(left: T, right: T, compare: (left: T, right: T) => Ordering): Ordering {
  return withCleanup(() => compare(left, right), () => dropClosure(compare));
}

/**
 * `f(&v2) < f(&v1)`: the second's key made first, then the first's, compared by `lt`, and both
 * dropped, the first's first, then the closure, the last parameter, before either value is.
 */
function secondKeyLess<T, K>(left: T, right: T, key: (value: T) => K, order: PartialOrd<K>, at: Location, dropValue?: (value: T) => void, dropKey?: (key: K) => void): boolean {
  return holding([right, left], () => withCleanup(() => {
    const rightKey = key(right);
    return withCleanup(() => {
      const leftKey = key(left);
      return withCleanup(() => lessThan(order, rightKey, leftKey, at), () => dropKey?.(leftKey));
    }, () => dropKey?.(rightKey));
  }, () => dropClosure(key)), dropValue);
}

/** `cmp::max_by_key`: the second unless its key is less than the first's. */
export function maxByKey<T, K>(left: T, right: T, key: (value: T) => K, order: PartialOrd<K>, dropValue?: (value: T) => void, dropKey?: (key: K) => void): T {
  const keepLeft = secondKeyLess(left, right, key, order, stdLocations().library.maxByKeyCompare, dropValue, dropKey);
  dropRest([keepLeft ? right : left], dropValue);
  return keepLeft ? left : right;
}

/** `cmp::min_by_key`: the first unless the second's key is less. */
export function minByKey<T, K>(left: T, right: T, key: (value: T) => K, order: PartialOrd<K>, dropValue?: (value: T) => void, dropKey?: (key: K) => void): T {
  const keepRight = secondKeyLess(left, right, key, order, stdLocations().library.minByKeyCompare, dropValue, dropKey);
  dropRest([keepRight ? left : right], dropValue);
  return keepRight ? right : left;
}
