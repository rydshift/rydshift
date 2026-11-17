// What a worker's message can hold that names something of the program's rather than holding a
// value: a function, and a thread-local's key. Each crosses as the name both sides know it by: a
// program's crate registers each under the same key on every side that loads it, and a message
// carries that key. What the key names is the other side's copy of the same code or static, as
// Rust's pointer names the same one in the one process.

import { COPY_KEY } from "../lang/dyn.ts";
import type { Dyn } from "../lang/index.ts";
import { panic } from "../lang/panic.ts";
import type { SortLayout } from "../slice/sort/layout.ts";
import { LocalKey } from "../thread/local.ts";
import { type Reader, readU8, type Wire, type Writer, of, text, writeU8 } from "./wire.ts";

/** What a registered value carries of the key it was registered under. */
const KEY = Symbol("rydshift registered key");

/** Each registered value, by its key. */
const registered = new Map<string, object>();

/** Registers `value`, a function or a thread-local's key of the program's, under `key`. */
export function registerValue(key: string, value: object): undefined {
	if (!Object.hasOwn(value, KEY)) Object.defineProperty(value, KEY, { value: key });
	registered.set(key, value);
}

/**
 * The value registered under `key`, which `make` makes and registers the first time: a function
 * generic code makes a value of, the same function at every evaluation of one instance of that
 * code, as Rust's pointer to it is, and named by the key in a worker's message.
 */
export function instanceValue(key: string, make: () => object): object {
	const known = registered.get(key);
	if (known !== undefined) return known;
	const made = make();
	registerValue(key, made);
	return made;
}

/** Whether `value` is a function, which a function value of any signature is. */
function isFunction<F>(value: unknown): value is F {
	return typeof value === "function";
}

/** Whether `value` is a thread-local's key, of whatever it holds. */
function isLocalKey<T>(value: unknown): value is LocalKey<T> {
	return value instanceof LocalKey;
}

/** The codec of what is registered: its key, and on the other side what is registered under it. */
function registeredValue<T>(named: string, is: (value: unknown) => value is T): Wire<T> {
	return of<T>({
		encode(writer, value) {
			const key: unknown = typeof value === "object" || typeof value === "function" ? Reflect.get(Object(value), KEY) : undefined;
			if (typeof key !== "string") {
				return panic(`rydshift: a worker's message holds ${named} the program registered no key of`);
			}
			text.encode(writer, key);
		},
		decode(reader) {
			const key = text.decode(reader);
			const value = registered.get(key);
			if (!is(value)) {
				return panic(`rydshift: a worker's message names \`${key}\`, which this side of it never loaded`);
			}
			return value;
		},
	});
}

/** What a closure its module's function made carries: how to write what it was handed. */
const MADE = Symbol("rydshift closure made");

/** How a closure made at one place crosses: what it was handed, and its module's function of that. */
interface ClosureCopy {
	write(writer: Writer, captures: unknown): undefined;
	read(reader: Reader): unknown;
}

/** Each closure's module's function registered, by its place's key. */
const closures = new Map<string, ClosureCopy>();

/** Whether `value` is what a closure of a registered copy was handed, which its function was handed. */
function isCaptures<C extends unknown[]>(value: unknown): value is C {
	return Array.isArray(value);
}

/**
 * Registers how a closure made at one place crosses: `wire`, the codec of what it captured, and
 * `make`, its module's function that makes it of that.
 */
export function registerClosure<C extends unknown[], F>(key: string, wire: Wire<C>, make: (...captures: C) => F): undefined {
	closures.set(key, {
		write(writer, captures) {
			if (!isCaptures<C>(captures)) return panic("rydshift: a closure was marked with what it captured as no list of it");
			wire.encode(writer, captures);
		},
		read: (reader) => make(...wire.decode(reader)),
	});
}

/** Marks `made`, the closure the function registered under `key` made of `captures`, so a message can copy it. */
export function closureMade<F>(key: string, captures: readonly unknown[], made: F): F {
	if ((typeof made === "function" || (typeof made === "object" && made !== null)) && !Object.hasOwn(made, MADE)) {
		Object.defineProperty(made, MADE, { value: { key, captures } });
	}
	return made;
}

/** What `value` was made of, where its module's function made it. */
function madeOf(value: unknown): { readonly key: string; readonly captures: readonly unknown[] } | undefined {
	if (typeof value !== "function" && (typeof value !== "object" || value === null)) return undefined;
	const made: unknown = Reflect.get(value, MADE);
	if (typeof made !== "object" || made === null) return undefined;
	const key: unknown = Reflect.get(made, "key");
	const captures: unknown = Reflect.get(made, "captures");
	return typeof key === "string" && Array.isArray(captures) ? { key, captures } : undefined;
}

// How a function value crosses, by the byte it starts with: a function the program registered,
// or a closure its module's function made.
const REGISTERED = 0;
const CLOSURE = 1;

/** The codec of a function value of a message: a closure as its place's key and what it captured, any other by its key. */
export function functionValue<F>(): Wire<F> {
	const named = registeredValue("a function", isFunction<F>);
	return of<F>({
		encode(writer, value) {
			const made = madeOf(value);
			if (made === undefined) {
				writeU8(writer, REGISTERED);
				return named.encode(writer, value);
			}
			const copy = closures.get(made.key) ?? panic(`rydshift: a closure made at \`${made.key}\` was marked where nothing registered its function`);
			writeU8(writer, CLOSURE);
			text.encode(writer, made.key);
			copy.write(writer, made.captures);
		},
		decode(reader) {
			if (readU8(reader) === REGISTERED) return named.decode(reader);
			const key = text.decode(reader);
			const copy = closures.get(key) ?? panic(`rydshift: a worker's message holds a closure made at \`${key}\`, which this side of it never loaded`);
			const made = copy.read(reader);
			return isFunction<F>(made) ? made : panic("rydshift: a registered closure's function made no function");
		},
	});
}

/** The codec of a thread-local's key in a message, which names the same static on the other side. */
export function localKey<T>(): Wire<LocalKey<T>> {
	return registeredValue("a thread-local's key", isLocalKey<T>);
}


/** What a trait object of a message is copied by: its value's codec, its vtable and its layout. */
interface ObjectCopy {
	readonly wire: Wire<unknown>;
	readonly vtable: () => object;
	readonly layout: SortLayout | undefined;
}

/** Each object copy registered, by the key its vtables carry. */
const objects = new Map<string, ObjectCopy>();

/**
 * Registers how a trait object made at one place is copied: `wire`, the codec of the value it is
 * made of, `vtable`, what makes its vtable, and `layout`, its value's.
 */
export function registerObject(key: string, wire: Wire<unknown>, vtable: () => object, layout: SortLayout | undefined): undefined {
	objects.set(key, { wire, vtable, layout });
}

/** Whether `value`, a trait object made of a registered copy, is an object of the trait `D` names. */
function isObject<D>(value: unknown): value is D {
	return typeof value === "object" && value !== null;
}

/** The codec of a trait object of a message: the key of its place, then the value it holds. */
export function dynObject<D extends Dyn<unknown>>(): Wire<D> {
	return of<D>({
		encode(writer, value) {
			const key: unknown = Reflect.get(Object(value.vtable), COPY_KEY);
			const copy = typeof key === "string" ? objects.get(key) : undefined;
			if (typeof key !== "string" || copy === undefined) {
				return panic("rydshift: a worker's message holds a trait object made where nothing registered a copy of it");
			}
			text.encode(writer, key);
			copy.wire.encode(writer, value.data);
		},
		decode(reader) {
			const key = text.decode(reader);
			const copy = objects.get(key);
			if (copy === undefined) {
				return panic(`rydshift: a worker's message holds a trait object made at \`${key}\`, which this side of it never loaded`);
			}
			const made = { data: copy.wire.decode(reader), layout: copy.layout, vtable: copy.vtable() };
			if (!isObject<D>(made)) return panic("rydshift: a registered trait object is no object");
			return made;
		},
	});
}
