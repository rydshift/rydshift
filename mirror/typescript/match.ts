// ============================================================================
// Pattern Matching Utilities for @mirror/typescript
// Supports: object-oriented, declarative, and data-structures API styles
// ============================================================================

// ============================================================================
// Wildcard Pattern
// ============================================================================

/** Wildcard pattern type - matches anything */
export type Wildcard = "_";

/** Wildcard constant for default/catch-all handlers */
export const _: Wildcard = "_";

// ============================================================================
// Type Utilities for Discriminated Unions
// ============================================================================

/** Extract the tag type from a discriminated union with a `tag` property */
export type TagOf<T> = T extends { tag: infer Tag extends string } ? Tag : never;

/** Extract a specific variant from a discriminated union by its tag */
export type VariantOf<T, Tag extends TagOf<T>> = T extends { tag: Tag } ? T : never;

// ============================================================================
// Handler Types
// ============================================================================

/**
 * Handlers for discriminated unions (enums with tag property)
 * Works with declarative/data-structures style
 */
export type TaggedUnionHandlers<T extends { tag: string }, R> = {
	[K in TagOf<T>]?: (variant: VariantOf<T, K>) => R;
} & {
	_?: (value: T) => R;
};

/**
 * Handlers for simple string enums (string literal unions)
 */
export type SimpleEnumHandlers<T extends string, R> = {
	[K in T]?: (value: K) => R;
} & {
	_?: (value: T) => R;
};

/**
 * Handlers for literal values (string or number)
 */
export type LiteralHandlers<T extends string | number | symbol, R> = {
	[K in T extends string | number | symbol ? T : never]?: (value: T) => R;
} & {
	_?: (value: T) => R;
};

/**
 * Handlers for Result type (declarative style: { tag: "Ok" | "Err" })
 */
export type DeclarativeResultHandlers<T, E, R> = {
	Ok?: (value: T) => R;
	Err?: (error: E) => R;
	_?: (result: { tag: "Ok"; value: T } | { tag: "Err"; error: E }) => R;
};

/**
 * Handlers for Option type (declarative style: { tag: "Some" | "None" })
 */
export type DeclarativeOptionHandlers<T, R> = {
	Some?: (value: T) => R;
	None?: () => R;
	_?: (option: { tag: "Some"; value: T } | { tag: "None" }) => R;
};

/**
 * Handlers for Result type (object-oriented style: Ok<T> | Err<E> classes)
 */
export type OOResultHandlers<T, E, R> = {
	Ok?: (value: T) => R;
	Err?: (error: E) => R;
	_?: (result: unknown) => R;
};

/**
 * Handlers for Option type (object-oriented style: Some<T> | None classes)
 */
export type OOOptionHandlers<T, R> = {
	Some?: (value: T) => R;
	None?: () => R;
	_?: (option: unknown) => R;
};

// ============================================================================
// Range Pattern Support
// ============================================================================

/** Range pattern for numeric matching */
export interface RangePattern {
	readonly start: number;
	readonly end: number;
	readonly inclusive: boolean;
}

/**
 * Create a range pattern for numeric matching
 * @param start - Start of range (inclusive)
 * @param end - End of range
 * @param inclusive - Whether end is inclusive (default: true, matches Rust's ..=)
 */
export function range(start: number, end: number, inclusive = true): RangePattern {
	return { start, end, inclusive };
}

/**
 * Check if a value is within a range pattern
 */
export function inRange(value: number, pattern: RangePattern): boolean {
	return pattern.inclusive
		? value >= pattern.start && value <= pattern.end
		: value >= pattern.start && value < pattern.end;
}

// ============================================================================
// Guard Arm Types
// ============================================================================

/** A match arm with a guard condition */
export interface GuardArm<T, R> {
	readonly when: (value: T) => boolean;
	readonly then: (value: T) => R;
}

/** A range match arm */
export interface RangeArm<R> {
	readonly range: RangePattern;
	readonly then: (value: number) => R;
}

/**
 * Create a guard arm for use with matchWithGuards
 */
export function when<T, R>(
	predicate: (value: T) => boolean,
	handler: (value: T) => R,
): GuardArm<T, R> {
	return { when: predicate, then: handler };
}

// ============================================================================
// Type Guards for Runtime Detection
// ============================================================================

/** Check if value is a tagged discriminated union */
function isTaggedUnion(value: unknown): value is { tag: string } {
	return (
		typeof value === "object" &&
		value !== null &&
		"tag" in value &&
		typeof (value as { tag: unknown }).tag === "string"
	);
}

/** Check if value is a declarative Result ({ tag: "Ok" | "Err" }) */
function isDeclarativeResult(
	value: unknown,
): value is { tag: "Ok"; value: unknown } | { tag: "Err"; error: unknown } {
	if (!isTaggedUnion(value)) return false;
	const tag = value.tag;
	return tag === "Ok" || tag === "Err";
}

/** Check if value is an ok-based Result ({ ok: true, value } | { ok: false, error }) */
function isOkBasedResult(
	value: unknown,
): value is { ok: true; value: unknown } | { ok: false; error: unknown } {
	return (
		typeof value === "object" &&
		value !== null &&
		"ok" in value &&
		typeof (value as { ok: unknown }).ok === "boolean"
	);
}

/** Check if value is a declarative Option ({ tag: "Some" | "None" }) */
function isDeclarativeOption(
	value: unknown,
): value is { tag: "Some"; value: unknown } | { tag: "None" } {
	if (!isTaggedUnion(value)) return false;
	const tag = value.tag;
	return tag === "Some" || tag === "None";
}

/** Check if value is an object-oriented Result (Ok | Err class instances) */
function isOOResult(value: unknown): value is { isOk(): boolean; isErr(): boolean } {
	return (
		typeof value === "object" &&
		value !== null &&
		"isOk" in value &&
		"isErr" in value &&
		typeof (value as { isOk: unknown }).isOk === "function" &&
		typeof (value as { isErr: unknown }).isErr === "function"
	);
}

/** Check if value is an object-oriented Option (Some | None class instances) */
function isOOOption(value: unknown): value is { isSome(): boolean; isNone(): boolean } {
	return (
		typeof value === "object" &&
		value !== null &&
		"isSome" in value &&
		"isNone" in value &&
		typeof (value as { isSome: unknown }).isSome === "function" &&
		typeof (value as { isNone: unknown }).isNone === "function"
	);
}

// ============================================================================
// Main match() Function
// ============================================================================

/**
 * Pattern match on a value and execute the corresponding handler.
 *
 * Supports:
 * - Discriminated unions (objects with `tag` property)
 * - Simple string enums (string literal unions)
 * - Literal values (strings, numbers, symbols)
 * - Result types (both declarative and object-oriented)
 * - Option types (both declarative and object-oriented)
 *
 * @example
 * // Discriminated union (enum with data)
 * type Message = { tag: "Move"; x: number; y: number } | { tag: "Quit" };
 * match(msg, {
 *   Move: ({ x, y }) => x + y,
 *   Quit: () => 0
 * });
 *
 * @example
 * // Simple string enum
 * type Direction = "North" | "South" | "East" | "West";
 * match(direction, {
 *   North: () => "up",
 *   _: () => "other"
 * });
 *
 * @example
 * // Result type
 * match(result, {
 *   Ok: (value) => value * 2,
 *   Err: (error) => -1
 * });
 */
export function match<T, R>(
	value: T,
	handlers: Record<string | symbol, ((v: unknown) => R) | undefined>,
): R {
	// 1. Handle object-oriented Result (Ok/Err class instances)
	if (isOOResult(value)) {
		if (value.isOk()) {
			const handler = handlers.Ok as ((v: unknown) => R) | undefined;
			if (handler) {
				return handler((value as unknown as { value: unknown }).value);
			}
		} else {
			const handler = handlers.Err as ((e: unknown) => R) | undefined;
			if (handler) {
				return handler((value as unknown as { error: unknown }).error);
			}
		}
		// Fall through to default handler
	}

	// 2. Handle object-oriented Option (Some/None class instances)
	else if (isOOOption(value)) {
		if (value.isSome()) {
			const handler = handlers.Some as ((v: unknown) => R) | undefined;
			if (handler) {
				return handler((value as unknown as { value: unknown }).value);
			}
		} else {
			const handler = handlers.None as (() => R) | undefined;
			if (handler) {
				return handler();
			}
		}
		// Fall through to default handler
	}

	// 3. Handle ok-based Result ({ ok: true, value } | { ok: false, error })
	// This is the format used by the rydshift transpiler
	// For Ok, handler receives { 0: value } to match tuple destructuring
	// For Err, handler receives { 0: error }
	else if (isOkBasedResult(value)) {
		if (value.ok) {
			const handler = handlers.Ok as ((v: unknown) => R) | undefined;
			if (handler) {
				// Wrap value in tuple-like object for destructuring: { 0: value }
				return handler({ 0: value.value });
			}
		} else {
			const handler = handlers.Err as ((e: unknown) => R) | undefined;
			if (handler) {
				// Wrap error in tuple-like object for destructuring: { 0: error }
				return handler({ 0: value.error });
			}
		}
		// Fall through to default handler
	}

	// 4. Handle declarative Result ({ tag: "Ok" | "Err" })
	else if (isDeclarativeResult(value)) {
		if (value.tag === "Ok") {
			const handler = handlers.Ok as ((v: unknown) => R) | undefined;
			if (handler) {
				return handler(value.value);
			}
		} else {
			const handler = handlers.Err as ((e: unknown) => R) | undefined;
			if (handler) {
				return handler(value.error);
			}
		}
		// Fall through to default handler
	}

	// 5. Handle declarative Option ({ tag: "Some" | "None" })
	else if (isDeclarativeOption(value)) {
		if (value.tag === "Some") {
			const handler = handlers.Some as ((v: unknown) => R) | undefined;
			if (handler) {
				return handler(value.value);
			}
		} else {
			const handler = handlers.None as (() => R) | undefined;
			if (handler) {
				return handler();
			}
		}
		// Fall through to default handler
	}

	// 5. Handle generic tagged discriminated union
	else if (isTaggedUnion(value)) {
		const tag = value.tag;
		const handler = handlers[tag] as ((v: unknown) => R) | undefined;
		if (handler) {
			return handler(value);
		}
		// Fall through to default handler
	}

	// 6. Handle simple values (strings, numbers, symbols)
	else if (
		typeof value === "string" ||
		typeof value === "number" ||
		typeof value === "symbol"
	) {
		const handler = handlers[value as string | symbol] as ((v: T) => R) | undefined;
		if (handler) {
			return handler(value);
		}
		// Fall through to default handler
	}

	// 7. Default/wildcard handler
	const defaultHandler = handlers._ as ((v: T) => R) | undefined;
	if (defaultHandler) {
		return defaultHandler(value);
	}

	// 8. No handler found - exhaustiveness check failed
	throw new Error(`No handler found for match value: ${JSON.stringify(value)}`);
}

// ============================================================================
// Guard-based Matching
// ============================================================================

/**
 * Match a value using guard conditions.
 * Evaluates guards in order and returns the result of the first matching handler.
 *
 * @example
 * matchWithGuards(n, [
 *   when(x => x < 0, () => "negative"),
 *   when(x => x > 100, () => "large"),
 *   when(() => true, () => "normal")
 * ]);
 */
export function matchWithGuards<T, R>(value: T, arms: GuardArm<T, R>[]): R {
	for (const arm of arms) {
		if (arm.when(value)) {
			return arm.then(value);
		}
	}
	throw new Error(`No guard matched for value: ${JSON.stringify(value)}`);
}

// ============================================================================
// Range Matching
// ============================================================================

/**
 * Match a numeric value against range patterns.
 *
 * @example
 * matchRange(n, [
 *   { range: range(1, 5), then: () => "small" },
 *   { range: range(6, 10), then: () => "medium" }
 * ], () => "other");
 */
export function matchRange<R>(
	value: number,
	arms: RangeArm<R>[],
	defaultHandler?: (value: number) => R,
): R {
	for (const arm of arms) {
		if (inRange(value, arm.range)) {
			return arm.then(value);
		}
	}
	if (defaultHandler) {
		return defaultHandler(value);
	}
	throw new Error(`No range matched for value: ${value}`);
}

// ============================================================================
// Utility Functions
// ============================================================================

/**
 * Extract variant data from a discriminated union by tag.
 * Throws if the value doesn't match the expected tag.
 *
 * @example
 * const msg: Message = { tag: "Move", x: 10, y: 20 };
 * const { x, y } = extract(msg, "Move");
 */
export function extract<T extends { tag: string }, Tag extends TagOf<T>>(
	value: T,
	tag: Tag,
): Omit<VariantOf<T, Tag>, "tag"> {
	if (value.tag !== tag) {
		throw new Error(`Expected tag "${String(tag)}" but got "${value.tag}"`);
	}
	const { tag: _tag, ...rest } = value as VariantOf<T, Tag>;
	return rest as Omit<VariantOf<T, Tag>, "tag">;
}

/**
 * Type guard to check if a discriminated union value matches a specific tag.
 *
 * @example
 * if (isVariant(msg, "Move")) {
 *   console.log(msg.x, msg.y); // TypeScript knows msg is Move variant
 * }
 */
export function isVariant<T extends { tag: string }, Tag extends TagOf<T>>(
	value: T,
	tag: Tag,
): value is VariantOf<T, Tag> {
	return value.tag === tag;
}

/**
 * Assert that a value matches a specific variant, narrowing the type.
 * Throws if the assertion fails.
 *
 * @example
 * assertVariant(msg, "Move");
 * console.log(msg.x, msg.y); // TypeScript knows msg is Move variant
 */
export function assertVariant<T extends { tag: string }, Tag extends TagOf<T>>(
	value: T,
	tag: Tag,
): asserts value is VariantOf<T, Tag> {
	if (value.tag !== tag) {
		throw new Error(`Expected variant "${String(tag)}" but got "${value.tag}"`);
	}
}

// ============================================================================
// Exhaustiveness Checking
// ============================================================================

/**
 * Helper for exhaustiveness checking in switch statements.
 * If TypeScript doesn't narrow the type to `never`, the switch is not exhaustive.
 *
 * @example
 * switch (msg.tag) {
 *   case "Move": return "move";
 *   case "Quit": return "quit";
 *   default: return exhaustive(msg); // Compile error if not exhaustive
 * }
 */
export function exhaustive(value: never): never {
	throw new Error(`Unhandled case: ${JSON.stringify(value)}`);
}
