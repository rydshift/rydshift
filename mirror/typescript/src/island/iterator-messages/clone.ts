// The record of `Clone` of a stepped iterator a worker's message made again, which a cycle of it
// holds to start again by: by the runtime's class of each part, as the compiler composes it from
// the iterator's Rust type (`iter/clone.ts`), with what gives up a collection's elements cloned as
// the clone that made it did.
import {
	cloneArrayAt,
	cloneChain,
	cloneCycle,
	cloneFuse,
	clonePeekable,
	cloneRepeat,
	cloneRepeatN,
	cloneRev,
	cloneSkip,
	cloneStepBy,
	cloneTake,
	cloneText,
} from "../../iter/clone.ts";
import {
	ArrayIter,
	BoxedIter,
	ChainIter,
	CycleIter,
	type DoubleEndedIter,
	FuseIter,
	type Iter,
	isDoubleEnded,
	Peekable,
	RepeatIter,
	RepeatNIter,
	RevIter,
	SkipIter,
	StepByIter,
	TakeIter,
	TextIter,
} from "../../iter/iter.ts";
import { panic } from "../../lang/panic.ts";
import type { Clone } from "../../lang/traits.ts";
import { itemClone, type Items } from "./items.ts";

/** A clone of a stepped iterator that yields `items`, whichever of the runtime's it is. */
export function steppedClone<T>(items: Items<T>): Clone<Iter<T>> {
	const record: Clone<Iter<T>> = {
		clone(iterator, at) {
			for (const adapted of items.adapted) {
				const made = adapted.clone(iterator, at);
				if (made !== undefined) return made;
			}
			if (iterator instanceof BoxedIter) return new BoxedIter(record.clone(iterator.source, at));
			if (iterator instanceof ArrayIter) {
				const cloned = iterator.cloned;
				if (cloned === undefined) return panic("rydshift: a worker's message holds a cycle of what no clone made");
				return cloneArrayAt(cloned.elements ? itemClone(items) : undefined, cloned.site).clone(iterator, at);
			}
			if (iterator instanceof TakeIter) return cloneTake(record).clone(iterator, at);
			if (iterator instanceof SkipIter) return cloneSkip(record).clone(iterator, at);
			if (iterator instanceof StepByIter) return cloneStepBy(record).clone(iterator, at);
			if (iterator instanceof RevIter) return cloneRev(reversible).clone(iterator, at);
			if (iterator instanceof Peekable) return clonePeekable(record, itemClone(items)).clone(iterator, at);
			if (iterator instanceof ChainIter) return cloneChain(record, record).clone(iterator, at);
			if (iterator instanceof FuseIter) return cloneFuse(record).clone(iterator, at);
			if (iterator instanceof CycleIter) return cloneCycle(record).clone(iterator, at);
			if (iterator instanceof RepeatIter) return cloneRepeat(itemClone(items)).clone(iterator, at);
			if (iterator instanceof RepeatNIter) return cloneRepeatN(itemClone(items)).clone(iterator, at);
			if (iterator instanceof TextIter) return cloneText<T>().clone(iterator, at);
			return panic("rydshift: a worker's message holds a cycle of an iterator no clone is written of");
		},
	};
	// What a reversed iterator holds steps from the back, as does its clone.
	const reversible: Clone<Iter<T> & DoubleEndedIter<T>> = {
		clone(iterator, at) {
			const made = record.clone(iterator, at);
			return isDoubleEnded(made) ? made : panic("rydshift: a clone of what steps from the back steps from the front alone");
		},
	};
	return record;
}
