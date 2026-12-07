// `Extend` as generic code reaches it: the record of an impl, which carries its `extend` and,
// where the impl writes them, its own `extendOne` and `extendReserve`, each of which falls back to
// Rust's default. The tuples of collections, `partition` and `unzip` go through them as Rust's do,
// each handing the location of the standard library's call, which an impl that tracks reports.

import { unwinding, withCleanup } from "../lang/panic.ts";
import { cell, deref, type Ref } from "../lang/ref.ts";
import type { TupleDrops } from "../lang/tuple.ts";
import type { Location } from "../lang/location.ts";
import { stdAt } from "../lang/std-site.ts";
import {
  EXTEND_ONE_EXTEND, EXTEND_ONE_UNCHECKED_EXTEND_ONE, ITERATOR_PARTITION_FOLD, PARTITION_EXTEND_ONE_LEFT,
  PARTITION_EXTEND_ONE_RIGHT, SINGLE_EXTEND_EXTEND, SINGLE_EXTEND_ONE, SINGLE_EXTEND_RESERVE,
  SINGLE_FROM_ITER_EXTEND, TUPLE_EXTEND_FOR_EACH, TUPLE_EXTEND_ONE, TUPLE_EXTEND_RESERVE, TUPLE_EXTEND_SIZE_HINT,
} from "../lang/std-locations.ts";
import type { Option } from "../option/option.ts";
import type { SortLayout } from "../slice/sort/layout.ts";
import { type Count, grownByOne, made, reserved } from "../vec/capacity.ts";
import { forEach } from "./consumers.ts";
import { type Iter, lend, MapIter, owning } from "./iter.ts";
import { of } from "./sources.ts";

/** The record of `IntoIterator` of what the standard library hands an `extend`: the one item of
 * Rust's default `extend_one`, or the iterator a 1-tuple's `extend` maps. */
interface Iterable<I, T> {
  intoIter: (values: I) => Iter<T>;
  intoIter_0: {
    next: (iterator: Iter<T>) => Option<T>;
    sizeHint: (iterator: Iter<T>) => [number, Option<number>];
  };
}

interface ExtendRecord {
  extend<I, T>(value: unknown, iterable: I, record: Iterable<I, T>, at?: Location): undefined;
  extendOne?: (value: unknown, item: unknown, at?: Location) => undefined;
  extendReserve?: (value: unknown, additional: Count, at?: Location) => undefined;
}

const stepped = { next: <T>(iterator: Iter<T>) => iterator.next(), sizeHint: <T>(iterator: Iter<T>) => iterator.sizeHint() };

function isExtendRecord(value: unknown): value is ExtendRecord {
  return typeof value === "object" && value !== null && "extend" in value && typeof value.extend === "function";
}

function extendRecord(value: unknown): ExtendRecord {
  if (isExtendRecord(value)) return value;
  throw new TypeError("an `Extend` record has no extend method");
}

/**
 * `Extend::extend_one`, called at `at`: the impl's own, or Rust's default, an `extend` of an
 * iterator of the one item, which drops it where `extend` leaves it.
 */
export function extendOne<T>(record: unknown, place: unknown, item: T, dropItem?: (value: T) => void, at?: Location): undefined {
  const extension = extendRecord(record);
  if (extension.extendOne !== undefined) return extension.extendOne(place, item, at);
  const singleton: Iterable<T[], T> = { intoIter: (values) => of(values, dropItem), intoIter_0: stepped };
  return extension.extend(place, [item], singleton, stdAt(EXTEND_ONE_EXTEND));
}

/** `Extend::extend_reserve`, called at `at`: the impl's own, or Rust's default, which reserves nothing. */
export function extendReserve(record: unknown, place: unknown, additional: Count, at?: Location): undefined {
  extendRecord(record).extendReserve?.(place, additional, at);
  return undefined;
}

type PartDrops = readonly (((part: unknown) => void) | undefined)[];

/**
 * Each field's `extend_one` of its part of `item`, called at `site`; a panic drops the parts of the
 * fields after.
 */
function extendParts(
  fields: unknown[], item: readonly unknown[], records: readonly unknown[], partDrops: PartDrops | undefined, site: Location,
): undefined {
  for (let index = 0; index < records.length; index += 1) {
    const place = cell(fields[index]);
    try {
      extendOne(records[index], place, item[index], partDrops?.[index], site);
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
export function extendOneTuple<T extends unknown[]>(target: unknown[] | Ref<unknown[]>, item: T, records: readonly unknown[], partDrops?: TupleDrops<T>): undefined;
export function extendOneTuple(target: unknown[] | Ref<unknown[]>, item: readonly unknown[], records: readonly unknown[], partDrops?: PartDrops): undefined {
  const site = stdAt(records.length === 1 ? SINGLE_EXTEND_ONE : TUPLE_EXTEND_ONE);
  return extendParts(deref(target), item, records, partDrops, site);
}

/** A tuple's `extend_reserve`: each field's. */
export function extendReserveTuple(target: unknown[] | Ref<unknown[]>, records: readonly unknown[], additional: Count): undefined {
  const fields = deref(target);
  const site = stdAt(records.length === 1 ? SINGLE_EXTEND_RESERVE : TUPLE_EXTEND_RESERVE);
  for (let index = 0; index < records.length; index += 1) {
    const place = cell(fields[index]);
    try {
      extendReserve(records[index], place, additional, site);
    } finally {
      fields[index] = place.v;
    }
  }
  return undefined;
}

/**
 * `Extend` of a tuple, as Rust's `default_extend`: each field reserves for the hint's lower bound,
 * then a `for_each` hands each field its part of every item, through `extend_one_unchecked`'s
 * default where the iterator is `TrustedLen` with an upper bound. A 1-tuple's hands its field's
 * `extend` the iterator of the parts, at `site`.
 */
export function extendTuple<T extends unknown[]>(
  self: Iter<T>, target: unknown[] | Ref<unknown[]>, records: readonly unknown[], partDrops?: TupleDrops<T>,
  site?: Location,
): undefined;
export function extendTuple(
  self: Iter<unknown[]>, target: unknown[] | Ref<unknown[]>, records: readonly unknown[], partDrops?: PartDrops,
  site: Location = stdAt(SINGLE_EXTEND_EXTEND),
): undefined {
  const fields = deref(target);
  const [record] = records;
  if (records.length === 1) {
    const place = cell(fields[0]);
    const parts: Iterable<Iter<unknown>, unknown> = { intoIter: (values) => values, intoIter_0: stepped };
    try {
      return extendRecord(record).extend(place, new MapIter(self, (item: unknown[]) => item[0]), parts, site);
    } finally {
      fields[0] = place.v;
    }
  }
  const [lower, upper] = owning(self, () => self.sizeHint(stdAt(TUPLE_EXTEND_SIZE_HINT)));
  if (lower > 0) owning(self, () => extendReserveTuple(fields, records, lower));
  const each = stdAt(self.trustedLen && upper !== null ? EXTEND_ONE_UNCHECKED_EXTEND_ONE : TUPLE_EXTEND_ONE);
  return forEach(self, (item) => extendParts(fields, item, records, partDrops, each), stdAt(TUPLE_EXTEND_FOR_EACH));
}

/**
 * `FromIterator` of a tuple: its defaults, extended field by field. A panic drops the fields in
 * order, as the tuple drops.
 */
export function collectTuple<O extends unknown[], I extends unknown[]>(
  self: Iter<I>, target: O, records: readonly unknown[], partDrops?: TupleDrops<I>, fieldDrops?: TupleDrops<O>,
): O;
export function collectTuple(
  self: Iter<unknown[]>, target: unknown[], records: readonly unknown[], partDrops?: PartDrops, fieldDrops?: PartDrops,
): unknown[] {
  try {
    extendTuple(self, target, records, partDrops, stdAt(SINGLE_FROM_ITER_EXTEND));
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
        extendOne(records[index], place, value, dropItem, stdAt(accepts ? PARTITION_EXTEND_ONE_LEFT : PARTITION_EXTEND_ONE_RIGHT));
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
