// The codecs of the adapters and sources that call a function of the program's, in a worker's
// message: its own state, the function by the codec its type has (a function by its key, a
// closure by its definition and what it captured), then its source. Each is the one adapter of
// its kind among the iterators an `Items` may be made by (`stepped_items.rs`).
import { tracking } from "../../lang/tracked.ts";
import {
	cloneFilter,
	cloneFilterMap,
	cloneFlatMap,
	cloneFlatten,
	cloneFromFn,
	cloneInspect,
	cloneMap,
	cloneMapWhile,
	cloneScan,
	cloneSkipWhile,
	cloneSuccessors,
	cloneTakeWhile,
} from "../../iter/clone.ts";
import {
	FilterIter,
	FilterMapIter,
	FlatMapIter,
	FlattenIter,
	type Flattening,
	FromFnIter,
	type FuseEnd,
	type Holds,
	InspectIter,
	type Iter,
	MapIter,
	MapWhileIter,
	ScanIter,
	SkipWhileIter,
	SuccessorsIter,
	TakeWhileIter,
} from "../../iter/iter.ts";
import { OnceWith, RepeatWith } from "../../iter/with.ts";
import type { Location } from "../../lang/location.ts";
import { panic } from "../../lang/panic.ts";
import type { Ref } from "../../lang/ref.ts";
import type { Clone } from "../../lang/traits.ts";
import type { Option } from "../../option/option.ts";
import { option, type Reader, readU8, type Wire, type Writer, writeU8 } from "../wire.ts";
import { steppedClone } from "./clone.ts";
import { type Adapted, itemClone, type Items } from "./items.ts";
import { steppedIter } from "./stepped.ts";

function unheld(kind: string): never {
	return panic(`rydshift: a worker's message holds as ${kind} an iterator of another kind`);
}

/** The record of `Clone` of a function an adapter calls, which a clone of the adapter clones. */
function callableClone<F>(clone: Clone<F> | undefined): Clone<F> {
	return clone ?? panic("rydshift: a worker's message holds a cycle of a function the compiler kept no clone of");
}

/** Whether `value` is of exactly the class `kind`, and not of one that extends it. */
function exactly(value: object, kind: abstract new (...parts: never[]) => object): boolean {
	return Object.getPrototypeOf(value) === kind.prototype;
}

function writeFlag(writer: Writer, flag: boolean): undefined {
	writeU8(writer, flag ? 1 : 0);
}

function readFlag(reader: Reader): boolean {
	return readU8(reader) === 1;
}

/** `Filter<I, P>`: the predicate, then its source. */
export function filtered<T>(source: Items<T>, predicate: Wire<(value: T) => boolean>, clone: Clone<(value: T) => boolean> | undefined): Adapted<T> {
	const wire = steppedIter(source);
	return {
		holds: (value) => value instanceof FilterIter,
		write(writer, value) {
			if (!(value instanceof FilterIter)) return unheld("a filter");
			predicate.encode(writer, value.predicate);
			wire.encode(writer, value.source);
		},
		read(reader) {
			const made = predicate.decode(reader);
			return new FilterIter(wire.decode(reader), made, source.drop);
		},
		clone: (value, at) => (value instanceof FilterIter ? cloneFilter(steppedClone(source), callableClone(clone)).clone(value, at) : undefined),
	};
}

/** `Inspect<I, F>`: the function it hands each item, then its source. */
export function inspected<T>(source: Items<T>, inspector: Wire<(value: T) => void>, clone: Clone<(value: T) => void> | undefined): Adapted<T> {
	const wire = steppedIter(source);
	return {
		holds: (value) => value instanceof InspectIter,
		write(writer, value) {
			if (!(value instanceof InspectIter)) return unheld("an inspection");
			inspector.encode(writer, value.inspector);
			wire.encode(writer, value.source);
		},
		read(reader) {
			const made = inspector.decode(reader);
			return new InspectIter(wire.decode(reader), made);
		},
		clone: (value, at) => (value instanceof InspectIter ? cloneInspect(steppedClone(source), callableClone(clone)).clone(value, at) : undefined),
	};
}

/** `TakeWhile<I, P>`: whether it has ended, the predicate, then its source. */
export function takenWhile<T>(source: Items<T>, predicate: Wire<(value: T) => boolean>, clone: Clone<(value: T) => boolean> | undefined): Adapted<T> {
	const wire = steppedIter(source);
	return {
		holds: (value) => value instanceof TakeWhileIter,
		write(writer, value) {
			if (!(value instanceof TakeWhileIter)) return unheld("a take while");
			writeFlag(writer, value.done);
			predicate.encode(writer, value.predicate);
			wire.encode(writer, value.source);
		},
		read(reader) {
			const done = readFlag(reader);
			const made = predicate.decode(reader);
			const taken = new TakeWhileIter(wire.decode(reader), made, source.drop);
			taken.done = done;
			return taken;
		},
		clone: (value, at) => (value instanceof TakeWhileIter ? cloneTakeWhile(steppedClone(source), callableClone(clone)).clone(value, at) : undefined),
	};
}

/** `SkipWhile<I, P>`: whether it still skips, the predicate, then its source. */
export function skippedWhile<T>(source: Items<T>, predicate: Wire<(value: T) => boolean>, clone: Clone<(value: T) => boolean> | undefined): Adapted<T> {
	const wire = steppedIter(source);
	return {
		holds: (value) => value instanceof SkipWhileIter,
		write(writer, value) {
			if (!(value instanceof SkipWhileIter)) return unheld("a skip while");
			writeFlag(writer, value.skipping);
			predicate.encode(writer, value.predicate);
			wire.encode(writer, value.source);
		},
		read(reader) {
			const skipping = readFlag(reader);
			const made = predicate.decode(reader);
			const skipped = new SkipWhileIter(wire.decode(reader), made, source.drop);
			skipped.skipping = skipping;
			return skipped;
		},
		clone: (value, at) => (value instanceof SkipWhileIter ? cloneSkipWhile(steppedClone(source), callableClone(clone)).clone(value, at) : undefined),
	};
}

/**
 * `Map<I, F>`: whether the function tracks where the standard library calls it, the function,
 * then its source. A tracked function is made again as `map` of one makes it.
 */
export function mapped<S, T>(
	source: Items<S>,
	mapper: Wire<(value: S) => T>,
	tracked: Wire<(value: S, caller: Location, traitCaller: Location) => T> | undefined,
	clone: Clone<(value: S) => T> | undefined,
): Adapted<T> {
	const wire = steppedIter(source);
	return {
		holds: (value) => value instanceof MapIter && exactly(value, MapIter),
		write(writer, value) {
			if (!(value instanceof MapIter)) return unheld("a map");
			const called = value.called;
			writeFlag(writer, called !== undefined);
			if (called !== undefined) {
				if (tracked === undefined) return panic("rydshift: a worker's message holds a map by a function that tracks its caller, of a type that does not");
				tracked.encode(writer, called);
			} else {
				mapper.encode(writer, value.mapper);
			}
			wire.encode(writer, value.source);
		},
		read(reader): Iter<T> {
			if (readFlag(reader)) {
				if (tracked === undefined) return panic("rydshift: a worker's message holds a map by a function that tracks its caller, of a type that does not");
				const made = tracked.decode(reader);
				return new MapIter(wire.decode(reader), tracking(made));
			}
			const made = mapper.decode(reader);
			return new MapIter(wire.decode(reader), made);
		},
		clone: (value, at) =>
			value instanceof MapIter && exactly(value, MapIter) ? cloneMap(steppedClone(source), callableClone(clone)).clone(value, at) : undefined,
	};
}

/** `FilterMap<I, F>`: the function, then its source. */
export function filterMapped<S, T>(source: Items<S>, mapper: Wire<(value: S) => Option<T>>, clone: Clone<(value: S) => Option<T>> | undefined): Adapted<T> {
	const wire = steppedIter(source);
	return {
		holds: (value) => value instanceof FilterMapIter,
		write(writer, value) {
			if (!(value instanceof FilterMapIter)) return unheld("a filter map");
			mapper.encode(writer, value.mapper);
			wire.encode(writer, value.source);
		},
		read(reader) {
			const made = mapper.decode(reader);
			return new FilterMapIter(wire.decode(reader), made);
		},
		clone: (value, at) => (value instanceof FilterMapIter ? cloneFilterMap(steppedClone(source), callableClone(clone)).clone(value, at) : undefined),
	};
}

/** `MapWhile<I, P>`: the function, then its source. */
export function mappedWhile<S, T>(source: Items<S>, mapper: Wire<(value: S) => Option<T>>, clone: Clone<(value: S) => Option<T>> | undefined): Adapted<T> {
	const wire = steppedIter(source);
	return {
		holds: (value) => value instanceof MapWhileIter,
		write(writer, value) {
			if (!(value instanceof MapWhileIter)) return unheld("a map while");
			mapper.encode(writer, value.mapper);
			wire.encode(writer, value.source);
		},
		read(reader) {
			const made = mapper.decode(reader);
			return new MapWhileIter(wire.decode(reader), made);
		},
		clone: (value, at) => (value instanceof MapWhileIter ? cloneMapWhile(steppedClone(source), callableClone(clone)).clone(value, at) : undefined),
	};
}

/** How a scan lends its state to its function: as its value, or as a reference to it. */
export function scanValue<St>(held: Ref<St>): St {
	return held.v;
}

export function scanReference<St>(held: Ref<St>): Ref<St> {
	return held;
}

/** `Scan<I, St, F>`: the state it keeps, the function, then its source. */
export function scanned<S, St, B, T>(
	source: Items<S>,
	state: Wire<St>,
	mapper: Wire<(state: B, value: S) => Option<T>>,
	borrow: (held: Ref<St>) => B,
	dropState: ((state: St) => void) | undefined,
	stateClone: Clone<St> | undefined,
	clone: Clone<(state: B, value: S) => Option<T>> | undefined,
): Adapted<T> {
	const wire = steppedIter(source);
	return {
		holds: (value) => value instanceof ScanIter,
		write(writer, value) {
			if (!(value instanceof ScanIter)) return unheld("a scan");
			state.encode(writer, value.state.v);
			mapper.encode(writer, value.mapper);
			wire.encode(writer, value.source);
		},
		read(reader) {
			const kept = state.decode(reader);
			const made = mapper.decode(reader);
			return new ScanIter<S, St, T, B>(wire.decode(reader), kept, made, borrow, dropState);
		},
		clone: (value, at) =>
			value instanceof ScanIter
				? cloneScan(
						steppedClone(source),
						stateClone ?? panic("rydshift: a worker's message holds a cycle of a scan whose state the compiler kept no clone of"),
						callableClone(clone),
					).clone(value, at)
				: undefined,
	};
}

/** What a flattening adapter is made again with: how its source ends, and what each item becomes. */
export interface Flattened<S, T> {
	readonly into: (value: S) => Iterable<T>;
	readonly dropInner: ((value: T) => void) | undefined;
	readonly holds: Holds | undefined;
}

/** The ways a flattening adapter's source ends, by the byte each crosses as. */
const ENDS: readonly FuseEnd[] = ["drops", "keeps"];

/** What an item that is iterable becomes as the runtime's `flatten` makes it: itself. */
export function iterableItself<V extends Iterable<U>, U>(value: V): Iterable<U> {
	return value;
}

/** A flattening adapter's own state: how its source ends, its inner iterators at the front and back. */
function writeFlattening<S, T>(writer: Writer, value: Flattening<S, T>, inner: Wire<Iter<T>>): undefined {
	writeU8(writer, ENDS.indexOf(value.end));
	for (const held of [value.front, value.back]) {
		writeFlag(writer, held !== null);
		if (held !== null) inner.encode(writer, held);
	}
}

function readEnd(reader: Reader): FuseEnd {
	return ENDS[readU8(reader)] ?? panic("rydshift: a worker's message holds a flattening of no end there is");
}

function readInner<T>(reader: Reader, inner: Wire<Iter<T>>): Iter<T> | null {
	return readFlag(reader) ? inner.decode(reader) : null;
}

/** `Flatten<I>`: its own state, then its source while it holds one. */
export function flattened<S, T>(source: Items<S>, inner: Items<T>, made: Flattened<S, NoInfer<T>>): Adapted<T> {
	const wire = steppedIter(source);
	const innerWire = steppedIter(inner);
	return {
		holds: (value) => value instanceof FlattenIter,
		write(writer, value) {
			if (!(value instanceof FlattenIter)) return unheld("a flattening");
			writeFlattening(writer, value, innerWire);
			writeFlag(writer, value.source !== null);
			if (value.source !== null) wire.encode(writer, value.source);
		},
		read(reader) {
			const end = readEnd(reader);
			const front = readInner(reader, innerWire);
			const back = readInner(reader, innerWire);
			const held = readFlag(reader) ? wire.decode(reader) : null;
			const flattening = new FlattenIter<S, T>(held, end, made.into, made.dropInner, made.holds);
			flattening.front = front;
			flattening.back = back;
			return flattening;
		},
		clone: (value, at) => (value instanceof FlattenIter ? cloneFlatten(steppedClone(source), steppedClone(inner)).clone(value, at) : undefined),
	};
}

/** `FlatMap<I, U, F>`: its own state, then the map of its source by the function while it holds one. */
export function flatMapped<S, V, T>(
	source: Items<S>,
	mapper: Wire<(value: S) => V>,
	inner: Items<T>,
	made: Flattened<V, NoInfer<T>>,
	clone: Clone<(value: S) => V> | undefined,
): Adapted<T> {
	const wire = steppedIter(source);
	const innerWire = steppedIter(inner);
	return {
		holds: (value) => value instanceof FlatMapIter,
		write(writer, value) {
			if (!(value instanceof FlatMapIter)) return unheld("a flat map");
			writeFlattening(writer, value, innerWire);
			const held: MapIter<S, V> | null = value.source;
			writeFlag(writer, held !== null);
			if (held !== null) {
				mapper.encode(writer, held.mapper);
				wire.encode(writer, held.source);
			}
		},
		read(reader) {
			const end = readEnd(reader);
			const front = readInner(reader, innerWire);
			const back = readInner(reader, innerWire);
			let held: MapIter<S, V> | null = null;
			if (readFlag(reader)) {
				const function_ = mapper.decode(reader);
				held = new MapIter(wire.decode(reader), function_);
			}
			const flattening = new FlatMapIter<S, V, T>(held, end, made.into, made.dropInner, made.holds);
			flattening.front = front;
			flattening.back = back;
			return flattening;
		},
		clone: (value, at) =>
			value instanceof FlatMapIter ? cloneFlatMap(steppedClone(source), callableClone(clone), steppedClone(inner)).clone(value, at) : undefined,
	};
}

/** `FromFn<F>`: the function that makes each item. */
export function fromFn<T>(producer: Wire<() => Option<T>>, clone: Clone<() => Option<T>> | undefined): Adapted<T> {
	return {
		holds: (value) => value instanceof FromFnIter,
		write(writer, value) {
			if (!(value instanceof FromFnIter)) return unheld("a source of a function");
			producer.encode(writer, value.producer);
		},
		read: (reader) => new FromFnIter(producer.decode(reader)),
		clone: (value, at) => (value instanceof FromFnIter ? cloneFromFn(callableClone(clone)).clone(value, at) : undefined),
	};
}

/** `Successors<T, F>`: the item it gives next, where it has one, then the function that makes each from the last. */
export function successors<T>(items: Items<T>, successor: Wire<(value: T) => Option<T>>, clone: Clone<(value: T) => Option<T>> | undefined): Adapted<T> {
	const pending = option(items.wire);
	return {
		holds: (value) => value instanceof SuccessorsIter,
		write(writer, value) {
			if (!(value instanceof SuccessorsIter)) return unheld("a source of successors");
			pending.encode(writer, value.pending);
			successor.encode(writer, value.successor);
		},
		read(reader) {
			const next = pending.decode(reader);
			return new SuccessorsIter(next, successor.decode(reader), items.drop);
		},
		clone: (value, at) => (value instanceof SuccessorsIter ? cloneSuccessors(itemClone(items), callableClone(clone)).clone(value, at) : undefined),
	};
}

/** `OnceWith<F>`: the function that makes its item, while it has not been called. */
export function onceWith<T>(make: Wire<() => T>, clone: Clone<() => T> | undefined): Adapted<T> {
	return {
		holds: (value) => value instanceof OnceWith,
		write(writer, value) {
			if (!(value instanceof OnceWith)) return unheld("a source once of a function");
			const held = value.make;
			writeFlag(writer, held !== null);
			if (held !== null) make.encode(writer, held);
		},
		read: (reader) => new OnceWith(readFlag(reader) ? make.decode(reader) : null),
		clone: (value, at) => {
			if (!(value instanceof OnceWith)) return undefined;
			const held = value.make;
			return new OnceWith(held === null ? null : callableClone(clone).clone(held, at));
		},
	};
}

/** `RepeatWith<F>`: the function that makes each item. */
export function repeatWith<T>(make: Wire<() => T>, clone: Clone<() => T> | undefined): Adapted<T> {
	return {
		holds: (value) => value instanceof RepeatWith,
		write(writer, value) {
			if (!(value instanceof RepeatWith)) return unheld("a source again of a function");
			make.encode(writer, value.make);
		},
		read: (reader) => new RepeatWith(make.decode(reader)),
		clone: (value, at) => (value instanceof RepeatWith ? new RepeatWith(callableClone(clone).clone(value.make, at)) : undefined),
	};
}
