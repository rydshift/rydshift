/**
 * Checks at the boundary between generated code and its callers. TypeScript's types cannot say
 * `i32` or `char`, so a value arriving from outside is checked once, where it enters.
 */

function describe(value: unknown): string {
	if (typeof value === "string") return JSON.stringify(value);
	if (typeof value === "bigint") return `${value}n`;
	return String(value);
}

/** Rejects an argument that is not a value of the Rust type its parameter has. */
export function invalidArgument(type: string, value: unknown): never {
	throw new TypeError(`expected a value of type ${type}, found ${describe(value)}`);
}
