// `Extend` as generic code reaches it: the record of an impl, which carries its `extend` and,
// where the impl writes them, its own `extendOne` and `extendReserve`, each of which falls back to
// Rust's default. The tuples of collections, `partition` and `unzip` go through them as Rust's do.

import { unwinding, withCleanup } from "../lang/panic.ts";
import { cell, deref, type Ref } from "../lang/ref.ts";
import { stdAt } from "../lang/std-site.ts";
import { ITERATOR_PARTITION_FOLD, TUPLE_EXTEND_FOR_EACH, TUPLE_EXTEND_SIZE_HINT } from "../lang/std-locations.ts";
import type { Option } from "../option/option.ts";
import type { SortLayout } from "../slice/sort/layout.ts";
import { type Count, grownByOne, made, reserved } from "../vec/capacity.ts";
import { forEach } from "./consumers.ts";
import { type Iter, lend, owning } from "./iter.ts";
import { of } from "./sources.ts";

/** The record of the one-item iterable Rust's default `extend_one` hands `extend`. */
interface Singleton<T> {
  intoIter: (values: T[]) => Iter<T>;
  intoIter_0: {
    next: (iterator: Iter<T>) => Option<T>;
    sizeHint: (iterator: Iter<T>) => [number, Option<number>];
  };
}

interface ExtendRecord {
  extend<T>(value: unknown, iterable: T[], record: Singleton<T>): undefined;
  extendOne?: (value: unknown, item: unknown) => undefined;
  extendReserve?: (value: unknown, additional: Count) => undefined;
}

function isExtendRecord(value: unknown): value is ExtendRecord {
  return typeof value === "object" && value !== null && "extend" in value && typeof value.extend === "function";
}

function extendRecord(value: unknown): ExtendRecord {
  if (isExtendRecord(value)) return value;
  throw new TypeError("an `Extend` record has no extend method");
}

/**
 * `Extend::extend_one`: the impl's own, or Rust's default, an `extend` of an iterator of the one
 * item, which drops it where `extend` leaves it.
 */
export function extendOne<T>(record: unknown, place: unknown, item: T, dropItem?: (value: T) => void): undefined {
  const extension = extendRecord(record);
  if (extension.extendOne !== undefined) return extension.extendOne(place, item);
  const singleton: Singleton<T> = {
    intoIter: (values) => of(values, dropItem),
    intoIter_0: { next: (iterator) => iterator.next(), sizeHint: (iterator) => iterator.sizeHint() },
  };
  return extension.extend(place, [item], singleton);
}

/** `Extend::extend_reserve`: the impl's own, or Rust's default, which reserves nothing. */
export function extendReserve(record: unknown, place: unknown, additional: Count): undefined {
  extendRecord(record).extendReserve?.(place, additional);
  return undefined;
}

type PartDrops = readonly (((part: unknown) => void) | undefined)[];

/** Each field's `extend_one` of its part of `item`; a panic drops the parts of the fields after. */
function extendParts(fields: unknown[], item: readonly unknown[], records: readonly unknown[], partDrops: PartDrops | undefined): undefined {
  for (let index = 0; index < records.length; index += 1) {
    const place = cell(fields[index]);
    try {
      extendOne(records[index], place, item[index], partDrops?.[index]);
    } catch (error) {
      unwinding(error, () => {
        for (let later = index + 1; later < records.length; later += 1) partDrops?.[later]?.(item[later]);
      });
      throw error;
    } finally {
      fields[index] = place.v;
    }
  }
  return undefined;
}

/** A tuple's `extend_one`: each field's of its part. */
export function extendOneTuple(target: unknown[] | Ref<unknown[]>, item: readonly unknown[], records: readonly unknown[], partDrops?: PartDrops): undefined {
  return extendParts(deref(target), item, records, partDrops);
}

/** A tuple's `extend_reserve`: each field's. */
export function extendReserveTuple(target: unknown[] | Ref<unknown[]>, records: readonly unknown[], additional: Count): undefined {
  const fields = deref(target);
  for (let index = 0; index < records.length; index += 1) {
    const place = cell(fields[index]);
    try {
      extendReserve(records[index], place, additional);
    } finally {
      fields[index] = place.v;
    }
  }
  return undefined;
}

/**
 * `Extend` of a tuple, as Rust's `default_extend`: each field reserves for the hint's lower bound,
 * then a `for_each` hands each field its part of every item.
 */
export function extendTuple<T extends unknown[]>(
  self: Iter<T>, target: unknown[] | Ref<unknown[]>, records: readonly unknown[], partDrops?: PartDrops,
): undefined {
  const fields = deref(target);
  const lower = owning(self, () => self.sizeHint(stdAt(TUPLE_EXTEND_SIZE_HINT))[0]);
  if (lower > 0) owning(self, () => extendReserveTuple(fields, records, lower));
  return forEach(self, (item) => extendParts(fields, item, records, partDrops), stdAt(TUPLE_EXTEND_FOR_EACH));
}

/**
 * `FromIterator` of a tuple: its defaults, extended field by field. A panic drops the fields in
 * order, as the tuple drops.
 */
export function collectTuple<O extends unknown[], I extends unknown[] = unknown[]>(
  self: Iter<I>, target: O, records: readonly unknown[], partDrops?: PartDrops, fieldDrops?: PartDrops,
): O {
  try {
    extendTuple(self, target, records, partDrops);
  } catch (error) {
    unwinding(error, () => {
      for (let index = 0; index < target.length; index += 1) fieldDrops?.[index]?.(target[index]);
    });
    throw error;
  }
  return target;
}

/**
 * `Iterator::partition` into the two defaulted collections selected by its `Extend` records: a
 * fold whose items go to the `extend_one` of one of them. A panic drops the second, then the first.
 */
export function partitionInto<O extends [unknown, unknown], T>(
  self: Iter<T>, predicate: (value: T) => boolean, target: O, records: readonly unknown[],
  dropItem?: (value: T) => void, dropLeft?: (value: O[0]) => void,
  dropRight?: (value: O[1]) => void,
): O {
  try {
    self.fold(undefined, (_unit, value) => {
      const accepts = lend(value, (held) => self.release(held, dropItem), predicate);
      const index = accepts ? 0 : 1;
      const place = cell(target[index]);
      try {
        extendOne(records[index], place, value, dropItem);
      } finally {
        target[index] = place.v;
      }
      return undefined;
    }, undefined, stdAt(ITERATOR_PARTITION_FOLD));
  } catch (error) {
    unwinding(error, () => withCleanup(
      () => dropRight?.(target[1]),
      () => dropLeft?.(target[0]),
    ));
    throw error;
  }
  return target;
}

/** `unzip` into two vectors: Rust's `default_extend` of the pair, whose `extend_one` pushes. */
export function unzip<A, B>(self: Iter<[A, B]>, leftLayout?: SortLayout, rightLayout?: SortLayout): [A[], B[]] {
  const left: A[] = made([], leftLayout, 0);
  const right: B[] = made([], rightLayout, 0);
  const lower = self.sizeHint(stdAt(TUPLE_EXTEND_SIZE_HINT))[0];
  if (lower > 0) {
    reserved(left, lower);
    reserved(right, lower);
  }
  forEach(self, (pair) => {
    grownByOne(left);
    left.push(pair[0]);
    grownByOne(right);
    right.push(pair[1]);
  }, stdAt(TUPLE_EXTEND_FOR_EACH));
  return [left, right];
}
