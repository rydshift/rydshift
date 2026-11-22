// `Default` of the standard library's iterators: each gives nothing, made as the collection or the
// adapter it is makes one, an adapter of the defaults of the iterators it adapts.
import { ListIter, type Lent } from "../collections/linked-list/records.ts";
import { entriesByValue, keysByValue, valuesByValue, type MapHalf } from "../collections/map-half.ts";
import { DequeIter, type Lending } from "../collections/vec-deque/iter.ts";
import type { Clone, Default } from "../lang/traits.ts";
import { iterator as crossedIterator, pair, same, wideHybrid } from "../num/integer/crossing.ts";
import { cloned, copied, enumerate, enumerateWide, flatten, flattenInto, fuse, fuseFused, rev } from "./adapters.ts";
import type { ArrayIter, ClonedIter, EnumerateIter, FlattenIter, FuseEnd, FuseIter, Holds, Iter, MapIter, RevIter, UncountedIter } from "./iter.ts";
import { ChainIter, RepeatNIter } from "./iter.ts";
import { of, uncounted } from "./sources.ts";

/** A deque's `Iter` or `IterMut`: two empty slices. */
export function defaultDeque<T>(lending: Lending): Default<ArrayIter<T>> {
  return { default: () => new DequeIter<T>([], 0, lending) };
}

/** A list's `Iter`, `IterMut` or `IntoIter`. */
export function defaultList<T>(lent: Lent): Default<ArrayIter<T>> {
  return { default: () => new ListIter<T>([], lent) };
}

/** What a hash table, a set or a heap lends or gives up, and what a tree lends: a listing of nothing. */
export function defaultListed<T>(): Default<ArrayIter<T>> {
  return { default: () => of<T>([]) };
}

/** A tree's range, which knows no length. */
export function defaultRanged<T>(): Default<UncountedIter<T>> {
  return { default: () => uncounted<T>([]) };
}

/** A map's `IntoKeys`: the keys of no entries. */
export function defaultIntoKeys<K, V>(): Default<MapHalf<K, V, K>> {
  return { default: () => keysByValue(entriesByValue<K, V>([])) };
}

/** A map's `IntoValues`: the values of no entries. */
export function defaultIntoValues<K, V>(): Default<MapHalf<K, V, V>> {
  return { default: () => valuesByValue(entriesByValue<K, V>([])) };
}

/** `repeat_n`'s, which holds no value to give: never cloning one, it clones by nothing. */
export function defaultRepeatN<T>(): Default<RepeatNIter<T>> {
  const nothing: Clone<T> = { clone: (value) => value };
  return { default: () => new RepeatNIter<T>(null, nothing) };
}

/** `Chain` of the defaults of both. */
export function defaultChain<T>(first: Default<Iter<T>>, second: Default<Iter<T>>): Default<ChainIter<T>> {
  return {
    default: () => {
      const made = first.default();
      return new ChainIter(made, second.default());
    },
  };
}

export function defaultRev<T>(adapted: Default<Iter<T>>): Default<RevIter<T>> {
  return { default: () => rev(adapted.default()) };
}

/** `Fuse` of what is no `FusedIterator`, which it lets go of once it ends. */
export function defaultFuse<T>(adapted: Default<Iter<T>>): Default<FuseIter<T>> {
  return { default: () => fuse(adapted.default()) };
}

/** `Fuse` of a `FusedIterator`, which it keeps. */
export function defaultFuseFused<T>(adapted: Default<Iter<T>>): Default<FuseIter<T>> {
  return { default: () => fuseFused(adapted.default()) };
}

export function defaultEnumerate<T>(adapted: Default<Iter<T>>): Default<EnumerateIter<T>> {
  return { default: () => enumerate(adapted.default()) };
}

/** `Enumerate` of a crate that holds `usize` as a number or a bigint: its counts crossed out of the runtime. */
export function defaultCrossedEnumerate<T>(adapted: Default<Iter<T>>): Default<MapIter<[number, T], [number | bigint, T]>> {
  return {
    default: () =>
      crossedIterator(enumerate(adapted.default()), (counted: [number, T]): [number | bigint, T] => pair(counted, wideHybrid, same)),
  };
}

/** `Enumerate` of a crate whose `usize` is a bigint. */
export function defaultEnumerateWide<T>(adapted: Default<Iter<T>>): Default<EnumerateIter<T, bigint>> {
  return { default: () => enumerateWide(adapted.default()) };
}

export function defaultCopied<T>(adapted: Default<Iter<T>>): Default<MapIter<T, T>> {
  return { default: () => copied(adapted.default()) };
}

export function defaultCloned<T>(adapted: Default<Iter<T>>, cloneRecord: Clone<T>): Default<ClonedIter<T>> {
  return { default: () => cloned(adapted.default(), cloneRecord) };
}

/** `Flatten` of what gives iterables, its fuse ending as `end` says, each holding as `holds` says. */
export function defaultFlatten<S extends Iterable<U>, U>(adapted: Default<Iter<S>>, end: FuseEnd, holds?: Holds): Default<FlattenIter<S, U>> {
  return { default: () => flatten<S, U>(adapted.default(), end, undefined, holds) };
}

/** `Flatten` of what is an iterator only through `into`. */
export function defaultFlattenInto<S, U>(
  adapted: Default<Iter<S>>,
  end: FuseEnd,
  into: (value: S) => Iterable<U>,
  holds?: Holds,
): Default<FlattenIter<S, U>> {
  return { default: () => flattenInto(adapted.default(), end, into, holds) };
}
