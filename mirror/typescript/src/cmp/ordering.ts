import type { Formatter } from "../fmt/fmt.ts";
import type { Clone, Debug, Hash, Ord, PartialEq, PartialOrd } from "../lang/traits.ts";
import { writeI8 as writeI8Hasher } from "../hash/hash.ts";
import type { Ordering } from "./index.ts";
import { writeStrFormatter } from "../fmt/fmt.ts";
import { drop as dropClosure } from "../lang/closure.ts";
import { withCleanup } from "../lang/panic.ts";

export const partialEqRecord: PartialEq<Ordering> = {
  eq: (left, right) => left === right,
};
export const ordRecord: Ord<Ordering> = {
  cmp: (left, right) => {
    const rank = { Less: 0, Equal: 1, Greater: 2 };
    return rank[left] < rank[right]
      ? "Less"
      : rank[left] > rank[right]
      ? "Greater"
      : "Equal";
  },
};
export const partialOrdRecord: PartialOrd<Ordering> = { partialCmp: ordRecord.cmp };
export const debugRecord: Debug<Ordering> = {
  fmt: (value, formatter: Formatter) => writeStrFormatter(formatter, value),
};
export const cloneRecord: Clone<Ordering> = { clone: (value) => value };
/** `Ordering` is `repr(i8)`, so its derived `Hash` writes its discriminant as an `i8`. */
export const hashRecord: Hash<Ordering> = {
  hash: (value, state) => writeI8Hasher(state, value === "Less" ? -1 : value === "Equal" ? 0 : 1),
};

export const LESS: "Less" = "Less";
export const EQUAL: "Equal" = "Equal";
export const GREATER: "Greater" = "Greater";

export function reverse(value: Ordering): Ordering {
    return value === "Less"
      ? "Greater"
      : value === "Greater"
      ? "Less"
      : "Equal";
  }

// Exported as `then_`: a module that exports `then` is taken for a promise by whatever awaits it.
export function thenOrdering(value: Ordering, other: Ordering): Ordering {
    return value === "Equal" ? other : value;
  }

/** `then_with`, which takes the closure by value: it drops as its call ends, or uncalled as the method returns. */
export function thenWith(value: Ordering, operation: () => Ordering): Ordering {
    return withCleanup(() => (value === "Equal" ? operation() : value), () => dropClosure(operation));
  }

export function isLt(value: Ordering): boolean {
    return value === "Less";
  }

export function isLe(value: Ordering): boolean {
    return value !== "Greater";
  }

export function isGt(value: Ordering): boolean {
    return value === "Greater";
  }

export function isGe(value: Ordering): boolean {
    return value !== "Less";
  }

export function isEq(value: Ordering): boolean {
    return value === "Equal";
  }

export function isNe(value: Ordering): boolean {
    return value !== "Equal";
  }
