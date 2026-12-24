import {
	ArrayIter,
	BoxedIter,
	ByRefIter,
	ChainIter,
	type ControlFlow,
	CycleIter,
	FilterIter,
	type FoldCodecs,
	FuseIter,
	InspectIter,
	type Iter,
	Peekable,
	proceed,
	RepeatIter,
	RepeatNIter,
	RevIter,
	SkipIter,
	SkipWhileIter,
	SpliceIter,
	StepByIter,
	SuccessorsIter,
	TakeIter,
	TakeWhileIter,
} from "../iter/iter.ts";
import type { Ordering } from "../cmp/cmp.ts";
import type { Location } from "../lang/location.ts";
import type { StdSite } from "../lang/std-site.ts";
import type { Option } from "../option/option.ts";
import { viewRow } from "../lang/address.ts";
import { givenSome } from "./kept-given.ts";
import { handedCopy } from "./kept-handed.ts";
import { Making, narrowed } from "./kept-holders.ts";

/**
 * What a call gives back as an iterator, each item of a type parameter an impl for every `Cow`
 * keeps the place of what it borrows in made the caller's: those it holds where they lie, in its
 * own slots or in the iterators it adapts, which it reads as it did, so every call it makes of
 * them is the one it made; an iterator whose items code makes as it steps, a closure or an impl of
 * the program's, makes each the caller's as it gives it, through each way it gives one.
 */

/** `iter`, the one handed, as what the call's context names it, an iterator of the caller's items. */
export function givenIterator<T, U, J extends Iter<U> = Iter<U>>(iter: Iter<T>, make: (value: T) => U): J;
export function givenIterator<T, U extends T, J extends Iter<U> = Iter<U>>(iter: Iter<T>, make: (value: T) => U): J {
	const making = new Making(make);
	madeItems(iter, (value: T) => making.of(value));
	return narrowed<unknown, J>(iter, (held): held is J => held === iter);
}

/**
 * `iter`, shared with generic code: a copy of it and of the iterators it adapts, each item made by
 * `make` in the copy, whose rows lie where its own do, so the caller's stays as it holds it.
 */
export function handedIterator<T, H, J extends Iter<H> = Iter<H>>(iter: Iter<T>, make: (value: T) => H): J;
export function handedIterator<T, U extends T, J extends Iter<U> = Iter<U>>(iter: Iter<T>, make: (value: T) => U): J {
	return givenIterator<T, U, J>(copiedIter(iter), make);
}

/** A copy of `iter`, of the same kind, with copies of the rows and iterators `madeItems` writes in. */
function copiedIter<T>(iter: Iter<T>): Iter<T> {
	const copy = handedCopy(iter);
	const row = (values: readonly { readonly value: T }[]) => {
		const copied = values.map((entry) => ({ value: entry.value }));
		viewRow(copied, values, 0);
		return copied;
	};
	if (iter instanceof ArrayIter) {
		Object.assign(copy, { values: row(iter.values) });
	} else if (iter instanceof SpliceIter) {
		Object.assign(copy, { removed: row(iter.removed) });
	} else if (iter instanceof FuseIter) {
		Object.assign(copy, { source: iter.source === null ? null : copiedIter(iter.source) });
	} else if (iter instanceof ChainIter) {
		const first = iter.first === null ? null : copiedIter(iter.first);
		Object.assign(copy, { first, second: iter.second === null ? null : copiedIter(iter.second) });
	} else if (iter instanceof CycleIter) {
		Object.assign(copy, { original: copiedIter(iter.original), running: copiedIter(iter.running) });
	} else if (
		iter instanceof Peekable ||
		iter instanceof BoxedIter ||
		iter instanceof ByRefIter ||
		iter instanceof FilterIter ||
		iter instanceof TakeIter ||
		iter instanceof SkipIter ||
		iter instanceof TakeWhileIter ||
		iter instanceof SkipWhileIter ||
		iter instanceof StepByIter ||
		iter instanceof RevIter ||
		iter instanceof InspectIter
	) {
		Object.assign(copy, { source: copiedIter(iter.source) });
	}
	return copy;
}

/** Each item `iter` holds, or gives as it steps, made by `make`. */
function madeItems<T>(iter: Iter<T>, make: (value: T) => T): undefined {
	if (iter instanceof ArrayIter) {
		iter.values.slice(iter.front, iter.back).forEach((entry) => Object.assign(entry, { value: make(entry.value) }));
	} else if (iter instanceof SpliceIter) {
		iter.removed.slice(iter.nextIndex).forEach((entry) => Object.assign(entry, { value: make(entry.value) }));
	} else if (iter instanceof RepeatIter) {
		Object.assign(iter, { value: make(iter.value) });
	} else if (iter instanceof RepeatNIter) {
		const held = iter.held;
		if (held !== null) iter.held = { value: make(held.value), remaining: held.remaining };
	} else if (iter instanceof SuccessorsIter) {
		const successor = iter.successor;
		iter.pending = givenSome(iter.pending, make);
		Object.assign(iter, { successor: (value: T) => givenSome(successor(value), make) });
	} else if (iter instanceof Peekable) {
		iter.cached = givenSome(iter.cached, make);
		madeItems(iter.source, make);
	} else if (iter instanceof FuseIter) {
		if (iter.source !== null) madeItems(iter.source, make);
	} else if (iter instanceof ChainIter) {
		if (iter.first !== null) madeItems(iter.first, make);
		if (iter.second !== null) madeItems(iter.second, make);
	} else if (iter instanceof CycleIter) {
		madeItems(iter.original, make);
		madeItems(iter.running, make);
	} else if (
		iter instanceof BoxedIter ||
		iter instanceof ByRefIter ||
		iter instanceof FilterIter ||
		iter instanceof TakeIter ||
		iter instanceof SkipIter ||
		iter instanceof TakeWhileIter ||
		iter instanceof SkipWhileIter ||
		iter instanceof StepByIter ||
		iter instanceof RevIter ||
		iter instanceof InspectIter
	) {
		madeItems(iter.source, make);
	} else {
		madeAsGiven(iter, make);
	}
	return undefined;
}

/**
 * `iter`, whose items code makes as it steps, giving each made by `make` through each way it gives
 * one: what a call returns of them, and what it hands the closures it is handed.
 */
function madeAsGiven<T>(iter: Iter<T>, make: (value: T) => T): undefined {
	const madeSome = (value: Option<T>): Option<T> => givenSome(value, make);
	const madeFound = (value: Option<T> | undefined): Option<T> | undefined =>
		value === undefined ? value : madeSome(value);
	const madeFlow = <B>(flow: ControlFlow<B, Option<T>>): ControlFlow<B, Option<T>> =>
		flow.tag === "Continue" ? proceed(madeSome(flow[0])) : flow;
	const judged = <R>(judge: (value: T) => R) => (value: T): R => judge(make(value));
	const next = iter.next.bind(iter);
	const nextBack = iter.nextBack.bind(iter);
	const nth = iter.nth.bind(iter);
	const nthBack = iter.nthBack.bind(iter);
	const last = iter.last.bind(iter);
	const peek = iter.peek.bind(iter);
	const itemAt = iter.itemAt.bind(iter);
	const fold = iter.fold.bind(iter);
	const rfold = iter.rfold.bind(iter);
	const tryFold = iter.tryFold.bind(iter);
	const tryRfold = iter.tryRfold.bind(iter);
	const tryForEach = iter.tryForEach.bind(iter);
	const tryFind = iter.tryFind.bind(iter);
	const tryReduce = iter.tryReduce.bind(iter);
	const ownAll = iter.ownAll.bind(iter);
	const ownAny = iter.ownAny.bind(iter);
	const ownFind = iter.ownFind.bind(iter);
	const ownRfind = iter.ownRfind.bind(iter);
	const ownPosition = iter.ownPosition.bind(iter);
	const ownRposition = iter.ownRposition.bind(iter);
	const ownForEach = iter.ownForEach.bind(iter);
	const ownReduce = iter.ownReduce.bind(iter);
	const ownMaxBy = iter.ownMaxBy.bind(iter);
	const ownMinBy = iter.ownMinBy.bind(iter);
	const ownNthBack = iter.ownNthBack.bind(iter);
	const ownFindMap = iter.ownFindMap.bind(iter);
	iter.next = (site?: StdSite | Location) => madeSome(next(site));
	iter.nextBack = (site?: StdSite | Location) => madeSome(nextBack(site));
	iter.nth = (index: number, dropItem?: (value: T) => void, at?: Location) => madeSome(nth(index, dropItem, at));
	iter.nthBack = (index: number, dropItem?: (value: T) => void, at?: Location) =>
		madeSome(nthBack(index, dropItem, at));
	iter.last = (dropItem?: (value: T) => void, at?: Location) => madeSome(last(dropItem, at));
	iter.peek = () => madeSome(peek());
	iter.itemAt = (index: number) => make(itemAt(index));
	iter.fold = <A>(initial: A, folder: (accumulated: A, value: T) => A, codecs?: FoldCodecs, at?: Location) =>
		fold(initial, (accumulated: A, value: T) => folder(accumulated, make(value)), codecs, at);
	iter.rfold = <A>(initial: A, folder: (accumulated: A, value: T) => A, at?: Location) =>
		rfold(initial, (accumulated: A, value: T) => folder(accumulated, make(value)), at);
	iter.tryFold = <A, B>(
		initial: A,
		folder: (accumulated: A, value: T) => ControlFlow<B, A>,
		codecs?: FoldCodecs,
		at?: Location,
	) => tryFold(initial, (accumulated: A, value: T) => folder(accumulated, make(value)), codecs, at);
	iter.tryRfold = <A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>, at?: Location) =>
		tryRfold(initial, (accumulated: A, value: T) => folder(accumulated, make(value)), at);
	iter.tryForEach = <B>(visitor: (value: T) => ControlFlow<B, undefined>) => tryForEach(judged(visitor));
	iter.tryFind = <B>(predicate: (value: T) => ControlFlow<B, boolean>, dropItem?: (value: T) => void) =>
		madeFlow(tryFind(judged(predicate), dropItem));
	iter.tryReduce = <B>(reducer: (accumulated: T, value: T) => ControlFlow<B, T>) =>
		madeFlow(tryReduce((accumulated: T, value: T) => reducer(make(accumulated), make(value))));
	iter.ownAll = (predicate: (value: T) => boolean, at?: Location) => ownAll(judged(predicate), at);
	iter.ownAny = (predicate: (value: T) => boolean, at?: Location) => ownAny(judged(predicate), at);
	iter.ownFind = (predicate: (value: T) => boolean, at?: Location) => madeFound(ownFind(judged(predicate), at));
	iter.ownRfind = (predicate: (value: T) => boolean, at?: Location) => madeFound(ownRfind(judged(predicate), at));
	iter.ownPosition = (predicate: (value: T) => boolean) => ownPosition(judged(predicate));
	iter.ownRposition = (predicate: (value: T) => boolean) => ownRposition(judged(predicate));
	iter.ownForEach = (visitor: (value: T) => void, at?: Location) => ownForEach(judged(visitor), at);
	iter.ownReduce = (reducer: (accumulated: T, value: T) => T, at?: Location) =>
		madeFound(ownReduce((accumulated: T, value: T) => reducer(make(accumulated), make(value)), at));
	iter.ownMaxBy = (compare: (left: T, right: T) => Ordering) =>
		madeFound(ownMaxBy((left: T, right: T) => compare(make(left), make(right))));
	iter.ownMinBy = (compare: (left: T, right: T) => Ordering) =>
		madeFound(ownMinBy((left: T, right: T) => compare(make(left), make(right))));
	iter.ownNthBack = (index: number, at?: Location) => madeFound(ownNthBack(index, at));
	iter.ownFindMap = <V>(mapper: (value: T) => Option<V>, at?: Location) => ownFindMap(judged(mapper), at);
	// A collect that reuses what it adapts would take its items unmade.
	Object.defineProperty(iter, "inPlace", { get: () => undefined });
	return undefined;
}
