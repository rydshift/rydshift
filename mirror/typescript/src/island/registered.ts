// What a worker's message can hold that names something of the program's rather than holding a
// value: a function, and a thread-local's key. Each crosses as the name both sides know it by: a
// program's crate registers each under the same key on every side that loads it, and a message
// carries that key. What the key names is the other side's copy of the same code or static, as
// Rust's pointer names the same one in the one process.

import { panic } from "../lang/panic.ts";
import { LocalKey } from "../thread/local.ts";
import { type Wire, of, text } from "./wire.ts";

/** What a registered value carries of the key it was registered under. */
const KEY = Symbol("rydshift registered key");

/** Each registered value, by its key. */
const registered = new Map<string, object>();

/** Registers `value`, a function or a thread-local's key of the program's, under `key`. */
export function registerValue(key: string, value: object): undefined {
	if (!Object.hasOwn(value, KEY)) Object.defineProperty(value, KEY, { value: key });
	registered.set(key, value);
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
				return panic(`rydshift: a worker's message holds ${named} the program registered no key of: one made in generic code, a closure made a function pointer, or one a dependency's own code makes`);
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

/** The codec of a function value of a message. */
export function functionValue<F>(): Wire<F> {
	return registeredValue("a function", isFunction<F>);
}

/** The codec of a thread-local's key in a message, which names the same static on the other side. */
export function localKey<T>(): Wire<LocalKey<T>> {
	return registeredValue("a thread-local's key", isLocalKey<T>);
}
