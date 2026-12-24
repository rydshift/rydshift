// An atomic, a `OnceCell` or `OnceLock`, and a `Mutex` or `RwLock` lent to an island are each one
// cell whose value is in the island while it is lent (`wire/cells/` of the island's codec), as a
// `Cell` and a `RefCell` are (`cells.ts`). An atomic reads and stores its value there, and changes
// it where it is still the value it read; a once cell reads what it holds once it holds one, which
// never changes while it is lent, and sets it only where it holds none; a lock is taken there, by
// waiting where a thread of the island's holds it, with its value for as long as it is held.

import { AtomicCell, type AtomicLink } from "../sync/atomic/atomic.ts";
import { type OnceLink, OnceCell, type Kind } from "../cell/once.ts";
import { type LockLink, Mutex, RwLock } from "../sync/sync.ts";
import type { Island } from "./island.ts";
import {
	acted,
	BORROW,
	GET,
	type Borrowed,
	cellsOf,
	CLEAR_POISON,
	EXCHANGE,
	isMoving,
	KEEP,
	LEAVE,
	Linked,
	linkedIn,
	linkValue,
	LOCK,
	nothing,
	numberOf,
	POISONED,
	PUT,
	READ,
	RELEASE,
	RETAIN,
	SET,
	share,
	TAKE,
	unlinkValue,
} from "./cells.ts";
import { begin } from "./island.ts";
import { LINKED } from "./linked-cells.ts";
import { celled } from "./held-wires.ts";
import { moved, type Reader, readI8, readU64, readU8, type Wire, type Writer, writeI32, writeI8, writeU64, writeU8 } from "./wire.ts";

class LinkedAtomic<T> extends Linked<T, AtomicCell<T>> implements AtomicLink<T> {
	link(): undefined {
		this.live = true;
		this.cell.link = this;
		linkValue(this, this.cell);
	}

	exchange(current: T, replacement: T): { readonly exchanged: boolean; readonly value: T } {
		const { value } = this;
		const exchange = acted(this.cells, this.number, EXCHANGE, (writer) => {
			value.encode(writer, current);
			value.encode(writer, replacement);
		}, (reader) => ({ exchanged: readU8(reader) === 1, value: value.decode(reader) }));
		if (exchange !== undefined) return exchange.answer;
		// The loan ended, and the value came home as the atomic's own.
		const held = this.cell.value;
		if (held !== current) return { exchanged: false, value: held };
		this.cell.value = replacement;
		return { exchanged: true, value: held };
	}

	home(reader: Reader): undefined {
		this.live = false;
		this.cell.link = undefined;
		unlinkValue(this.cell, this.value.decode(reader));
	}
}

/** The codec of an atomic whose value crosses by `value`, made an atomic as the program makes one by `make`. */
export function linkedAtomic<T>(island: Island, value: Wire<T>, make: (value: T) => AtomicCell<T>): Wire<AtomicCell<T>> {
	return {
		encode(writer, held) {
			if (isMoving(writer)) {
				writeU64(writer, 0n);
				return value.encode(writer, held.value);
			}
			const cells = cellsOf(island);
			const known = linkedIn(cells, held);
			const linked = known instanceof LinkedAtomic ? known : new LinkedAtomic(cells, numberOf(cells), held, value);
			return share(writer, cells, held, linked, () => moved(writer, () => value.encode(writer, held.value)));
		},
		decode(reader) {
			const number = readU64(reader);
			if (number === 0n) return make(value.decode(reader));
			reader.parts += 1;
			const cells = cellsOf(island);
			const known = cells.numbered.get(number)?.deref();
			if (known instanceof LinkedAtomic) return known.cell;
			// The value is the island's to give, as the atomic is read; its operations are those
			// of an atomic of what it holds.
			const made: AtomicCell<T> = Object.create(AtomicCell.prototype);
			Object.defineProperty(made, "operations", { get: () => make(made.value).operations });
			const linked = new LinkedAtomic(cells, number, made, value);
			LINKED.set(made, linked);
			linked.link();
			return made;
		},
	};
}

/** The slot of a once cell, as it holds a value or none. */
type Slot<T> = OnceCell<T>["slot"];

class LinkedOnce<T> extends Linked<T, OnceCell<T>> implements OnceLink<T> {
	/** What it holds, once it holds a value, which never changes while it is lent. */
	private held: Slot<T> | undefined;

	link(): undefined {
		this.live = true;
		this.cell.link = this;
		Object.defineProperty(this.cell, "slot", {
			configurable: true,
			enumerable: true,
			get: (): Slot<T> => this.slot(),
			set: nothing,
		});
	}

	private slot(): Slot<T> {
		if (this.held !== undefined) return this.held;
		const { value } = this;
		// The loan ending reads the slot home, as the cell's own.
		const read = acted(this.cells, this.number, GET, undefined, (reader): Slot<T> => {
			if (readU8(reader) === 0) return { full: false };
			reader.showing += 1;
			return { full: true, value: value.decode(reader) };
		});
		if (read === undefined) return this.cell.slot;
		if (read.answer.full) this.held = read.answer;
		return read.answer;
	}

	set(held: T): boolean {
		const { value } = this;
		const set = acted(this.cells, this.number, SET, (writer) => value.encode(writer, held), (reader) => readU8(reader) === 1);
		if (set === undefined) {
			if (this.cell.slot.full) return false;
			this.cell.slot = { full: true, value: held };
			return true;
		}
		if (set.answer) this.held = { full: true, value: held };
		return set.answer;
	}

	home(reader: Reader): undefined {
		this.live = false;
		this.held = undefined;
		this.cell.link = undefined;
		const slot: Slot<T> = readU8(reader) === 1 ? { full: true, value: this.value.decode(reader) } : { full: false };
		Object.defineProperty(this.cell, "slot", { configurable: true, enumerable: true, writable: true, value: slot });
	}
}

/** Writes what a once cell holds: whether it holds a value, then the value. */
function writeSlot<T>(writer: Writer, slot: Slot<T>, value: Wire<T>): undefined {
	writeU8(writer, slot.full ? 1 : 0);
	if (slot.full) value.encode(writer, slot.value);
}

/** The codec of a `OnceCell` or a `OnceLock` whose value crosses by `value`. */
export function linkedOnce<T>(island: Island, plain: Wire<T>, kind: Kind): Wire<OnceCell<T>> {
	const value = celled(island, plain, false);
	const movingValue = celled(island, plain, true);
	return {
		encode(writer, held) {
			if (isMoving(writer)) {
				writeU64(writer, 0n);
				return writeSlot(writer, held.slot, movingValue);
			}
			const cells = cellsOf(island);
			const known = linkedIn(cells, held);
			const linked = known instanceof LinkedOnce ? known : new LinkedOnce(cells, numberOf(cells), held, value);
			return share(writer, cells, held, linked, () => moved(writer, () => writeSlot(writer, held.slot, value)));
		},
		decode(reader) {
			const number = readU64(reader);
			if (number === 0n) {
				return new OnceCell<T>(readU8(reader) === 1 ? { full: true, value: value.decode(reader) } : { full: false }, kind);
			}
			reader.parts += 1;
			const cells = cellsOf(island);
			const known = cells.numbered.get(number)?.deref();
			if (known instanceof LinkedOnce) return known.cell;
			const made = new OnceCell<T>({ full: false }, kind);
			const linked = new LinkedOnce(cells, number, made, value);
			LINKED.set(made, linked);
			linked.link();
			return made;
		},
	};
}

/**
 * A lock with a number. The program has its value while it holds it exclusively, and reads a copy
 * of it while it reads it; one lent while the program reads it is the program's until it no longer
 * does, as a `RefCell` lent while it is borrowed is.
 */
class LinkedLock<T, Kind extends Mutex<T> | RwLock<T>> extends Linked<T, Kind> implements LockLink, Borrowed {
	within: bigint | undefined;
	private lends = false;

	link(): undefined {
		this.live = true;
		this.cell.link = this;
		this.lends = readers(this.cell) > 0;
		if (this.lends || exclusive(this.cell)) this.cells.borrowed.add(this);
	}

	take(wait: boolean): boolean {
		const { cell, value } = this;
		const taken = acted(this.cells, this.number, wait ? LOCK : TAKE, undefined, (reader) => {
			if (!wait && readU8(reader) === 0) return false;
			cell.poisoned = readU8(reader) === 1;
			cell.value = value.decode(reader);
			return true;
		});
		if (taken === undefined) return true;
		if (taken.answer) this.cells.borrowed.add(this);
		return taken.answer;
	}

	read(wait: boolean): boolean {
		const { cell, value } = this;
		// What a read of the program's reads is what every other reads while it lasts.
		if (readers(cell) > 0) {
			acted(this.cells, this.number, RETAIN, undefined, nothing);
			return true;
		}
		const read = acted(this.cells, this.number, wait ? READ : BORROW, undefined, (reader) => {
			if (!wait && readU8(reader) === 0) return false;
			cell.poisoned = readU8(reader) === 1;
			reader.showing += 1;
			cell.value = value.decode(reader);
			return true;
		});
		return read === undefined || read.answer;
	}

	released(): undefined {
		acted(this.cells, this.number, RELEASE, undefined, nothing);
		if (this.live && this.lends && readers(this.cell) === 0) this.keep();
	}

	put(poisons: boolean): undefined {
		this.cells.borrowed.delete(this);
		const { cell, value } = this;
		const put = acted(this.cells, this.number, PUT, (writer) => {
			value.encode(writer, cell.value);
			writeU8(writer, poisons ? 1 : 0);
		}, nothing);
		if (put === undefined && poisons) cell.poisoned = true;
	}

	poisoned(): boolean {
		const asked = acted(this.cells, this.number, POISONED, undefined, (reader) => readU8(reader) === 1);
		return asked === undefined ? this.cell.poisoned : asked.answer;
	}

	clearPoison(): undefined {
		if (acted(this.cells, this.number, CLEAR_POISON, undefined, nothing) === undefined) this.cell.poisoned = false;
	}

	/** Gives the island the value it was lent. */
	private keep(): undefined {
		this.lends = false;
		this.cells.borrowed.delete(this);
		const writer = begin();
		writer.handing = true;
		this.value.encode(writer, this.cell.value);
		acted(this.cells, this.number, KEEP, undefined, nothing);
	}

	override handOver(): undefined {
		if (this.cells.borrowed.has(this)) this.leave();
	}

	leave(): undefined {
		if (this.lends) return this.keep();
		this.cells.borrowed.delete(this);
		acted(this.cells, this.number, LEAVE, (writer) => this.value.encode(writer, this.cell.value), nothing);
	}

	home(reader: Reader): undefined {
		this.live = false;
		this.lends = false;
		this.cells.borrowed.delete(this);
		const { cell } = this;
		cell.link = undefined;
		held(cell, readI8(reader));
		cell.poisoned = readU8(reader) === 1;
		// A lock the program holds still has its value already.
		if (readU8(reader) === 1) cell.value = this.value.decode(reader);
	}
}

function readers<T>(lock: Mutex<T> | RwLock<T>): number {
	return lock instanceof RwLock ? lock.readers : 0;
}

function exclusive<T>(lock: Mutex<T> | RwLock<T>): boolean {
	return lock instanceof RwLock ? lock.writing : lock.locked;
}

/** How the program holds `lock`, as both sides write a lock that moves: read (1), exclusively (-1) or not. */
function stateOf<T>(lock: Mutex<T> | RwLock<T>): number {
	if (exclusive(lock)) return -1;
	return readers(lock) > 0 ? 1 : 0;
}

/** Holds `lock` as an island left it: by a guard it never dropped. */
function held<T>(lock: Mutex<T> | RwLock<T>, state: number): undefined {
	if (lock instanceof Mutex) {
		if (state !== 0) lock.locked = true;
		return;
	}
	if (state > 0) lock.readers += 1;
	if (state < 0) lock.writing = true;
}

/** Writes what a lock lent holds: the value where the program does not hold it, as it is while it reads it. */
function lent<T>(writer: Writer, lock: Mutex<T> | RwLock<T>, value: Wire<T>): undefined {
	const state = stateOf(lock);
	writeI32(writer, state < 0 ? -1 : readers(lock));
	writeU8(writer, lock.poisoned ? 1 : 0);
	if (state < 0) return;
	if (state === 0) return moved(writer, () => value.encode(writer, lock.value));
	const { lending } = writer;
	writer.lending = Math.max(lending, 1);
	value.encode(writer, lock.value);
	writer.lending = lending;
}

/**
 * The codec of a lock made by `make`, whose value crosses by `value`; `blank` makes one whose value
 * the island has.
 */
function linkedLock<T, Kind extends Mutex<T> | RwLock<T>>(
	island: Island,
	plain: Wire<T>,
	make: (held: T) => Kind,
	blank: () => Kind,
): Wire<Kind> {
	const value = celled(island, plain, false);
	const movingValue = celled(island, plain, true);
	return {
		encode(writer, lock) {
			if (isMoving(writer)) {
				writeU64(writer, 0n);
				writeI8(writer, lock instanceof Mutex ? Math.abs(stateOf(lock)) : stateOf(lock));
				writeU8(writer, lock.poisoned ? 1 : 0);
				return movingValue.encode(writer, lock.value);
			}
			const cells = cellsOf(island);
			const known = linkedIn(cells, lock);
			const linked = known instanceof LinkedLock ? known : new LinkedLock<T, Kind>(cells, numberOf(cells), lock, value);
			if (!writer.handing) linked.within = writer.sharing;
			return share(writer, cells, lock, linked, () => lent(writer, lock, value));
		},
		decode(reader) {
			const number = readU64(reader);
			if (number === 0n) {
				const state = readI8(reader);
				const poisoned = readU8(reader) === 1;
				const made = make(value.decode(reader));
				made.poisoned = poisoned;
				held(made, state);
				return made;
			}
			reader.parts += 1;
			const cells = cellsOf(island);
			const known = cells.numbered.get(number)?.deref();
			if (known instanceof LinkedLock) return known.cell;
			const made = blank();
			const linked = new LinkedLock<T, Kind>(cells, number, made, value);
			LINKED.set(made, linked);
			linked.link();
			return made;
		},
	};
}

export function linkedMutex<T>(island: Island, value: Wire<T>): Wire<Mutex<T>> {
	return linkedLock(
		island,
		value,
		(held: T) => new Mutex(held),
		(): Mutex<T> => Object.assign(Object.create(Mutex.prototype), { locked: false, poisoned: false }),
	);
}

export function linkedRwLock<T>(island: Island, value: Wire<T>): Wire<RwLock<T>> {
	return linkedLock(
		island,
		value,
		(held: T) => new RwLock(held),
		(): RwLock<T> => Object.assign(Object.create(RwLock.prototype), { readers: 0, writing: false, poisoned: false }),
	);
}
