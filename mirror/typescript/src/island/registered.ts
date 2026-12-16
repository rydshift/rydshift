// What a worker's message can hold that names something of the program's rather than holding a
// value: a function, and a thread-local's key. Each crosses as the name both sides know it by: a
// program's crate registers each under the same key on every side that loads it, and a message
// carries that key. What the key names is the other side's copy of the same code or static, as
// Rust's pointer names the same one in the one process.

import { COPY_KEY } from "../lang/dyn.ts";
import type { Dyn, ErrorVtable } from "../lang/dyn.ts";
import { panic } from "../lang/panic.ts";
import type { SortLayout } from "../slice/sort/layout.ts";
import { LocalKey } from "../thread/local.ts";
import { type Reader, readU8, type Wire, type Writer, of, writeU8 } from "./wire.ts";
import { text } from "./text-wire.ts";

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

/**
 * What makes a closure written in generic code, by where it is written: handed what a call of the
 * function around it hands it, it gives the key the closure is registered under at that instance
 * and the function that makes it of what it captured.
 */
const makers = new Map<string, (...handed: unknown[]) => unknown>();

/** Registers `maker`, what makes the closure written at `place` at any instance of its code. */
export function registerMaker(place: string, maker: (...handed: unknown[]) => unknown): undefined {
	makers.set(place, maker);
}

/**
 * Registers the closure written at `place`, in a linked crate's generic code, at the instance
 * `handed` makes: what its maker makes of `handed`, with `wire`, the codec of what it captured
 * at that instance.
 */
export function registerMadeClosure<C extends unknown[]>(place: string, wire: Wire<C>, ...handed: unknown[]): undefined {
	const maker = makers.get(place) ?? panic(`rydshift: no module registered what makes the closure written at \`${place}\``);
	const made = maker(...handed);
	if (!Array.isArray(made)) return panic("rydshift: a closure's maker made no key and function");
	const [key, make]: unknown[] = made;
	if (typeof key !== "string" || typeof make !== "function") return panic("rydshift: a closure's maker made no key and function");
	registerClosure(key, wire, (...captures: C) => Reflect.apply(make, undefined, captures));
}

/**
 * Registers the values a linked crate's generic function makes, at the instance `handed` makes:
 * its maker, registered under `place`, evaluates each, which registers it for that instance.
 */
export function registerMadeValues(place: string, ...handed: unknown[]): undefined {
	const maker = makers.get(place) ?? panic(`rydshift: no module registered what makes the values of \`${place}\``);
	maker(...handed);
	return undefined;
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
export interface ObjectCopy {
	readonly wire: Wire<unknown>;
	readonly vtable: () => object;
	readonly layout: SortLayout | undefined;
}

/** Each object copy registered, by the key its vtables carry. */
const objects = new Map<string, ObjectCopy>();

/** Each object copy registered, by rustc's identity of the type of the value it is made of. */
const identified = new Map<string, ObjectCopy[]>();

/** What an error of a type is copied by, by its identity, found the first time: none where no object of it is an error. */
const errorCopies = new Map<string, ErrorCopy | null>();

/** What an error trait object of one type is copied by: its value's codec, its vtable and its layout. */
export interface ErrorCopy {
	readonly wire: Wire<unknown>;
	readonly vtable: ErrorVtable;
	readonly layout: SortLayout | undefined;
}

/**
 * Registers how a trait object made at one place is copied: `wire`, the codec of the value it is
 * made of, `vtable`, what makes its vtable, and `layout`, its value's.
 */
export function registerObject(key: string, wire: Wire<unknown>, vtable: () => object, layout: SortLayout | undefined): undefined {
	const copy = { wire, vtable, layout };
	objects.set(key, copy);
	const identity = layout?.identity;
	if (identity === undefined || identity === null) return;
	const known = identified.get(identity);
	if (known === undefined) identified.set(identity, [copy]);
	else known.push(copy);
	errorCopies.delete(identity);
}

/** Whether `vtable` is an error trait object's: an object of one type may be made of several traits. */
function isErrorVtable(vtable: object): vtable is ErrorVtable {
	return ["Error", "Debug", "Display"].every((record) => typeof Reflect.get(vtable, record) === "object");
}

/** What the payload of an `io::Error` an island may give as its value is written in: its island's codec, by its type's identity. */
const payloads = new Map<string, ObjectCopy>();

/**
 * Registers how an island writes the payload of an `io::Error` whose type rustc identifies as
 * `identity`, which the island then gives as its value: `wire`, the codec of the crate's island,
 * which may hold what stays in it, `vtable`, what makes its error vtable, and `layout`, its value's.
 */
export function registerPayload(identity: string, wire: Wire<unknown>, vtable: () => object, layout: SortLayout | undefined): undefined {
	payloads.set(identity, { wire, vtable, layout });
	errorCopies.delete(identity);
}

/**
 * What an error trait object made of a value of the type rustc identifies as `identity` is copied
 * by to an island and back: the island's codec where the type is a payload of the crate's, else
 * what a message copies one by, where the program made one.
 */
export function errorCopy(identity: string): ErrorCopy | undefined {
	const found = errorCopies.get(identity);
	if (found !== undefined) return found ?? undefined;
	let made: ErrorCopy | null = null;
	const payload = payloads.get(identity);
	for (const copy of payload === undefined ? (identified.get(identity) ?? []) : [payload]) {
		const vtable = copy.vtable();
		if (isErrorVtable(vtable)) {
			made = { wire: copy.wire, vtable, layout: copy.layout };
			break;
		}
	}
	errorCopies.set(identity, made);
	return made ?? undefined;
}

/** What `object`, an error trait object, is written to an island in, and the identity of the type of its value, where the program may write its value. */
export function payloadCopy(object: Dyn<unknown>): { readonly identity: string; readonly copy: ErrorCopy | ObjectCopy } | undefined {
	const identity = object.layout?.identity;
	const copy = identity === undefined || identity === null || !payloads.has(identity) ? undefined : errorCopy(identity);
	return identity === undefined || identity === null || copy === undefined ? objectCopy(object) : { identity, copy };
}

/** The copy `object` is made by, and the identity of the type of its value, where one was registered. */
export function objectCopy(object: Dyn<unknown>): { readonly identity: string; readonly copy: ObjectCopy } | undefined {
	const key: unknown = Reflect.get(Object(object.vtable), COPY_KEY);
	const copy = typeof key === "string" ? objects.get(key) : undefined;
	const identity = copy?.layout?.identity;
	return copy === undefined || identity === undefined || identity === null ? undefined : { identity, copy };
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
