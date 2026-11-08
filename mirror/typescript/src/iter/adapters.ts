import type { Clone } from "../lang/traits.ts";
import type { Option } from "../option/index.ts";
import type { Ref } from "../lang/ref.ts";
import { LITERAL, panic, withCleanup } from "../lang/panic.ts";
import { stdLocations } from "../lang/std-locations.ts";
import type { Location } from "../lang/location.ts";
import { ByRefIter, ChainIter, CopiedIter, CycleIter, EnumerateIter, FilterIter, FilterMapIter, FlatMapIter, FlattenIter, FuseIter, InspectIter, Iter, MapIter, MapWhileIter, Peekable, RevIter, ScanIter, SkipIter, SkipWhileIter, StepByIter, TakeIter, TakeWhileIter, ZipIter, isDoubleEnded, type DoubleEndedIter, type FuseEnd, type Holds, type Access } from "./iter.ts";
import { from } from "./sources.ts";

/** An iterable the runtime iterates as it is. */
function iterable<V extends Iterable<U>, U>(value: V): Iterable<U> {
  return value;
}

export function map<T, U>(self: Iter<T>, mapper: (value: T) => U): MapIter<T, U> {
  return new MapIter(self, mapper);
}

/** `map` whose mapping closure tracks where the standard library calls it. */
export function mapTracked<T, U>(
  self: Iter<T>, mapper: (value: T, caller: Location, traitCaller: Location) => U,
): MapIter<T, U> {
  const tracked = (value: T, caller: Location): U =>
    mapper(value, caller, stdLocations().library.fnMutCallMut);
  return new MapIter(
    self,
    (value: T): U => tracked(value, stdLocations().iterators.mapClosureCall),
    tracked,
  );
}

export function filter<T>(self: Iter<T>, predicate: (value: T) => boolean, dropItem?: (value: T) => void): FilterIter<T> {
  return new FilterIter(self, predicate, dropItem);
}

export function filterMap<T, U>(self: Iter<T>, mapper: (value: T) => Option<U>): FilterMapIter<T, U> {
  return new FilterMapIter(self, mapper);
}

export function enumerate<T>(self: Iter<T>): EnumerateIter<T> {
  return new EnumerateIter(self, (index: number): number => index);
}

/** `enumerate`, for a crate whose `usize` is a bigint. */
export function enumerateWide<T>(self: Iter<T>): EnumerateIter<T, bigint> {
  return new EnumerateIter(self, BigInt);
}

/** `zip`; a collection `other` is iterated as its Rust type is, which `reading` says how the standard library may read by position. */
export function zip<T, U>(
  self: Iter<T>,
  other: Iterable<U>,
  dropOther?: (value: U) => void,
  reading?: Access,
  dropItem?: (value: T) => void,
): ZipIter<T, U> {
  return new ZipIter(self, from(other, dropOther, reading), dropItem);
}

export function chain<T>(self: Iter<T>, other: Iterable<T>, dropOther?: (value: T) => void, reading?: Access): ChainIter<T> {
  return new ChainIter(self, from(other, dropOther, reading));
}

export function take<T>(self: Iter<T>, amount: number): TakeIter<T> {
  return new TakeIter(self, amount);
}

export function skip<T>(self: Iter<T>, amount: number, dropItem?: (value: T) => void): SkipIter<T> {
  return new SkipIter(self, amount, dropItem);
}

export function takeWhile<T>(self: Iter<T>, predicate: (value: T) => boolean, dropItem?: (value: T) => void): TakeWhileIter<T> {
  return new TakeWhileIter(self, predicate, dropItem);
}

export function skipWhile<T>(self: Iter<T>, predicate: (value: T) => boolean, dropItem?: (value: T) => void): SkipWhileIter<T> {
  return new SkipWhileIter(self, predicate, dropItem);
}

export function mapWhile<T, U>(self: Iter<T>, mapper: (value: T) => Option<U>): MapWhileIter<T, U> {
  return new MapWhileIter(self, mapper);
}

/** A step of zero panics, dropping the source, a parameter of Rust's `StepBy::new`. */
export function stepBy<T>(self: Iter<T>, step: number, dropItem?: (value: T) => void): StepByIter<T> {
  if (!Number.isInteger(step) || step <= 0) {
    withCleanup(() => panic("assertion failed: step != 0", LITERAL, "report", stdLocations().iterators.stepByZero), () => self.drop());
  }
  return new StepByIter(self, step, dropItem);
}

export function rev<T>(self: Iter<T>): RevIter<T> {
  if (!isDoubleEnded(self)) {
    throw new TypeError("rev requires a DoubleEndedIter");
  }
  return new RevIter(self);
}

export function peekable<T>(self: Iter<T>, dropItem?: (value: T) => void): Peekable<T> {
  return new Peekable(self, dropItem);
}

/**
 * `flat_map`; `end` says whether the source is dropped once it ends, and `holds` what each item
 * the mapper gives holds, as Rust's flattening tells from its type.
 */
export function flatMap<T, V extends Iterable<U>, U>(
  self: Iter<T>,
  mapper: (value: T) => V,
  end: FuseEnd,
  dropInner?: (value: U) => void,
  holds?: Holds,
): FlatMapIter<T, V, U> {
  return new FlatMapIter(map(self, mapper), end, iterable<V, U>, dropInner, holds);
}

/**
 * `flatten`; `end` says whether the source is dropped once it ends, and `holds` what each item of
 * the source holds, as Rust's flattening tells from its type.
 */
export function flatten<S extends Iterable<U>, U>(
  self: Iter<S>,
  end: FuseEnd,
  dropInner?: (value: U) => void,
  holds?: Holds,
): FlattenIter<S, U> {
  return new FlattenIter(self, end, iterable<S, U>, dropInner, holds);
}

/** `flatten` of items that are iterators only through `into`: options, results, and values of the program's. */
export function flattenInto<T, U>(self: Iter<T>, end: FuseEnd, into: (value: T) => Iterable<U>, holds?: Holds): FlattenIter<T, U> {
  return new FlattenIter(self, end, into, undefined, holds);
}

/** `flat_map` with a closure that gives what is an iterator only through `into`. */
export function flatMapInto<T, V, U>(
  self: Iter<T>,
  mapper: (value: T) => V,
  end: FuseEnd,
  into: (value: V) => Iterable<U>,
  holds?: Holds,
): FlatMapIter<T, V, U> {
  return new FlatMapIter(map(self, mapper), end, into, undefined, holds);
}

export function scan<T, S, U>(self: Iter<T>, state: S, mapper: (state: S, value: T) => Option<U>, dropState?: (state: S) => void): ScanIter<T, S, U, S> {
  return new ScanIter(self, state, mapper, (borrowed) => borrowed.v, dropState);
}

/** `scan` whose value-like state is borrowed through a runtime reference. */
export function scanRef<T, S, U>(self: Iter<T>, state: S, mapper: (state: Ref<S>, value: T) => Option<U>, dropState?: (state: S) => void): ScanIter<T, S, U, Ref<S>> {
  return new ScanIter(self, state, mapper, (borrowed) => borrowed, dropState);
}

export function inspect<T>(self: Iter<T>, inspector: (value: T) => void): InspectIter<T> {
  return new InspectIter(self, inspector);
}

/** `fuse` of an iterator Rust does not know to be fused: it is dropped when it ends. */
export function fuse<T>(self: Iter<T>): FuseIter<T> {
  return new FuseIter(self, "drops");
}

/** `fuse` of an iterator that is `FusedIterator`, which Rust keeps and asks again. */
export function fuseFused<T>(self: Iter<T>): FuseIter<T> {
  return new FuseIter(self, "keeps");
}

/** `cycle`, given the record of `Clone` of the iterator's type. */
export function cycle<T>(self: Iter<T>, cloneIterator: Clone<Iter<T>>): CycleIter<T> {
  return new CycleIter(cloneIterator.clone(self, stdLocations().iterators.cycleNewClone), self, cloneIterator);
}

export function cloned<U>(self: Iter<U>, cloneRecord: Clone<U>): MapIter<U, U> {
  const trackedMapper = (value: U, at: Location): U => cloneRecord.clone(value, at);
  return new MapIter(
    self,
    (value) => trackedMapper(value, stdLocations().iterators.clonedOptionClone),
    trackedMapper,
  );
}

/** `copied`: each item copied by `copy`, where a copy of it is not the value itself. */
export function copied<T>(self: Iter<T>, copy?: (value: T) => T): MapIter<T, T> {
  return new CopiedIter(self, copy ?? ((value: T) => value));
}

export function byRef<T>(self: Iter<T>): ByRefIter<T> {
  return new ByRefIter(self);
}
