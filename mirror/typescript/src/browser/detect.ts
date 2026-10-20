// Feature detection, in the scope the program runs in: whether it has a global, or a member of an
// interface. What an operation reads of its arguments is probed (`probe.ts`).
import { panic } from "../lang/panic.ts";

/** Whether `scope` has the global `name`. */
export function detectGlobal(scope: object, name: string): boolean {
	return name in scope;
}

/** The constructor of the interface `name` in `scope`, if it has one. */
function constructorOf(scope: object, name: string): Function | undefined {
	const value: unknown = Reflect.get(scope, name);
	return typeof value === "function" ? value : undefined;
}

/** Whether the objects of the interface `name` have `member`. */
export function detectMember(scope: object, name: string, member: string): boolean {
	const constructor = constructorOf(scope, name);
	return constructor !== undefined && member in constructor.prototype;
}

/** Whether the interface or namespace `name` has the static `member`. */
export function detectStatic(scope: object, name: string, member: string): boolean {
	const owner: unknown = Reflect.get(scope, name);
	return (typeof owner === "function" || (typeof owner === "object" && owner !== null)) && member in owner;
}

/**
 * `object[member]`, which an engine may lack. Generated code reaches one only with the token of
 * the feature, which detection gave where the scope has it, so a missing one is a panic.
 */
export function gated<T extends object, K extends keyof T>(object: T, member: K): T[K] & ({} | null) {
	const value = object[member];
	if (value === undefined) return panic(`the platform has no \`${String(member)}\` here`);
	return value;
}
