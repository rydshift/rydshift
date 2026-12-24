// The records of `Clone` of the runtime's iterators. The compiler composes them at a clone, from
// the type the iterator is in Rust: each takes the records of what the standard library's
// `Clone` impl of that type asks for, in its order.

import type { Clone } from "../lang/traits.ts";
import type { Option } from "../option/option.ts";
import type { Ref } from "../lang/ref.ts";
import { some, unwrapSome } from "../option/option.ts";
import { cloneEach } from "../vec/element.ts";
import { cloneShared } from "../lang/closure.ts";
import { stdAt } from "../lang/std-site.ts";
import { carryCharacters } from "./character-places.ts";
import {
	ARRAY_INTO_ITER_CLONE_ELEMENT,
	CLONED_OPTION_CLONE,
	CYCLE_CLONE,
	CYCLE_CLONE_ITER,
	ENUMERATE_CLONE,
	FILTER_CLONE,
	FILTER_MAP_CLONE,
	FROM_FN_CLONE,
	INSPECT_CLONE,
	MAP_CLONE,
	MAP_WHILE_CLONE,
	OPTION_CLONE_VALUE,
	PEEKABLE_CLONE,
	REPEAT_CLONE,
	REPEAT_NINNER_CLONE_ELEMENT,
	REV_CLONE,
	SCAN_CLONE,
	SCAN_CLONE_STATE,
	SKIP_CLONE,
	SKIP_WHILE_CLONE,
	STEP_BY_CLONE,
	SUCCESSORS_CLONE,
	TAKE_CLONE,
	TAKE_WHILE_CLONE,
	VEC_CLONE_ELEMENT,
	ZIP_CLONE,
	ZIP_CLONE_B,
} from "../lang/std-locations.ts";
import type { Location } from "../lang/location.ts";
import {
  ArrayIter,
  ChainIter,
  CycleIter,
  EnumerateIter,
  FilterIter,
  FilterMapIter,
  FlatMapIter,
  FlattenIter,
  FromFnIter,
  FuseIter,
  InspectIter,
  type Iter,
  MapIter,
  MapWhileIter,
  Peekable,
  RecordIter,
  RepeatIter,
  RepeatNIter,
  RevIter,
  ScanIter,
  SkipIter,
  SkipWhileIter,
  StepByIter,
  SuccessorsIter,
  TakeIter,
  TakeWhileIter,
  TextIter,
  UncountedIter,
  ZipIter,
  type DoubleEndedIter,
  isPresent,
} from "./iter.ts";

/** A value an iterator holds, if it holds one, cloned by `record`. */
function cloneHeld<V>(record: Clone<V>, held: Option<V>): Option<V> {
  return isPresent(held) ? some(record.clone(unwrapSome<V>(held), stdAt(OPTION_CLONE_VALUE))) : held;
}

/** An iterator an adapter holds, if it holds one, cloned by `record`. */
function cloneInner<T>(record: Clone<Iter<T>>, inner: Iter<T> | null): Iter<T> | null {
  return inner === null ? null : record.clone(inner, stdAt(OPTION_CLONE_VALUE));
}

/** The mapped source a `flat_map` holds, if it holds one, cloned by `record`. */
function cloneMapped<T, V>(record: Clone<MapIter<T, V>>, mapped: MapIter<T, V> | null): MapIter<T, V> | null {
  return mapped === null ? null : record.clone(mapped, stdAt(OPTION_CLONE_VALUE));
}

/** What is left of what a collection gives. What it owns `element` clones in order, as `to_vec` does; what it borrows is shared. */
export function cloneArrayAt<T>(element: Clone<T> | undefined, site: Location | undefined): Clone<ArrayIter<T>> {
  return {
    clone: (iterator) => {
      const left = iterator.values.slice(iterator.front, iterator.back).map((entry) => entry.value);
      const values = element === undefined
        ? left
        : cloneEach(left, (value) => element.clone(value, site), iterator.dropValue);
      // A clone holds a buffer of what it holds, which a `collect` may reuse in place, but is
      // no vector's own `IntoIter`.
      const made = iterator.remade(values);
      made.buffer = iterator.buffer;
      made.cloned = { site, elements: element !== undefined };
      return made;
    },
  };
}

export function cloneArray<T>(element?: Clone<T>): Clone<ArrayIter<T>> {
  return cloneArrayAt(element, undefined);
}

export function cloneVecArray<T>(element: Clone<T>): Clone<ArrayIter<T>> {
  return cloneArrayAt(element, stdAt(VEC_CLONE_ELEMENT));
}

export function cloneRustArray<T>(element: Clone<T>): Clone<ArrayIter<T>> {
  return cloneArrayAt(element, stdAt(ARRAY_INTO_ITER_CLONE_ELEMENT));
}

export function cloneOptionArray<T>(element: Clone<T>): Clone<ArrayIter<T>> {
  return cloneArrayAt(element, stdAt(OPTION_CLONE_VALUE));
}

export function cloneVecDequeArray<T>(element: Clone<T>): Clone<ArrayIter<T>> {
  return cloneArrayAt(element, stdAt(CLONED_OPTION_CLONE));
}

/** What is left of a tree's range: borrowed, and shared. */
export function cloneUncounted<T>(): Clone<UncountedIter<T>> {
  return {
    clone: (iterator) =>
      new UncountedIter(
        iterator.values.slice(iterator.front, iterator.back).map((entry) => entry.value),
        iterator.dropValue,
      ),
  };
}

/** What is left of the characters of a string, which lies where that does. */
export function cloneText<T>(): Clone<TextIter<T>> {
  return {
    clone: (iterator) => {
      const cloned = new TextIter(iterator.items.slice(iterator.front, iterator.back), iterator.widths.slice(iterator.front, iterator.back));
      carryCharacters(iterator, cloned);
      return cloned;
    },
  };
}

/** A text iterator whose pointer-sized item field is mapped into the program's representation. */
export function cloneCrossedText<T, U>(): Clone<MapIter<T, U>> {
  const source: Clone<Iter<T>> = {
    clone: (iterator) => {
      if (!(iterator instanceof TextIter)) throw new TypeError("a crossed text iterator lost its source");
      return cloneText<T>().clone(iterator);
    },
  };
  return cloneMap(source, { clone: (mapper) => mapper });
}

/** A number-counted enumerator whose index is mapped into the program's representation. */
export function cloneCrossedEnumerate<T, U>(source: Clone<Iter<T>>): Clone<MapIter<[number, T], U>> {
  return cloneMap(cloneEnumerate<T>(source), { clone: (mapper) => mapper });
}

/** An iterator of the program's, cloned by its own `Clone`. */
export function cloneRecord<I, T>(inner: Clone<I>): Clone<RecordIter<I, T>> {
  return { clone: (iterator, at) => new RecordIter(inner.clone(iterator.value, at), iterator.record, iterator.dropIterator) };
}

/** `Map<I, F>`: `I: Clone, F: Clone`. */
export function cloneMap<T, U>(source: Clone<Iter<T>>, mapper: Clone<(value: T) => U>): Clone<MapIter<T, U>> {
  return {
    clone: (iterator) => iterator.remapped(
      source.clone(iterator.source, stdAt(MAP_CLONE)),
      mapper.clone(iterator.mapper, stdAt(MAP_CLONE)),
    ),
  };
}

/** `Filter<I, P>`: `I: Clone, P: Clone`. */
export function cloneFilter<T>(source: Clone<Iter<T>>, predicate: Clone<(value: T) => boolean>): Clone<FilterIter<T>> {
  return {
    clone: (iterator) => new FilterIter(source.clone(iterator.source, stdAt(FILTER_CLONE)), predicate.clone(iterator.predicate, stdAt(FILTER_CLONE)), iterator.dropItem),
  };
}

/** `FilterMap<I, F>`: `I: Clone, F: Clone`. */
export function cloneFilterMap<T, U>(
  source: Clone<Iter<T>>,
  mapper: Clone<(value: T) => Option<U>>,
): Clone<FilterMapIter<T, U>> {
  return { clone: (iterator) => new FilterMapIter(source.clone(iterator.source, stdAt(FILTER_MAP_CLONE)), mapper.clone(iterator.mapper, stdAt(FILTER_MAP_CLONE))) };
}

/** `Enumerate<I>`: `I: Clone`. */
export function cloneEnumerate<T, C extends number | bigint = number>(source: Clone<Iter<T>>): Clone<EnumerateIter<T, C>> {
  return {
    clone: (iterator) => {
      const made = new EnumerateIter(source.clone(iterator.source, stdAt(ENUMERATE_CLONE)), iterator.counted);
      made.index = iterator.index;
      return made;
    },
  };
}

/** `Zip<A, B>`: `A: Clone, B: Clone`. */
export function cloneZip<T, U>(left: Clone<Iter<T>>, right: Clone<Iter<U>>): Clone<ZipIter<T, U>> {
  return {
    clone: (iterator) => {
      const made = new ZipIter(
        left.clone(iterator.left, stdAt(ZIP_CLONE)),
        right.clone(iterator.right, stdAt(ZIP_CLONE_B)),
        iterator.dropLeft,
      );
      made.index = iterator.index;
      made.length = iterator.length;
      return made;
    },
  };
}

/** `Chain<A, B>`: `A: Clone, B: Clone`. A half that ended is gone, in the clone too. */
export function cloneChain<T>(first: Clone<Iter<T>>, second: Clone<Iter<T>>): Clone<ChainIter<T>> {
  return {
    clone: (iterator) => new ChainIter(cloneInner(first, iterator.first), cloneInner(second, iterator.second)),
  };
}

/** `Take<I>`: `I: Clone`. */
export function cloneTake<T>(source: Clone<Iter<T>>): Clone<TakeIter<T>> {
  return {
    clone: (iterator) => new TakeIter(source.clone(iterator.source, stdAt(TAKE_CLONE)), iterator.remaining),
  };
}

/** `Skip<I>`: `I: Clone`. */
export function cloneSkip<T>(source: Clone<Iter<T>>): Clone<SkipIter<T>> {
  return {
    clone: (iterator) => new SkipIter(source.clone(iterator.source, stdAt(SKIP_CLONE)), iterator.skipping, iterator.dropItem),
  };
}

/** `TakeWhile<I, P>`: `I: Clone, P: Clone`. */
export function cloneTakeWhile<T>(
  source: Clone<Iter<T>>,
  predicate: Clone<(value: T) => boolean>,
): Clone<TakeWhileIter<T>> {
  return {
    clone: (iterator) => {
      const made = new TakeWhileIter(source.clone(iterator.source, stdAt(TAKE_WHILE_CLONE)), predicate.clone(iterator.predicate, stdAt(TAKE_WHILE_CLONE)), iterator.dropItem);
      made.done = iterator.done;
      return made;
    },
  };
}

/** `SkipWhile<I, P>`: `I: Clone, P: Clone`. */
export function cloneSkipWhile<T>(
  source: Clone<Iter<T>>,
  predicate: Clone<(value: T) => boolean>,
): Clone<SkipWhileIter<T>> {
  return {
    clone: (iterator) => {
      const made = new SkipWhileIter(source.clone(iterator.source, stdAt(SKIP_WHILE_CLONE)), predicate.clone(iterator.predicate, stdAt(SKIP_WHILE_CLONE)), iterator.dropItem);
      made.skipping = iterator.skipping;
      return made;
    },
  };
}

/** `MapWhile<I, P>`: `I: Clone, P: Clone`. */
export function cloneMapWhile<T, U>(
  source: Clone<Iter<T>>,
  mapper: Clone<(value: T) => Option<U>>,
): Clone<MapWhileIter<T, U>> {
  return { clone: (iterator) => new MapWhileIter(source.clone(iterator.source, stdAt(MAP_WHILE_CLONE)), mapper.clone(iterator.mapper, stdAt(MAP_WHILE_CLONE))) };
}

/** `StepBy<I>`: `I: Clone`. */
export function cloneStepBy<T>(source: Clone<Iter<T>>): Clone<StepByIter<T>> {
  return {
    clone: (iterator) => {
      const made = new StepByIter(source.clone(iterator.source, stdAt(STEP_BY_CLONE)), iterator.step, iterator.dropItem);
      made.first = iterator.first;
      return made;
    },
  };
}

/** `Rev<I>`: `I: Clone`. */
export function cloneRev<T>(source: Clone<Iter<T> & DoubleEndedIter<T>>): Clone<RevIter<T>> {
  return { clone: (iterator) => new RevIter(source.clone(iterator.source, stdAt(REV_CLONE))) };
}

/** `FlatMap<I, U, F>`: `I: Clone, F: Clone`, and `U::IntoIter: Clone` for the inner iterators. */
export function cloneFlatMap<T, V, U>(
  source: Clone<Iter<T>>,
  mapper: Clone<(value: T) => V>,
  inner: Clone<Iter<U>>,
): Clone<FlatMapIter<T, V, U>> {
  return {
    clone: (iterator) => {
      const made = new FlatMapIter(
        cloneMapped(cloneMap(source, mapper), iterator.source),
        iterator.end,
        iterator.into,
        iterator.dropInner,
        iterator.holds,
      );
      made.front = cloneInner(inner, iterator.front);
      made.back = cloneInner(inner, iterator.back);
      return made;
    },
  };
}

/** `Flatten<I>`: `I: Clone`, and `U: Clone` for the inner iterators. */
export function cloneFlatten<S, T>(source: Clone<Iter<S>>, inner: Clone<Iter<T>>): Clone<FlattenIter<S, T>> {
  return {
    clone: (iterator) => {
      const made = new FlattenIter(
        cloneInner(source, iterator.source),
        iterator.end,
        iterator.into,
        iterator.dropInner,
        iterator.holds,
      );
      made.front = cloneInner(inner, iterator.front);
      made.back = cloneInner(inner, iterator.back);
      return made;
    },
  };
}

/** `Scan<I, St, F>`: `I: Clone, St: Clone, F: Clone`. */
export function cloneScan<T, S, U, B>(
  source: Clone<Iter<T>>,
  state: Clone<S>,
  mapper: Clone<(state: B, value: T) => Option<U>>,
): Clone<ScanIter<T, S, U, B>> {
  return {
    clone: (iterator) => {
      // Rust's derived clone clones the fields in order: what it adapts, the closure, the state.
      const clonedSource = source.clone(iterator.source, stdAt(SCAN_CLONE));
      const clonedMapper = mapper.clone(iterator.mapper, stdAt(SCAN_CLONE));
      return new ScanIter(
        clonedSource,
        state.clone(iterator.state.v, stdAt(SCAN_CLONE_STATE)),
        clonedMapper,
        iterator.borrow,
        iterator.dropState,
      );
    },
  };
}

/** `Inspect<I, F>`: `I: Clone, F: Clone`. */
export function cloneInspect<T>(source: Clone<Iter<T>>, inspector: Clone<(value: T) => void>): Clone<InspectIter<T>> {
  return { clone: (iterator) => new InspectIter(source.clone(iterator.source, stdAt(INSPECT_CLONE)), inspector.clone(iterator.inspector, stdAt(INSPECT_CLONE))) };
}

/** `Fuse<I>`: `I: Clone`. One that ended holds nothing. */
export function cloneFuse<T>(source: Clone<Iter<T>>): Clone<FuseIter<T>> {
  return { clone: (iterator) => new FuseIter(cloneInner(source, iterator.source), iterator.end, iterator) };
}

/** `Cycle<I>`: `I: Clone`, the original first, then the one running. */
export function cloneCycle<T>(source: Clone<Iter<T>>): Clone<CycleIter<T>> {
  return {
    clone: (iterator) =>
      new CycleIter(
        source.clone(iterator.original, stdAt(CYCLE_CLONE)),
        source.clone(iterator.running, stdAt(CYCLE_CLONE_ITER)),
        iterator.cloneIterator,
      ),
  };
}

/** `Peekable<I>`: `I: Clone`, and the item it peeked at, by `I::Item: Clone`. */
export function clonePeekable<T>(source: Clone<Iter<T>>, item: Clone<T>): Clone<Peekable<T>> {
  return {
    clone: (iterator) => {
      const made = new Peekable(source.clone(iterator.source, stdAt(PEEKABLE_CLONE)), iterator.dropItem);
      made.cached = cloneHeld(item, iterator.cached);
      made.hasCached = iterator.hasCached;
      return made;
    },
  };
}

/** `Successors<T, F>`: `T: Clone, F: Clone`. */
export function cloneSuccessors<T>(
  value: Clone<T>,
  successor: Clone<(value: T) => Option<T>>,
): Clone<SuccessorsIter<T>> {
  return {
    clone: (iterator) =>
      new SuccessorsIter(cloneHeld(value, iterator.pending), successor.clone(iterator.successor, stdAt(SUCCESSORS_CLONE)), iterator.dropValue),
  };
}

/** `FromFn<F>`: `F: Clone`. */
export function cloneFromFn<T>(producer: Clone<() => Option<T>>): Clone<FromFnIter<T>> {
  return { clone: (iterator) => new FromFnIter(producer.clone(iterator.producer, stdAt(FROM_FN_CLONE))) };
}

/** `Repeat<A>`: `A: Clone`. */
export function cloneRepeat<T>(value: Clone<T>): Clone<RepeatIter<T>> {
  return { clone: (iterator) => new RepeatIter(value.clone(iterator.value, stdAt(REPEAT_CLONE)), iterator.cloneRecord) };
}

/** `RepeatN<A>`: `A: Clone`. One that gave its last holds nothing. */
export function cloneRepeatN<T>(value: Clone<T>): Clone<RepeatNIter<T>> {
  return {
    clone: (iterator) => {
      const held = iterator.held;
      return new RepeatNIter(
        held === null ? null : { value: value.clone(held.value, stdAt(REPEAT_NINNER_CLONE_ELEMENT)), remaining: held.remaining },
        iterator.cloneRecord,
        iterator.dropValue,
      );
    },
  };
}

/** `Copied<I>` and `Cloned<I>`: `I: Clone`. The runtime maps each item by a function of its own. */
export function cloneCopied<T>(source: Clone<Iter<T>>): Clone<MapIter<T, T>> {
  return cloneMap(source, cloneShared<(value: T) => T>());
}
