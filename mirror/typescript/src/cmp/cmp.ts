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
import { panic } from "../lang/panic.ts";
import { debugTuple as debugTupleFormatter, fieldDebugTuple, finishDebugTuple } from "../fmt/fmt.ts";

export class Reverse<T> {
  readonly 0: T;
  constructor(value: T) {
    this[0] = value;
  }
}

export function newReverse<T>(value: T): Reverse<T> {
  return new Reverse(value);
}

export function PartialEqReverse<T>(inner: PartialEq<T>): PartialEq<Reverse<T>> {
  return { eq: (left, right) => inner.eq(left[0], right[0]) };
}

export function PartialOrdReverse<T>(inner: PartialOrd<T>): PartialOrd<Reverse<T>> {
  return {
    partialCmp: (left, right) => inner.partialCmp(right[0], left[0]),
  };
}

export function OrdReverse<T>(inner: Ord<T>): Ord<Reverse<T>> {
  return { cmp: (left, right) => inner.cmp(right[0], left[0]) };
}

export function HashReverse<T>(inner: Hash<T>): Hash<Reverse<T>> {
  return { hash: (value, state: Hasher) => inner.hash(value[0], state) };
}

export function CloneReverse<T>(inner: Clone<T>): Clone<Reverse<T>> {
  return { clone: (value) => new Reverse(inner.clone(value[0])) };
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

export function maxOrd<T>(left: T, right: T, ord: Ord<T>): T {
    return ord.cmp(left, right) === "Greater" ? left : right;
  }

export function minOrd<T>(left: T, right: T, ord: Ord<T>): T {
    return ord.cmp(left, right) === "Greater" ? right : left;
  }

export function clampOrd<T>(value: T, min: T, max: T, ord: Ord<T>): T {
    if (ord.cmp(min, max) === "Greater") {
      panic("assertion failed: min <= max");
    }
    if (ord.cmp(value, min) === "Less") return min;
    if (ord.cmp(value, max) === "Greater") return max;
    return value;
  }

export function max<T>(left: T, right: T, ord: Ord<T>): T {
    return maxOrd(left, right, ord);
  }

export function min<T>(left: T, right: T, ord: Ord<T>): T {
    return minOrd(left, right, ord);
  }

export function maxBy<T>(left: T, right: T, compare: (left: T, right: T) => Ordering): T {
    return compare(left, right) === "Greater" ? left : right;
  }

export function minBy<T>(left: T, right: T, compare: (left: T, right: T) => Ordering): T {
    return compare(left, right) === "Greater" ? right : left;
  }

export function maxByKey<T, K>(left: T, right: T, key: (value: T) => K, ord: Ord<K>): T {
    return maxBy(
      left,
      right,
      (first, second) => ord.cmp(key(first), key(second)),
    );
  }

export function minByKey<T, K>(left: T, right: T, key: (value: T) => K, ord: Ord<K>): T {
    return minBy(
      left,
      right,
      (first, second) => ord.cmp(key(first), key(second)),
    );
  }
