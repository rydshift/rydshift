import { panic } from "../lang/panic.ts";
import { err, ok } from "../result/result.ts";
import type { Result } from "../result/result.ts";
import { isRust, raised } from "./boundary.ts";
import { host } from "./host.js";
import type { Constructors, DOMException } from "./globals.ts";

/**
 * Runs an operation that may throw: what it gives, or the error `caught` makes of the
 * exception. An exception `caught` makes nothing of is not one the specification gives the
 * operation, and is a panic. Without `caught`, whatever is thrown is the error.
 */
export function attempt<T>(operation: () => T): Result<T, unknown>;
export function attempt<T, E>(operation: () => T, caught: (thrown: unknown) => E | undefined): Result<T, E>;
export function attempt<T, E>(operation: () => T, caught?: (thrown: unknown) => E | undefined): Result<T, E | unknown> {
	try {
		return ok(operation());
	} catch (thrown) {
		if (isRust(thrown)) throw thrown;
		if (caught === undefined) return err(thrown);
		const error = caught(thrown);
		if (error === undefined) return raised(thrown);
		return err(error);
	}
}

/**
 * Whether `value` is an object of the interface `name`, as the scope's constructor of it says:
 * false where the scope has no such interface, as a worker has no `HTMLButtonElement`.
 */
export function isInstance<K extends keyof Constructors>(value: unknown, name: K): value is Constructors[K]["prototype"] {
	const constructor: unknown = Reflect.get(host, name);
	return typeof constructor === "function" && value instanceof constructor;
}

/** Whether `thrown` is a `DOMException` of the name `name`. */
export function isDomException(thrown: unknown, name: string): thrown is DOMException {
	return isInstance(thrown, "DOMException") && thrown.name === name;
}

/** A value of a union none of whose variants it is. */
export function unmatched(value: unknown, union: string): never {
	return panic(`the platform gave ${String(value)}, which is none of the values of \`${union}\``);
}
