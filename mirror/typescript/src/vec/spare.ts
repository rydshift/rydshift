// The room of a vector past its length, which `spare_capacity_mut` lends and `set_len` takes
// elements from or leaves them in.
import { capacity } from "./capacity.ts";
import { SliceMut } from "./slice-mut.ts";

/** The slots from `start` on, each an element, or `undefined` where none was written. */
interface Spare {
	start: number;
	readonly slots: unknown[];
}

const spares = new WeakMap<object, Spare>();

/** Gives `into`, which takes what `values` holds, the room of it. */
export function spareMoved(values: object, into: object): undefined {
	const held = spares.get(values);
	spares.delete(values);
	if (held === undefined) spares.delete(into);
	else spares.set(into, held);
}

/** The slots of `values` past its length, as many as `length` says. */
function spareOf(values: readonly unknown[], length: number): unknown[] {
	const held = spares.get(values);
	const start = values.length;
	if (held === undefined) {
		const slots = new Array<unknown>(length).fill(undefined);
		spares.set(values, { start, slots });
		return slots;
	}
	const { slots } = held;
	if (held.start < start) slots.splice(0, start - held.start);
	else if (held.start > start) slots.unshift(...new Array<unknown>(held.start - start).fill(undefined));
	held.start = start;
	while (slots.length < length) slots.push(undefined);
	slots.length = length;
	return slots;
}

/** `Vec::spare_capacity_mut`, of a vector that keeps its capacity. */
export function spareCapacityMut<T>(values: T[]): SliceMut<T>;
export function spareCapacityMut(values: unknown[]): SliceMut<unknown> {
	const room = capacity(values) - values.length;
	// No memory is lent for elements of no size, whose room has no end.
	const slots = spareOf(values, Number.isSafeInteger(room) ? room : 0);
	return new SliceMut(slots, 0, slots.length);
}

/** `Vec::set_len`: no element is dropped, and those past the length are what was written there. */
export function setLen<T>(values: T[], length: number): undefined;
export function setLen(values: unknown[], length: number): undefined {
	if (length < values.length) {
		const held = spares.get(values);
		const room = held === undefined ? 0 : held.start + held.slots.length - values.length;
		const slots = spareOf(values, Math.max(0, room));
		slots.unshift(...values.splice(length));
		spares.set(values, { start: length, slots });
	} else if (length > values.length) {
		const added = length - values.length;
		const slots = spareOf(values, Math.max(added, spares.get(values)?.slots.length ?? 0));
		for (const slot of slots.splice(0, added)) values.push(slot);
		spares.set(values, { start: length, slots });
	}
	return undefined;
}
