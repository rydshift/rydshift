// A `Cell` or a `RefCell` lent to an island, or inside an allocation it shares with the program, is
// one cell whose value is in the island (`wire/cells.rs` of the island's codec). The program's own
// cell names it by a number, and asks the island for each read and write while it is linked: a
// `Cell` through its property `value`, which is a plain one again once the loan is over, and a
// `RefCell` as it is borrowed, so what a borrow reads is one object for as long as the borrow lasts.
// What a lent cell holds comes back among the news an island leaves, which are read after each call.
//
// A `RefCell` lent while the program borrows it lends what it holds as it is, its cells by numbers
// of their own, until the last of those borrows is over: the value is the island's cell's then.

import { Cell, type CellLink, RefCell } from "../cell/cell.ts";
import { ask, begin, entryName, type Instance, type Island } from "./island.ts";
import { celled } from "./held-wires.ts";
import { LINKED } from "./linked-cells.ts";
import {
	finish,
	lentPlaces,
	type LentPlaces,
	moved,
	NOTHING_LENT,
	type Reader,
	readI8,
	readU32,
	readU64,
	readU8,
	type Wire,
	type Writer,
	writeI32,
	writeI8,
	writeU32,
	writeU64,
	writeU8,
} from "./wire.ts";

/** What the program asks of a cell, as the island's support numbers it. */
export const GET = 0;
export const SET = 1;
export const LEAVE = 2;
export const BORROW = 3;
export const RETAIN = 4;
export const RELEASE = 5;
export const TAKE = 6;
export const PUT = 7;
export const KEEP = 8;
export const EXCHANGE = 9;
export const LOCK = 10;
export const READ = 11;
export const POISONED = 12;
export const CLEAR_POISON = 13;
/** Where the cell is, for another crate's island it is lent to while it is in this one's. */
export const WHERE = 16;
type Act =
	| typeof GET | typeof SET | typeof LEAVE | typeof BORROW | typeof RETAIN | typeof RELEASE | typeof TAKE | typeof PUT
	| typeof KEEP | typeof EXCHANGE | typeof LOCK | typeof READ | typeof POISONED | typeof CLEAR_POISON | typeof WHERE;

/** A cell of the program's with a number, whether or not its value is in the island now. */
export interface Numbered {
	readonly number: bigint;
	readonly cells: Cells;
	/** Whether the value is in the island now. */
	live: boolean;
	/** Whether the value comes home once the loan is over, which it does not of a shared allocation. */
	loaned: boolean;
	/** Takes back what the cell holds, read of the news. */
	home(reader: Reader): undefined;
}

/** A cell in an island whose value the program has for as long as it borrows it. */
export interface Borrowed extends Numbered {
	/** The link of the shared allocation it is in, if any. */
	within: bigint | undefined;
	/** Gives the island the value of a cell the program leaked its borrow of. */
	leave(): undefined;
}

/** The cells one island's crate reaches by number. */
export class Cells {
	readonly numbered = new Map<bigint, WeakRef<Numbered>>();
	/** The number of the next cell the program lends; 0 is one that moves. */
	next = 1n;
	/** How many lent cells have not come home. */
	lent = 0;
	/** The `RefCell`s whose values the program has for as long as it borrows them. */
	readonly borrowed = new Set<Borrowed>();
	/** What was lent to change and goes home once what borrows it is gone (`going-home.ts`). */
	readonly going = new Set<Numbered>();
	/** What the call that lent each value that comes home lent beside it, by the value's number. */
	readonly lentBeside = new Map<bigint, LentPlaces>();
	/** Forgets the number of each cell nothing reaches. */
	readonly forgotten = new FinalizationRegistry((number: bigint) => {
		if (this.numbered.get(number)?.deref() === undefined) this.numbered.delete(number);
	});

	constructor(readonly island: Island) {}

	/** Reads the news: each cell that came home, and what it holds. */
	settle(): undefined {
		const reader = ask(this.island, entryName(this.island, "cell_news"), begin());
		while (reader.at < reader.bytes.length) {
			const number = readU64(reader);
			const numbered = this.numbered.get(number)?.deref();
			if (numbered === undefined) throw new Error("an island sent home a cell the program never lent it");
			this.lent -= 1;
			numbered.loaned = false;
			reader.lent = this.lentBeside.get(number) ?? NOTHING_LENT;
			this.lentBeside.delete(number);
			numbered.home(reader);
		}
	}
}

const CELLS = new WeakMap<Instance, Map<string, Cells>>();

export function cellsOf(island: Island): Cells {
	let crates = CELLS.get(island.instance);
	if (crates === undefined) {
		const made = new Map<string, Cells>();
		crates = made;
		CELLS.set(island.instance, made);
		island.instance.settle = () => {
			for (const cells of made.values()) if (cells.lent > 0) cells.settle();
			return undefined;
		};
	}
	let cells = crates.get(island.key);
	if (cells === undefined) {
		cells = new Cells(island);
		crates.set(island.key, cells);
	}
	return cells;
}

/** Asks the island `act` of a cell, with what `write` writes, and reads its answer by `read`. */
export function acted<Answer>(
	cells: Cells,
	number: bigint,
	act: Act,
	write: ((writer: Writer) => void) | undefined,
	read: (reader: Reader) => Answer,
): { answer: Answer } | undefined {
	const writer = begin();
	writeU64(writer, number);
	writeU8(writer, act);
	write?.(writer);
	const reader = ask(cells.island, entryName(cells.island, "cell_act"), writer);
	if (readU8(reader) === 0) {
		// The loan ended within the call that is running, and its value waits among the news.
		cells.settle();
		return undefined;
	}
	const answer = read(reader);
	finish(reader);
	return { answer };
}

/** What every kind of cell is to an island: the number, and whether the value is there now. */
export abstract class Linked<T, Kind extends object> implements Numbered {
	live = false;
	loaned = false;

	constructor(
		readonly cells: Cells,
		readonly number: bigint,
		readonly cell: Kind,
		readonly value: Wire<T>,
	) {
		cells.numbered.set(number, new WeakRef(this));
		cells.forgotten.register(this, number);
	}

	abstract home(reader: Reader): undefined;

	/** Has the cell ask the island for what it holds. */
	abstract link(): undefined;

	/** Gives the island the value of a cell the program borrows, which is the island's from now on. */
	handOver(): undefined {
		return undefined;
	}
}

export function nothing(): undefined {
	return undefined;
}

class LinkedCell<T> extends Linked<T, Cell<T>> {
	/** Has the cell ask the island for its value. */
	link(): undefined {
		this.live = true;
		linkValue(this, this.cell);
	}

	home(reader: Reader): undefined {
		this.live = false;
		unlinkValue(this.cell, this.value.decode(reader));
	}
}

/** Has `cell`'s property `value` read and write what the island holds while `linked` is live. */
export function linkValue<T>(linked: Linked<T, { value: T }>, cell: { value: T }): undefined {
	Object.defineProperty(cell, "value", {
		configurable: true,
		enumerable: true,
		get: (): T => {
			const read = acted(linked.cells, linked.number, GET, undefined, (reader) => linked.value.decode(reader));
			// The loan ended, and the value came home as the cell's own.
			return read === undefined ? cell.value : read.answer;
		},
		set: (value: T) => {
			const written = acted(linked.cells, linked.number, SET, (writer) => linked.value.encode(writer, value), nothing);
			if (written === undefined) cell.value = value;
		},
	});
}

/** Makes `cell`'s property `value` its own again, holding `value`. */
export function unlinkValue<T>(cell: { value: T }, value: T): undefined {
	Object.defineProperty(cell, "value", { configurable: true, enumerable: true, writable: true, value });
}

class LinkedRefCell<T> extends Linked<T, RefCell<T>> implements CellLink, Borrowed {
	within: bigint | undefined;
	/** Whether the value was lent as it is, and is the program's until its last borrow is over. */
	private lends = false;

	link(): undefined {
		this.live = true;
		this.cell.link = this;
		this.lends = this.cell.sharedBorrows > 0;
		if (this.lends || this.cell.mutableBorrowed) this.cells.borrowed.add(this);
	}

	borrowed(): boolean {
		const { cell } = this;
		// What a shared borrow of the program's reads is what every other reads while it lasts.
		if (cell.sharedBorrows > 0) {
			acted(this.cells, this.number, RETAIN, undefined, nothing);
			return true;
		}
		return this.begun(BORROW);
	}

	taken(): boolean {
		const taken = this.begun(TAKE);
		if (taken && this.live) this.cells.borrowed.add(this);
		return taken;
	}

	/** Begins a borrow with the value as the island has it: false where one it made prevents it. */
	private begun(act: typeof BORROW | typeof TAKE): boolean {
		const begun = acted(this.cells, this.number, act, undefined, (reader) => {
			if (readU8(reader) === 0) return false;
			if (act === BORROW) reader.showing += 1;
			this.cell.value = this.value.decode(reader);
			return true;
		});
		if (begun !== undefined) return begun.answer;
		const { cell } = this;
		return !cell.mutableBorrowed && (act === BORROW || cell.sharedBorrows === 0);
	}

	released(): undefined {
		acted(this.cells, this.number, RELEASE, undefined, nothing);
		if (this.live && this.lends && this.cell.sharedBorrows === 0) this.keep();
	}

	put(): undefined {
		this.cells.borrowed.delete(this);
		acted(this.cells, this.number, PUT, (writer) => this.value.encode(writer, this.cell.value), nothing);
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
		this.cell.link = undefined;
		applied(this.cell, readI8(reader));
		// A mutable borrow the program still holds has the value already.
		if (readU8(reader) === 1) this.cell.value = this.value.decode(reader);
	}
}

/** Borrows `cell` as an island left it: by a guard it never dropped. */
function applied<T>(cell: RefCell<T>, state: number): undefined {
	if (state > 0) cell.sharedBorrows += 1;
	if (state < 0) cell.mutableBorrowed = true;
}

/**
 * Gives the island the value of each cell in the allocation `link` names that the program leaked a
 * borrow of, which it does once it has no reference to the allocation.
 */
export function abandon(island: Island, link: bigint): undefined {
	const cells = CELLS.get(island.instance)?.get(island.key);
	if (cells === undefined) return;
	for (const borrowed of [...cells.borrowed]) if (borrowed.within === link) borrowed.leave();
}

/** How `cell` is borrowed, as both sides write one that moves. */
function stateOf<T>(cell: RefCell<T>): number {
	if (cell.mutableBorrowed) return -1;
	return cell.sharedBorrows > 0 ? 1 : 0;
}

/** What `cell` is to the crate of `cells`, which is the one its value is in while it is in any. */
export function linkedIn(cells: Cells, cell: object): Numbered | undefined {
	const linked = LINKED.get(cell);
	return linked === undefined || linked.cells === cells ? linked : undefined;
}

/**
 * Writes `cell` as one the island then shares with the program: its number, whether that is new to
 * the island, and what it holds where it is.
 */
export function share<T, Kind extends object>(
	writer: Writer,
	cells: Cells,
	cell: Kind,
	linked: Linked<T, Kind>,
	hold: () => void,
): undefined {
	const elsewhere = LINKED.get(cell);
	if (elsewhere !== undefined && elsewhere.cells !== cells && elsewhere.live) {
		if (writer.handing) throw new Error("a cell another crate's island holds was handed over to this one's");
		return lentElsewhere(writer, linked.number, elsewhere);
	}
	if (writer.handing) return handed(linked);
	LINKED.set(cell, linked);
	writer.parts += 1;
	// A loan may have ended since the call that is running began.
	if (linked.live && !writer.settled && cells.lent > 0) cells.settle();
	writer.settled = true;
	writeU64(writer, linked.number);
	writeU8(writer, linked.live ? 0 : 1);
	if (linked.live) return;
	hold();
	// One in a shared allocation stays linked for as long as the allocation does.
	if (writer.sharing === undefined) {
		cells.lent += 1;
		cells.lentBeside.set(linked.number, lentPlaces(writer));
		linked.loaned = true;
	}
	linked.link();
}

/** What follows a cell's number where another crate's island has it. */
const FOREIGN = 2;

/**
 * Writes a cell whose value another crate's island has as `number` of this one's: every crate's
 * island is in one memory, so it is lent where the other keeps it, and the values it is the first
 * cell of there, which the island asked gives (`cells/foreign.rs` of the island's codec).
 */
function lentElsewhere(writer: Writer, number: bigint, elsewhere: Numbered): undefined {
	const place = acted(elsewhere.cells, elsewhere.number, WHERE, undefined, (reader) => {
		const at = readU64(reader);
		const count = readU32(reader);
		const holders: [bigint, bigint, bigint][] = [];
		for (let index = 0; index < count; index += 1) holders.push([readU64(reader), readU64(reader), readU64(reader)]);
		return { at, holders };
	});
	if (place === undefined || place.answer.at === 0n) {
		throw new Error("a cell another crate's island holds was lent to this one's before it was where it stays");
	}
	writer.parts += 1;
	writeU64(writer, number);
	writeU8(writer, FOREIGN);
	writeU64(writer, place.answer.at);
	writeU32(writer, place.answer.holders.length);
	for (const [low, high, at] of place.answer.holders) {
		writeU64(writer, low);
		writeU64(writer, high);
		writeU64(writer, at);
	}
	return undefined;
}

/** Lets go of the number of a cell in a value that is the island's from now on. */
function handed<T, Kind extends object>(linked: Linked<T, Kind>): undefined {
	if (!linked.live) return;
	linked.handOver();
	linked.live = false;
	if (!linked.loaned) return;
	linked.loaned = false;
	linked.cells.lentBeside.delete(linked.number);
	linked.cells.lent -= 1;
}

/** Writes what a `RefCell` lent holds: the value where no borrow prevents it, as it is while one is read. */
function lent<T>(writer: Writer, cell: RefCell<T>, value: Wire<T>): undefined {
	writeI32(writer, cell.mutableBorrowed ? -1 : cell.sharedBorrows);
	if (cell.mutableBorrowed) return;
	if (cell.sharedBorrows === 0) return moved(writer, () => value.encode(writer, cell.value));
	const { lending } = writer;
	writer.lending = Math.max(lending, 1);
	value.encode(writer, cell.value);
	writer.lending = lending;
}

/** Whether a cell being written moves with what holds it. */
export function isMoving(writer: Writer): boolean {
	return writer.lending === 0 && writer.sharing === undefined && !writer.handing;
}

export function numberOf(cells: Cells): bigint {
	const number = cells.next;
	cells.next += 1n;
	return number;
}

/** The codec of a `Cell` whose value crosses by `value`. */
export function cell<T>(island: Island, plain: Wire<T>): Wire<Cell<T>> {
	const value = celled(island, plain, false);
	const movingValue = celled(island, plain, true);
	return {
		encode(writer, held) {
			if (isMoving(writer)) {
				writeU64(writer, 0n);
				return movingValue.encode(writer, held.value);
			}
			const cells = cellsOf(island);
			const known = linkedIn(cells, held);
			const linked = known instanceof LinkedCell ? known : new LinkedCell(cells, numberOf(cells), held, value);
			return share(writer, cells, held, linked, () => moved(writer, () => value.encode(writer, held.value)));
		},
		decode(reader) {
			const number = readU64(reader);
			if (number === 0n) return new Cell(value.decode(reader));
			reader.parts += 1;
			const cells = cellsOf(island);
			const known = cells.numbered.get(number)?.deref();
			if (known instanceof LinkedCell) return known.cell;
			// The value is the island's to give, as the cell is read.
			const made: Cell<T> = Object.create(Cell.prototype);
			const linked = new LinkedCell(cells, number, made, value);
			LINKED.set(made, linked);
			linked.link();
			return made;
		},
	};
}

/** The codec of a `RefCell` whose value crosses by `value`. */
export function refCell<T>(island: Island, plain: Wire<T>): Wire<RefCell<T>> {
	const value = celled(island, plain, false);
	const movingValue = celled(island, plain, true);
	return {
		encode(writer, held) {
			if (isMoving(writer)) {
				writeU64(writer, 0n);
				writeI8(writer, stateOf(held));
				return movingValue.encode(writer, held.value);
			}
			const cells = cellsOf(island);
			const known = linkedIn(cells, held);
			const linked = known instanceof LinkedRefCell ? known : new LinkedRefCell(cells, numberOf(cells), held, value);
			if (!writer.handing) linked.within = writer.sharing;
			return share(writer, cells, held, linked, () => lent(writer, held, value));
		},
		decode(reader) {
			const number = readU64(reader);
			if (number === 0n) {
				const state = readI8(reader);
				const made = new RefCell(value.decode(reader));
				applied(made, state);
				return made;
			}
			reader.parts += 1;
			const cells = cellsOf(island);
			const known = cells.numbered.get(number)?.deref();
			if (known instanceof LinkedRefCell) return known.cell;
			const made: RefCell<T> = Object.assign(Object.create(RefCell.prototype), { sharedBorrows: 0, mutableBorrowed: false });
			const linked = new LinkedRefCell(cells, number, made, value);
			LINKED.set(made, linked);
			linked.link();
			return made;
		},
	};
}
