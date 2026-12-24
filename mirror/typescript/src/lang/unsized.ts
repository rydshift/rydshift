// Rust's unsized coercion of a pointer, a cell, a lock or a struct whose value becomes a trait
// object. What is made holds the object where the source holds its value, and shares the source's
// counts, borrows, lock and other fields, so either sees what the other changes. Generic code
// reads it as it reads any other value of the type.
import { BorrowRef, BorrowRefMut, transferBorrowRef, transferBorrowRefMut } from "../cell/borrow-guards.ts";
import { Cell, RefCell } from "../cell/cell.ts";
import type { BufWriter } from "../io/buffered/writer.ts";
import { originOf, Rc, unsizedAllocation, Weak } from "../rc/rc.ts";
import { Mutex, RwLock } from "../sync/sync.ts";
import { VIEWED, viewing } from "./address.ts";
import { LAYOUTS, RECORDS } from "./destructor.ts";

/** The key of a struct unsized, which holds the key of the field that holds the object. */
const LAST: unique symbol = Symbol("rydshift.unsized.last");

/**
 * What a struct unsized keeps for its destructor: nothing of its own, as it is destroyed as the
 * struct it was made of, whose records are of the value it held.
 */
type Kept = typeof RECORDS | typeof LAYOUTS;
type Unkept = { readonly [RECORDS]: never; readonly [LAYOUTS]: never };

/** Where the value to unsize is: read there, and written where a method changes it in place. */
export interface Holder<T> {
	value: T;
}

/** Makes `view` read and write each of `keys` in what `origin` gives. */
export function shared<View extends object>(view: View, origin: () => object, keys: readonly PropertyKey[]): View {
	for (const key of keys) {
		Object.defineProperty(view, key, {
			configurable: true,
			enumerable: true,
			get: (): unknown => Reflect.get(origin(), key),
			set: (value: unknown) => {
				Reflect.set(origin(), key, value);
			},
		});
	}
	return view;
}

/** `Rc<T>` or `Arc<T>` as one of the object `make` makes of its value. */
export function rc<T, U>(source: Rc<T>, make: (held: Holder<T>) => U): Rc<U> {
	return new Rc(unsizedAllocation(source.allocation, make));
}

/** `Weak<T>` as one of the object: of the same allocation, whose value may not be made yet. */
export function weak<T, U>(source: Weak<T>, make: (held: Holder<T>) => U): Weak<U> {
	return new Weak<U>(source.allocation === null ? null : unsizedAllocation(source.allocation, make));
}

export function cell<T, U>(source: Cell<T>, make: (held: Holder<T>) => U): Cell<U> {
	return viewing(new Cell(make(source)), source);
}

export function refCell<T, U>(source: RefCell<T>, make: (held: Holder<T>) => U): RefCell<U> {
	const view = new RefCell(make(source));
	return viewing(shared(view, () => source, ["sharedBorrows", "mutableBorrowed", "link"]), source);
}

/** The place a guard of a cell lends, as what holds its value. */
function lent<T>(read: () => T, write: (value: T) => void): Holder<T> {
	return {
		get value(): T {
			return read();
		},
		set value(value: T) {
			write(value);
		},
	};
}

function refuseWrite(): never {
	throw new Error("rydshift: a write through a shared borrow of a cell");
}

/** What lends `held` in the place of what a guard of `owner` lends. */
function lending<U, Owner>(owner: Owner, object: U) {
	const held = { value: object };
	return {
		owner,
		read: (): U => held.value,
		write: refuseWrite,
		turn: (mapping: (value: U) => unknown) => {
			Reflect.set(held, "value", mapping(held.value));
		},
	};
}

/** `cell::Ref<T>` as one of the object: the borrow is the new guard's to give back. */
export function ref<T, U>(source: BorrowRef<T>, make: (held: Holder<T>) => U): BorrowRef<U> {
	const { borrow } = source;
	transferBorrowRef(source);
	return new BorrowRef(lending(borrow.owner, make(lent(borrow.read, refuseWrite))));
}

/** `RefMut<T>` as one of the object, which Rust replaces no unsized value through. */
export function refMut<T, U>(source: BorrowRefMut<T>, make: (held: Holder<T>) => U): BorrowRefMut<U> {
	const { borrow } = source;
	transferBorrowRefMut(source);
	return new BorrowRefMut(lending(borrow.owner, make(lent(borrow.read, (value) => borrow.write(value)))));
}

export function mutex<T, U>(source: Mutex<T>, make: (held: Holder<T>) => U): Mutex<U> {
	return viewing(shared(new Mutex(make(source)), () => source, ["locked", "poisoned"]), source);
}

export function rwLock<T, U>(source: RwLock<T>, make: (held: Holder<T>) => U): RwLock<U> {
	return viewing(shared(new RwLock(make(source)), () => source, ["readers", "writing", "poisoned"]), source);
}

/**
 * The struct `holder` holds, with the object `make` makes of its last field, `key`, in that
 * field's place and the others read and written in the struct. A buffered writer's is a buffered
 * writer of the object, whose kept value is the writer it holds, of whatever type.
 */
export function struct<W, U>(
	holder: Holder<BufWriter<W>>,
	key: "inner",
	make: (held: Holder<W>) => U,
): BufWriter<U>;
export function struct<T extends object, Key extends keyof T, U>(
	holder: Holder<T>,
	key: Key,
	make: (held: Holder<T[Key]>) => U,
): Omit<T, Key | Kept> & Record<Key, U> & Unkept;
export function struct<T extends object, Key extends keyof T, U>(
	holder: Holder<T>,
	key: Key,
	make: (held: Holder<T[Key]>) => U,
): (Omit<T, Key | Kept> & Record<Key, U> & Unkept) | BufWriter<U> {
	const source = holder.value;
	const others = Object.keys(source).filter((name) => name !== String(key));
	const view: Omit<T, Key | Kept> & Record<Key, U> & Unkept = Object.create(Object.getPrototypeOf(source));
	shared(view, () => holder.value, others);
	const object = make(lent(() => holder.value[key], (value) => {
		holder.value[key] = value;
	}));
	Object.defineProperty(view, key, { configurable: true, enumerable: true, value: object, writable: true });
	Object.defineProperty(view, LAST, { value: key });
	Object.defineProperty(view, VIEWED, { get: () => holder.value });
	return view;
}

/** The field of `value` that holds an object, where it is a struct unsized. */
function lastKey(value: object): PropertyKey | undefined {
	const key: PropertyKey | undefined = Reflect.get(value, LAST);
	return key;
}

/** What a destructor is handed of `value`, a struct that may hold an object: the struct it was made of. */
export function source<T extends object>(value: T): T {
	if (lastKey(value) === undefined) return value;
	const view: object = value;
	const origin: T = Reflect.get(view, VIEWED);
	return source(origin);
}

/**
 * The glue such a destructor is handed for the type of what the struct holds last: of `value`,
 * which holds an object there, `drop` takes that object, the one value of the type it has.
 */
export function glue<T, Dropped>(value: object, drop: ((held: T) => Dropped) | undefined): ((held: T) => Dropped) | undefined {
	if (drop === undefined || lastKey(value) === undefined) return drop;
	let held: object = value;
	for (let key = lastKey(held); key !== undefined; key = lastKey(held)) held = Reflect.get(held, key);
	const object: T = Object.assign(Object.create(null), { held }).held;
	return () => drop(object);
}

/** The `Rc<Self>` a method of an object's vtable takes: `source`, of the object, as one of the value it was made of. */
export function counted<T>(source: Rc<unknown>): Rc<T> {
	return new Rc(originOf<T>(source.allocation));
}
