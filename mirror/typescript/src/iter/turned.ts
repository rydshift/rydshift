// The record of an iterator whose items generic code may have made mutable references, read by
// code that names the type they refer to.

import { some, unwrapSome } from "../option/option.ts";

type Mapping<T> = (item: T) => T;

/** The members that give an item, where they give one. */
const GIVING: ReadonlySet<string> = new Set([
  "next",
  "nextBack",
  "nth",
  "nthBack",
  "last",
  "find",
  "rfind",
  "reduce",
  "maxBy",
  "minBy",
]);

/** The members that give an item in what they go on with. */
const CONTINUING: ReadonlySet<string> = new Set(["tryFind", "tryReduce"]);

/** The members that call what they are handed with an item, and which of its arguments are items. */
const CALLING: ReadonlyMap<string, readonly number[]> = new Map([
  ["all", [0]],
  ["any", [0]],
  ["find", [0]],
  ["rfind", [0]],
  ["findMap", [0]],
  ["position", [0]],
  ["rposition", [0]],
  ["forEach", [0]],
  ["tryForEach", [0]],
  ["tryFind", [0]],
  ["reduce", [0, 1]],
  ["tryReduce", [0, 1]],
  ["maxBy", [0, 1]],
  ["minBy", [0, 1]],
  ["fold", [1]],
  ["rfold", [1]],
  ["tryFold", [1]],
  ["tryRfold", [1]],
]);

/** What a short-circuiting member gives, with the item it goes on with made `turn`'s. */
function continued(given: unknown, turn: (given: unknown) => unknown): unknown {
  if (typeof given !== "object" || given === null || Reflect.get(given, "tag") !== "Continue") return given;
  return { tag: "Continue", "0": turn(Reflect.get(given, "0")) };
}

/** `record`, each item it gives, or calls what it is handed with, made what `mapping` makes of it. */
export function turnedRecord<R extends object, T>(record: R, mapping: Mapping<T>): R {
  const item = (held: unknown): unknown => Reflect.apply(mapping, undefined, [held]);
  const optional = (given: unknown): unknown => (given === null ? given : some(item(unwrapSome(given))));
  return new Proxy(record, {
    get(target, key, receiver) {
      const member: unknown = Reflect.get(target, key, receiver);
      if (typeof key !== "string" || typeof member !== "function") return member;
      const items = CALLING.get(key);
      const gives = GIVING.has(key);
      const goesOn = CONTINUING.has(key);
      if (items === undefined && !gives && !goesOn) return member;
      return (...handed: unknown[]): unknown => {
        const taken = items === undefined
          ? handed
          : handed.map((value) =>
            typeof value === "function"
              ? (...passed: unknown[]): unknown =>
                Reflect.apply(value, undefined, passed.map((argument, index) => items.includes(index) ? item(argument) : argument))
              : value
          );
        const given: unknown = Reflect.apply(member, target, taken);
        if (gives) return optional(given);
        return goesOn ? continued(given, optional) : given;
      };
    },
  });
}
