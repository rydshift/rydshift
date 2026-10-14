import type { Clone } from "../lang/traits.ts";
import type { Option } from "../option/index.ts";
import type { Ref } from "../lang/ref.ts";
import { panic } from "../lang/panic.ts";
import { ByRefIter, ChainIter, CycleIter, EnumerateIter, FilterIter, FilterMapIter, FlatMapIter, FlattenIter, FuseIter, InspectIter, Iter, MapIter, MapWhileIter, Peekable, RevIter, ScanIter, SkipIter, SkipWhileIter, StepByIter, TakeIter, TakeWhileIter, ZipIter, isDoubleEnded, type DoubleEndedIter } from "./iter.ts";
import { from } from "./sources.ts";

export function map<T, U>(self: Iter<T>, mapper: (value: T) => U): Iter<U> {
  return new MapIter(self, mapper);
}

export function filter<T>(self: Iter<T>, predicate: (value: T) => boolean, dropItem?: (value: T) => void): Iter<T> {
  return new FilterIter(self, predicate, dropItem);
}

export function filterMap<T, U>(self: Iter<T>, mapper: (value: T) => Option<U>): Iter<U> {
  return new FilterMapIter(self, mapper);
}

export function enumerate<T>(self: Iter<T>): Iter<[number, T]> {
  return new EnumerateIter(self);
}

export function zip<T, U>(self: Iter<T>, other: Iterable<U>): Iter<[T, U]> {
  return new ZipIter(self, from(other));
}

export function chain<T>(self: Iter<T>, other: Iterable<T>): Iter<T> {
  return new ChainIter(self, from(other));
}

export function take<T>(self: Iter<T>, amount: number): Iter<T> {
  return new TakeIter(self, amount);
}

export function skip<T>(self: Iter<T>, amount: number, dropItem?: (value: T) => void): Iter<T> {
  return new SkipIter(self, amount, dropItem);
}

export function takeWhile<T>(self: Iter<T>, predicate: (value: T) => boolean, dropItem?: (value: T) => void): Iter<T> {
  return new TakeWhileIter(self, predicate, dropItem);
}

export function skipWhile<T>(self: Iter<T>, predicate: (value: T) => boolean, dropItem?: (value: T) => void): Iter<T> {
  return new SkipWhileIter(self, predicate, dropItem);
}

export function mapWhile<T, U>(self: Iter<T>, mapper: (value: T) => Option<U>): Iter<U> {
  return new MapWhileIter(self, mapper);
}

export function stepBy<T>(self: Iter<T>, step: number, dropItem?: (value: T) => void): Iter<T> {
  if (!Number.isInteger(step) || step <= 0) {
    panic("assertion failed: step != 0");
  }
  return new StepByIter(self, step, dropItem);
}

export function rev<T>(self: Iter<T>): Iter<T> {
  if (!isDoubleEnded(self)) {
    throw new TypeError("rev requires a DoubleEndedIter");
  }
  return new RevIter(self);
}

export function peekable<T>(self: Iter<T>): Peekable<T> {
  return new Peekable(self);
}

export function flatMap<T, U>(self: Iter<T>, mapper: (value: T) => Iterable<U>): Iter<U> {
  return new FlatMapIter(self, mapper);
}

export function flatten<U>(self: Iter<Iterable<U>>): Iter<U> {
  return new FlattenIter(self);
}

/** `flatten` of items that are iterators only through `into`: options and results. */
export function flattenInto<T, U>(self: Iter<T>, into: (value: T) => Iterable<U>): Iter<U> {
  return new FlattenIter(map(self, into));
}

/** `flat_map` with a closure that gives what is an iterator only through `into`. */
export function flatMapInto<T, V, U>(self: Iter<T>, mapper: (value: T) => V, into: (value: V) => Iterable<U>): Iter<U> {
  return new FlatMapIter(self, (value: T) => into(mapper(value)));
}

export function scan<T, S, U>(self: Iter<T>, state: S, mapper: (state: Ref<S>, value: T) => Option<U>): Iter<U> {
  return new ScanIter(self, state, mapper);
}

export function inspect<T>(self: Iter<T>, inspector: (value: T) => void): Iter<T> {
  return new InspectIter(self, inspector);
}

export function fuse<T>(self: Iter<T>): Iter<T> {
  return new FuseIter(self);
}

export function cycle<T>(self: Iter<T>, cloneRecord: Clone<T>): Iter<T> {
  return new CycleIter(self, cloneRecord);
}

export function cloned<U>(self: Iter<U>, cloneRecord: Clone<U>): Iter<U> {
  return map(self, (value) => cloneRecord.clone(value));
}

export function copied<T>(self: Iter<T>): Iter<T> {
  return self;
}

export function byRef<T>(self: Iter<T>): Iter<T> {
  return new ByRefIter(self);
}
