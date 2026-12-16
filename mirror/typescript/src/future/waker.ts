import { address as objectAddress } from "../lang/address.ts";
import type { AnyVtable, Dyn } from "../lang/dyn.ts";
import type { Clone, Debug, PartialEq } from "../lang/traits.ts";
import { debugStruct, fieldDebugStruct, finishDebugStruct } from "../fmt/builders.ts";
import { pointer } from "../fmt/pointer.ts";
import { address, intoRawGeneric, type Thin } from "../ptr/ptr.ts";
import { type Allocation, clone as cloneRc, dropRc, fromUpgraded, type Rc } from "../rc/rc.ts";

/**
 * `std::task::RawWakerVTable`: what a kind of waker does with its data. The functions are those a
 * program's function pointers hold, and `wake` and `drop` take what the data owns.
 */
export class RawWakerVTable {
	readonly clone: (data: Thin) => RawWaker;
	readonly wake: (data: Thin) => void;
	readonly wakeByRef: (data: Thin) => void;
	readonly drop: (data: Thin) => void;

	constructor(
		clone: (data: Thin) => RawWaker,
		wake: (data: Thin) => void,
		wakeByRef: (data: Thin) => void,
		drop: (data: Thin) => void,
	) {
		this.clone = clone;
		this.wake = wake;
		this.wakeByRef = wakeByRef;
		this.drop = drop;
	}
}

/** `std::task::RawWaker`: what a waker is made of, its data and what is done with it. */
export class RawWaker {
	readonly data: Thin;
	readonly vtable: RawWakerVTable;

	constructor(data: Thin, vtable: RawWakerVTable) {
		this.data = data;
		this.vtable = vtable;
	}
}

/** `RawWaker::new`. */
export function newRawWaker(data: Thin, vtable: RawWakerVTable): RawWaker {
	return new RawWaker(data, vtable);
}

/** A table of a static of the program's, an object of its own. */
export function staticVtable(
	clone: (data: Thin) => RawWaker,
	wake: (data: Thin) => void,
	wakeByRef: (data: Thin) => void,
	drop: (data: Thin) => void,
): RawWakerVTable {
	return new RawWakerVTable(clone, wake, wakeByRef, drop);
}

/** The tables of constants, each found by the addresses of the functions it holds. */
const promoted = new Map<string, RawWakerVTable>();

/**
 * `RawWakerVTable::new` anywhere but in a static: `&'static RawWakerVTable::new(…)` borrows a
 * constant, which is the same one each time it is evaluated.
 */
export function promotedVtable(
	clone: (data: Thin) => RawWaker,
	wake: (data: Thin) => void,
	wakeByRef: (data: Thin) => void,
	drop: (data: Thin) => void,
): RawWakerVTable {
	const key = [clone, wake, wakeByRef, drop].map(objectAddress).join();
	let table = promoted.get(key);
	if (table === undefined) {
		table = new RawWakerVTable(clone, wake, wakeByRef, drop);
		promoted.set(key, table);
	}
	return table;
}

const ignored = (_data: Thin): void => undefined;

const NOOP_VTABLE: RawWakerVTable = new RawWakerVTable(() => NOOP_CLONE, ignored, ignored, ignored);
/**
 * The no-op waker's clone function returns a waker whose vtable is the library's own promoted
 * constant, another allocation than the one `Waker::noop` gives a program built as cargo builds it.
 */
const NOOP_CLONE_VTABLE: RawWakerVTable = new RawWakerVTable(() => NOOP_CLONE, ignored, ignored, ignored);
const NOOP_CLONE: RawWaker = new RawWaker(null, NOOP_CLONE_VTABLE);

function call(wakeup: Thin): void {
	if (typeof wakeup !== "function") throw new Error("rydshift: a waker of no function");
	wakeup();
}

/** The wakers that only call a function, which is their data: an executor's, `from_fn_ptr`'s. */
const CALLING_VTABLE: RawWakerVTable = new RawWakerVTable(
	(wakeup) => new RawWaker(wakeup, CALLING_VTABLE),
	call,
	call,
	ignored,
);

/**
 * `std::task::Waker`: what tells the executor polling a task to poll it again. One made of a
 * function calls it, and one made of nothing is `Waker::noop`'s.
 */
export class Waker {
	readonly raw: RawWaker;

	constructor(made?: (() => void) | RawWaker) {
		if (made === undefined) this.raw = new RawWaker(null, NOOP_VTABLE);
		else this.raw = made instanceof RawWaker ? made : new RawWaker(made, CALLING_VTABLE);
	}
}

const NOOP_WAKER = new Waker();

export function noop(): Waker {
	return NOOP_WAKER;
}

/** `Waker::from_raw`. */
export function ofRaw(raw: RawWaker): Waker {
	return new Waker(raw);
}

/** `Waker::new`. */
export function ofParts(data: Thin, vtable: RawWakerVTable): Waker {
	return new Waker(new RawWaker(data, vtable));
}

/** `Waker::from_fn_ptr`. */
export function ofFunction(wakeup: () => void): Waker {
	return new Waker(wakeup);
}

/** `Waker::data`. */
export function data(waker: Waker): Thin {
	return waker.raw.data;
}

/** `Waker::vtable`. */
export function vtable(waker: Waker): RawWakerVTable {
	return waker.raw.vtable;
}

/** `Waker::will_wake`: both hold the same data and the same table. */
export function willWake(left: Waker, right: Waker): boolean {
	return left.raw.vtable === right.raw.vtable && address(left.raw.data) === address(right.raw.data);
}

/** `Waker::wake_by_ref`. */
export function wake(waker: Waker): undefined {
	waker.raw.vtable.wakeByRef(waker.raw.data);
}

/** `Waker::wake`, which takes the waker. */
export function wakeOwned(waker: Waker): undefined {
	waker.raw.vtable.wake(waker.raw.data);
}

/** Drops the waker, and what it holds where no other shares it. */
export function dropWaker(waker: Waker): undefined {
	waker.raw.vtable.drop(waker.raw.data);
}

/** A record of `task::Wake`: an impl that writes no `wake_by_ref` has the trait's. */
export interface Wake<T> {
	wake(waker: Rc<T>): void;
	wakeByRef?(waker: Rc<T>): void;
}

/** `Wake::wake_by_ref`: the impl's own, or the trait's, which wakes a clone. */
export function wakeByRef<T>(record: Wake<T>, waker: Rc<T>): undefined {
	if (record.wakeByRef === undefined) record.wake(cloneRc(waker));
	else record.wakeByRef(waker);
}

/** Drops a reference, and the value it holds with the last one. */
function dropShared<T>(waker: Rc<T>, dropValue: ((value: T) => void) | undefined): void {
	const value = waker.value;
	if (dropRc(waker)) dropValue?.(value);
}

/** The table of the wakers made of each allocation, which are all its wakers are compared by. */
/** Whether a clone of a waker made of an allocation has the table of the waker it is cloned of. */
type ClonedTable = "another" | "same";

const sharedTables = { another: new WeakMap<object, RawWakerVTable>(), same: new WeakMap<object, RawWakerVTable>() };

/**
 * The table of the wakers made of an `Arc<T>` or an `Rc<T>` of `allocation`, which `record` wakes.
 * An `Arc`'s clone has another, as a program built as cargo builds it has a constant of its own
 * for it; an `Rc`'s clone has the same.
 */
function sharedTable<T>(
	record: Wake<T>,
	allocation: Allocation<T>,
	dropValue: ((value: T) => void) | undefined,
	cloned: ClonedTable,
): RawWakerVTable {
	const tables = sharedTables[cloned];
	const known = tables.get(allocation);
	if (known !== undefined) return known;
	const held = (): Rc<T> => fromUpgraded(allocation);
	const table = (clones: () => RawWakerVTable): RawWakerVTable =>
		new RawWakerVTable(
			(data) => {
				cloneRc(held());
				return new RawWaker(data, clones());
			},
			() => record.wake(held()),
			() => wakeByRef(record, held()),
			() => dropShared(held(), dropValue),
		);
	const another: RawWakerVTable = table(() => another);
	const made: RawWakerVTable = cloned === "another" ? table(() => another) : table(() => made);
	tables.set(allocation, made);
	return made;
}

/**
 * `RawWaker::from(arc)`, whose data is the pointer `Arc::into_raw` gives: `dropValue` drops what
 * the last reference held.
 */
export function rawOfShared<T>(record: Wake<T>, shared: Rc<T>, dropValue?: (value: T) => void): RawWaker {
	return new RawWaker(intoRawGeneric(shared), sharedTable(record, shared.allocation, dropValue, "another"));
}

/** `Waker::from(arc)`. */
export function ofShared<T>(record: Wake<T>, shared: Rc<T>, dropValue?: (value: T) => void): Waker {
	return new Waker(rawOfShared(record, shared, dropValue));
}

/** `RawWaker::from(rc)` of a `LocalWake`. */
export function rawOfLocalShared<T>(record: Wake<T>, shared: Rc<T>, dropValue?: (value: T) => void): RawWaker {
	return new RawWaker(intoRawGeneric(shared), sharedTable(record, shared.allocation, dropValue, "same"));
}

/** `LocalWaker::from(rc)`. */
export function ofLocalShared<T>(record: Wake<T>, shared: Rc<T>, dropValue?: (value: T) => void): Waker {
	return new Waker(rawOfLocalShared(record, shared, dropValue));
}

/** What the wakers of one `waker_fn` share. */
interface Called {
	count: number;
	readonly wakeup: () => void;
	readonly release: (() => void) | undefined;
}

function called(data: Thin): Called {
	const found = typeof data === "object" && data !== null ? closures.get(data) : undefined;
	if (found === undefined) throw new Error("rydshift: a waker of no closure");
	return found;
}

function releaseCalled(data: Thin): void {
	const held = called(data);
	held.count -= 1;
	if (held.count === 0) held.release?.();
}

const closures = new WeakMap<object, Called>();

function closureVtable(): RawWakerVTable {
	return new RawWakerVTable(
		(data) => {
			called(data).count += 1;
			return new RawWaker(data, CLOSURE_CLONE_VTABLE);
		},
		(data) => {
			try {
				called(data).wakeup();
			} finally {
				releaseCalled(data);
			}
		},
		(data) => called(data).wakeup(),
		releaseCalled,
	);
}

const CLOSURE_CLONE_VTABLE: RawWakerVTable = closureVtable();
const CLOSURE_VTABLE: RawWakerVTable = closureVtable();

/** `waker_fn`: a waker that calls `wakeup`, which `dropWakeup` drops with the last of its clones. */
export function calling<F extends () => void>(wakeup: F, dropWakeup?: (wakeup: F) => void): Waker {
	const data = {};
	closures.set(data, {
		count: 1,
		wakeup,
		release: dropWakeup === undefined ? undefined : () => dropWakeup(wakeup),
	});
	return new Waker(new RawWaker(data, CLOSURE_VTABLE));
}

/** A clone is what the waker's own clone function makes of its data. */
export const CloneWaker: Clone<Waker> = {
	clone: (value) => new Waker(value.raw.vtable.clone(value.raw.data)),
};

const DebugAddress: Debug<bigint> = { fmt: (value, formatter) => pointer(formatter, value) };

/** Rust's `Debug`, the addresses of its data and its vtable. */
/** Rust's `Debug` of a waker, or of a local waker, which is the same `RawWaker` under `name`. */
function debugNamed(name: string): Debug<Waker> {
	return {
		fmt: (waker, formatter) => {
			let builder = debugStruct(formatter, name);
			builder = fieldDebugStruct(builder, "data", address(waker.raw.data), DebugAddress);
			builder = fieldDebugStruct(builder, "vtable", objectAddress(waker.raw.vtable), DebugAddress);
			return finishDebugStruct(builder);
		},
	};
}

export const DebugWaker: Debug<Waker> = debugNamed("Waker");

/** `Debug` of a `LocalWaker`, which is a waker here, as it is a waker's `RawWaker` in Rust. */
export const DebugLocalWaker: Debug<Waker> = debugNamed("LocalWaker");

/** The derived impls: a table's functions are compared, and written, by their addresses. */
export const PartialEqRawWakerVTable: PartialEq<RawWakerVTable> = {
	eq: (left, right) =>
		left.clone === right.clone &&
		left.wake === right.wake &&
		left.wakeByRef === right.wakeByRef &&
		left.drop === right.drop,
};

export const CloneRawWakerVTable: Clone<RawWakerVTable> = { clone: (value) => value };

export const DebugRawWakerVTable: Debug<RawWakerVTable> = {
	fmt: (table, formatter) => {
		let builder = debugStruct(formatter, "RawWakerVTable");
		builder = fieldDebugStruct(builder, "clone", objectAddress(table.clone), DebugAddress);
		builder = fieldDebugStruct(builder, "wake", objectAddress(table.wake), DebugAddress);
		builder = fieldDebugStruct(builder, "wake_by_ref", objectAddress(table.wakeByRef), DebugAddress);
		builder = fieldDebugStruct(builder, "drop", objectAddress(table.drop), DebugAddress);
		return finishDebugStruct(builder);
	},
};

export const PartialEqRawWaker: PartialEq<RawWaker> = {
	eq: (left, right) =>
		address(left.data) === address(right.data) && PartialEqRawWakerVTable.eq(left.vtable, right.vtable),
};

export const DebugRawWaker: Debug<RawWaker> = {
	fmt: (raw, formatter) => {
		let builder = debugStruct(formatter, "RawWaker");
		builder = fieldDebugStruct(builder, "data", address(raw.data), DebugAddress);
		builder = fieldDebugStruct(builder, "vtable", raw.vtable, DebugRawWakerVTable);
		return finishDebugStruct(builder);
	},
};

/** The data a context is built with, a `&mut dyn Any` of the program's. */
export type ContextData = Dyn<AnyVtable & { readonly Any: AnyVtable }>;

/**
 * `std::task::Context`: its waker, its local waker, which is the waker where it was made of one
 * alone, and the data it was built with, where it was.
 */
export class Context {
	readonly waker: Waker;
	readonly localWaker: Waker;
	readonly ext: ContextData | undefined;

	constructor(waker: Waker, localWaker: Waker = waker, ext?: ContextData) {
		this.waker = waker;
		this.localWaker = localWaker;
		this.ext = ext;
	}
}

/** Rust's `Debug`, of its waker. */
export const DebugContext: Debug<Context> = {
	fmt: (context, formatter) =>
		finishDebugStruct(fieldDebugStruct(debugStruct(formatter, "Context"), "waker", context.waker, DebugWaker)),
};

export function fromWaker(waker: Waker): Context {
	return new Context(waker);
}
