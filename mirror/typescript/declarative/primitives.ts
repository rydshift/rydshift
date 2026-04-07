/**
 * Represents a value that is present.
 * @template T The type of the contained value
 */
export interface Some<T> {
	readonly tag: "Some";
	readonly value: T;
}

/**
 * Represents the absence of a value.
 */
export interface None {
	readonly tag: "None";
}

/**
 * A type that represents either a value (`Some<T>`) or no value (`None`).
 * This is a functional alternative to `null` or `undefined` that forces
 * explicit handling of the empty case.
 *
 * @template T The type of the contained value when present
 *
 * @example
 * ```ts
 * const maybeNumber: Option<number> = some(42);
 * const empty: Option<number> = none();
 *
 * // Pattern matching
 * const result = optionMatch(maybeNumber, {
 *   onSome: (n) => `Got ${n}`,
 *   onNone: () => "Nothing"
 * });
 * ```
 */
export type Option<T> = Some<T> | None;

/**
 * Creates a `Some` variant containing the given value.
 * @template T The type of the value
 * @param value The value to wrap
 * @returns An Option containing the value
 *
 * @example
 * ```ts
 * const opt = some(42); // Option<number> with value 42
 * ```
 */
export function some<T>(value: T): Option<T> {
	return { tag: "Some", value };
}

/**
 * Creates a `None` variant representing no value.
 * @template T The type parameter for the Option
 * @returns An empty Option
 *
 * @example
 * ```ts
 * const opt = none<number>(); // Option<number> with no value
 * ```
 */
export function none<T>(): Option<T> {
	return { tag: "None" };
}

/**
 * Type guard that checks if an Option is `Some`.
 * @param opt The Option to check
 * @returns `true` if the Option contains a value, narrowing the type to `Some<T>`
 *
 * @example
 * ```ts
 * if (isSome(opt)) {
 *   console.log(opt.value); // TypeScript knows opt.value exists
 * }
 * ```
 */
export function isSome<T>(opt: Option<T>): opt is Some<T> {
	return opt.tag === "Some";
}

/**
 * Type guard that checks if an Option is `None`.
 * @param opt The Option to check
 * @returns `true` if the Option is empty, narrowing the type to `None`
 */
export function isNone<T>(opt: Option<T>): opt is None {
	return opt.tag === "None";
}

/**
 * Returns `true` if the Option is `Some` and the predicate returns `true` for the contained value.
 * @param opt The Option to check
 * @param f The predicate function
 * @returns `true` if Some and predicate passes
 *
 * @example
 * ```ts
 * isSomeAnd(some(42), n => n > 0); // true
 * isSomeAnd(none(), n => n > 0);   // false
 * ```
 */
export function isSomeAnd<T>(opt: Option<T>, f: (value: T) => boolean): boolean {
	return isSome(opt) && f(opt.value);
}

/**
 * Returns `true` if the Option is `None` or the predicate returns `true` for the contained value.
 * @param opt The Option to check
 * @param f The predicate function
 * @returns `true` if None or predicate passes
 */
export function isNoneOr<T>(opt: Option<T>, f: (value: T) => boolean): boolean {
	return isNone(opt) || f(opt.value);
}

/**
 * Returns the contained value, throwing an error with the given message if `None`.
 * @param opt The Option to unwrap
 * @param msg The error message if None
 * @returns The contained value
 * @throws Error with the given message if None
 *
 * @example
 * ```ts
 * optionExpect(some(42), "Should have value"); // 42
 * optionExpect(none(), "Should have value");   // throws Error("Should have value")
 * ```
 */
export function optionExpect<T>(opt: Option<T>, msg: string): T {
	if (isSome(opt)) return opt.value;
	throw new Error(msg);
}

/**
 * Returns the contained value, throwing a generic error if `None`.
 * Prefer `optionExpect` for better error messages.
 * @param opt The Option to unwrap
 * @returns The contained value
 * @throws Error if None
 */
export function optionUnwrap<T>(opt: Option<T>): T {
	if (isSome(opt)) return opt.value;
	throw new Error("called `Option::unwrap()` on a `None` value");
}

/**
 * Returns the contained value or a default value if `None`.
 * @param opt The Option to unwrap
 * @param defaultValue The value to return if None
 * @returns The contained value or the default
 *
 * @example
 * ```ts
 * optionUnwrapOr(some(42), 0); // 42
 * optionUnwrapOr(none(), 0);   // 0
 * ```
 */
export function optionUnwrapOr<T>(opt: Option<T>, defaultValue: T): T {
	return isSome(opt) ? opt.value : defaultValue;
}

/**
 * Returns the contained value or computes a default from a function if `None`.
 * @param opt The Option to unwrap
 * @param f Function that produces the default value
 * @returns The contained value or the computed default
 *
 * @example
 * ```ts
 * optionUnwrapOrElse(none(), () => expensiveComputation()); // Only calls function if None
 * ```
 */
export function optionUnwrapOrElse<T>(opt: Option<T>, f: () => T): T {
	return isSome(opt) ? opt.value : f();
}

/**
 * Returns the contained value or a type's default value if `None`.
 * Note: In TypeScript, this returns an empty string cast to T, which may not be meaningful for all types.
 * @param opt The Option to unwrap
 * @returns The contained value or a default
 */
export function optionUnwrapOrDefault<T>(opt: Option<T>): T {
	return isSome(opt) ? opt.value : ("" as unknown as T);
}

/**
 * Transforms the contained value using the given function, if present.
 * @template T The input value type
 * @template U The output value type
 * @param opt The Option to transform
 * @param f The transformation function
 * @returns A new Option with the transformed value, or None
 *
 * @example
 * ```ts
 * optionMap(some(42), n => n * 2); // some(84)
 * optionMap(none(), n => n * 2);   // none()
 * ```
 */
export function optionMap<T, U>(opt: Option<T>, f: (value: T) => U): Option<U> {
	return isSome(opt) ? some(f(opt.value)) : none();
}

/**
 * Returns the transformed value or a default if `None`.
 * @param opt The Option to transform
 * @param defaultValue The value to return if None
 * @param f The transformation function
 * @returns The transformed value or the default
 */
export function optionMapOr<T, U>(opt: Option<T>, defaultValue: U, f: (value: T) => U): U {
	return isSome(opt) ? f(opt.value) : defaultValue;
}

/**
 * Returns the transformed value or computes a default if `None`.
 * @param opt The Option to transform
 * @param defaultFn Function that produces the default value
 * @param f The transformation function
 * @returns The transformed value or the computed default
 */
export function optionMapOrElse<T, U>(opt: Option<T>, defaultFn: () => U, f: (value: T) => U): U {
	return isSome(opt) ? f(opt.value) : defaultFn();
}

/**
 * Calls the provided function with the contained value (if any) for side effects.
 * Returns the original Option unchanged.
 * @param opt The Option to inspect
 * @param f The function to call with the value
 * @returns The original Option
 *
 * @example
 * ```ts
 * optionInspect(some(42), n => console.log(n)); // logs 42, returns some(42)
 * ```
 */
export function optionInspect<T>(opt: Option<T>, f: (value: T) => void): Option<T> {
	if (isSome(opt)) f(opt.value);
	return opt;
}

/**
 * Converts an Option to a Result, using the provided error if `None`.
 * @param opt The Option to convert
 * @param err The error value to use if None
 * @returns Ok with the value if Some, Err with the provided error if None
 *
 * @example
 * ```ts
 * okOr(some(42), "missing"); // ok(42)
 * okOr(none(), "missing");   // error("missing")
 * ```
 */
export function okOr<T, E>(opt: Option<T>, err: E): Result<T, E> {
	return isSome(opt) ? ok(opt.value) : error(err);
}

/**
 * Converts an Option to a Result, computing the error if `None`.
 * @param opt The Option to convert
 * @param errFn Function that produces the error value
 * @returns Ok with the value if Some, Err with the computed error if None
 */
export function okOrElse<T, E>(opt: Option<T>, errFn: () => E): Result<T, E> {
	return isSome(opt) ? ok(opt.value) : error(errFn());
}

/**
 * Returns `None` if the Option is `None`, otherwise returns the other Option.
 * @param opt The first Option
 * @param other The Option to return if the first is Some
 * @returns None if the first is None, otherwise the second Option
 */
export function optionAnd<T, U>(opt: Option<T>, other: Option<U>): Option<U> {
	return isSome(opt) ? other : none();
}

/**
 * Returns `None` if the Option is `None`, otherwise calls the function with the
 * contained value and returns the result.
 * Also known as `flatMap` or `chain` in other libraries.
 * @param opt The Option to chain
 * @param f Function that returns a new Option
 * @returns The result of the function, or None
 *
 * @example
 * ```ts
 * const safeDivide = (n: number) => n === 0 ? none() : some(100 / n);
 * andThen(some(5), safeDivide); // some(20)
 * andThen(some(0), safeDivide); // none()
 * ```
 */
export function andThen<T, U>(opt: Option<T>, f: (value: T) => Option<U>): Option<U> {
	return isSome(opt) ? f(opt.value) : none();
}

/**
 * Returns the Option if it is `Some`, otherwise returns the other Option.
 * @param opt The first Option
 * @param other The fallback Option
 * @returns The first Option if Some, otherwise the second
 */
export function optionOr<T>(opt: Option<T>, other: Option<T>): Option<T> {
	return isSome(opt) ? opt : other;
}

/**
 * Returns the Option if it is `Some`, otherwise computes and returns another Option.
 * @param opt The first Option
 * @param f Function that produces the fallback Option
 * @returns The first Option if Some, otherwise the computed Option
 */
export function optionOrElse<T>(opt: Option<T>, f: () => Option<T>): Option<T> {
	return isSome(opt) ? opt : f();
}

/**
 * Returns `None` if the Option is `None`, or if the predicate returns `false` for the contained value.
 * @param opt The Option to filter
 * @param predicate The predicate function
 * @returns The original Option if Some and predicate passes, otherwise None
 *
 * @example
 * ```ts
 * optionFilter(some(42), n => n > 0);  // some(42)
 * optionFilter(some(-1), n => n > 0);  // none()
 * ```
 */
export function optionFilter<T>(opt: Option<T>, predicate: (value: T) => boolean): Option<T> {
	return isSome(opt) && predicate(opt.value) ? opt : none();
}

/**
 * Returns `Some` if exactly one of the Options is `Some`, otherwise returns `None`.
 * @param opt The first Option
 * @param other The second Option
 * @returns Some if exactly one is Some, otherwise None
 */
export function optionXor<T>(opt: Option<T>, other: Option<T>): Option<T> {
	if (isSome(opt) && isNone(other)) return opt;
	if (isNone(opt) && isSome(other)) return other;
	return none();
}

/**
 * Combines two Options into an Option of a tuple.
 * @param opt The first Option
 * @param other The second Option
 * @returns Some with a tuple if both are Some, otherwise None
 *
 * @example
 * ```ts
 * optionZip(some(1), some("a")); // some([1, "a"])
 * optionZip(some(1), none());    // none()
 * ```
 */
export function optionZip<T, U>(opt: Option<T>, other: Option<U>): Option<[T, U]> {
	return isSome(opt) && isSome(other) ? some([opt.value, other.value]) : none();
}

/**
 * Combines two Options using a function.
 * @param opt The first Option
 * @param other The second Option
 * @param f Function to combine the values
 * @returns Some with the combined value if both are Some, otherwise None
 */
export function optionZipWith<T, U, R>(opt: Option<T>, other: Option<U>, f: (a: T, b: U) => R): Option<R> {
	return isSome(opt) && isSome(other) ? some(f(opt.value, other.value)) : none();
}

/**
 * Flattens a nested Option.
 * @param opt An Option containing an Option
 * @returns The inner Option
 *
 * @example
 * ```ts
 * optionFlatten(some(some(42))); // some(42)
 * optionFlatten(some(none()));   // none()
 * optionFlatten(none());         // none()
 * ```
 */
export function optionFlatten<T>(opt: Option<Option<T>>): Option<T> {
	return isSome(opt) ? opt.value : none();
}

/**
 * Transposes an Option of a Result into a Result of an Option.
 * @param opt An Option containing a Result
 * @returns Ok(None) if None, Ok(Some(v)) if Some(Ok(v)), Err(e) if Some(Err(e))
 */
export function optionTranspose<T, E>(opt: Option<Result<T, E>>): Result<Option<T>, E> {
	if (isNone(opt)) return ok(none());
	if (isOk(opt.value)) return ok(some(opt.value.value));
	return error(opt.value.error);
}

/**
 * Pattern matches on an Option, calling the appropriate handler.
 * @param opt The Option to match
 * @param handlers Object with `onSome` and `onNone` handlers
 * @returns The result of the called handler
 *
 * @example
 * ```ts
 * optionMatch(some(42), {
 *   onSome: (n) => `Value: ${n}`,
 *   onNone: () => "No value"
 * }); // "Value: 42"
 * ```
 */
export function optionMatch<T, U>(opt: Option<T>, { onSome, onNone }: { onSome: (value: T) => U; onNone: () => U }): U {
	return isSome(opt) ? onSome(opt.value) : onNone();
}

/**
 * Creates an Option from a nullable value.
 * Returns `Some` if the value is not `null` or `undefined`, otherwise returns `None`.
 * @template T The type of the value
 * @param value The potentially nullable value
 * @returns Some with the value if present, None otherwise
 *
 * @example
 * ```ts
 * fromNullable(42);        // some(42)
 * fromNullable(null);      // none()
 * fromNullable(undefined); // none()
 * ```
 */
export function fromNullable<T>(value: T | null | undefined): Option<NonNullable<T>> {
	return value != null ? some(value as NonNullable<T>) : none();
}

/**
 * Executes a function and wraps the result in an Option.
 * Returns `Some` with the result if the function succeeds, `None` if it throws.
 * @template T The return type of the function
 * @param fn The function to execute
 * @returns Some with the result on success, None on error
 *
 * @example
 * ```ts
 * optionFromThrowable(() => JSON.parse('{"a":1}')); // some({a: 1})
 * optionFromThrowable(() => JSON.parse('invalid')); // none()
 * ```
 */
export function optionFromThrowable<T>(fn: () => T): Option<T> {
	try {
		return some(fn());
	} catch {
		return none();
	}
}

/**
 * Executes an async function and wraps the result in an Option.
 * Returns `Some` with the result if the promise resolves, `None` if it rejects.
 * @template T The resolved type of the promise
 * @param fn The async function to execute
 * @returns Promise resolving to Some with the result on success, None on error
 *
 * @example
 * ```ts
 * await optionFromThrowableAsync(() => fetch('/api').then(r => r.json())); // some(data) or none()
 * ```
 */
export async function optionFromThrowableAsync<T>(fn: () => Promise<T>): Promise<Option<T>> {
	try {
		return some(await fn());
	} catch {
		return none();
	}
}

/**
 * Grouped export of all Option functions for convenient access.
 *
 * @example
 * ```ts
 * import { Option } from "@rydshift/mirror/declarative";
 *
 * const opt = Option.some(42);
 * const doubled = Option.map(opt, n => n * 2);
 * ```
 */
export const Option = {
	some,
	none,
	isSome,
	isNone,
	isSomeAnd,
	isNoneOr,
	expect: optionExpect,
	unwrap: optionUnwrap,
	unwrapOr: optionUnwrapOr,
	unwrapOrElse: optionUnwrapOrElse,
	unwrapOrDefault: optionUnwrapOrDefault,
	map: optionMap,
	mapOr: optionMapOr,
	mapOrElse: optionMapOrElse,
	inspect: optionInspect,
	okOr,
	okOrElse,
	and: optionAnd,
	andThen,
	or: optionOr,
	orElse: optionOrElse,
	filter: optionFilter,
	xor: optionXor,
	zip: optionZip,
	zipWith: optionZipWith,
	flatten: optionFlatten,
	transpose: optionTranspose,
	match: optionMatch,
	fromNullable,
	fromThrowable: optionFromThrowable,
	fromThrowableAsync: optionFromThrowableAsync,
};

/**
 * Represents a successful result containing a value.
 * @template T The type of the success value
 */
export interface Ok<T> {
	readonly tag: "Ok";
	readonly value: T;
}

/**
 * Represents a failed result containing an error.
 * @template E The type of the error
 */
export interface Err<E> {
	readonly tag: "Err";
	readonly error: E;
}

/**
 * A type that represents either success (`Ok<T>`) or failure (`Err<E>`).
 * This is used for operations that can fail, providing a type-safe alternative
 * to exceptions.
 *
 * @template T The type of the success value
 * @template E The type of the error value
 *
 * @example
 * ```ts
 * function divide(a: number, b: number): Result<number, string> {
 *   if (b === 0) return error("Division by zero");
 *   return ok(a / b);
 * }
 *
 * const result = divide(10, 2);
 * resultMatch(result, {
 *   onOk: (n) => console.log(`Result: ${n}`),
 *   onErr: (e) => console.error(`Error: ${e}`)
 * });
 * ```
 */
export type Result<T, E> = Ok<T> | Err<E>;

/**
 * Creates an `Ok` variant representing success with the given value.
 * @template T The type of the success value
 * @template E The type of the error (defaults to `never`)
 * @param value The success value
 * @returns A Result representing success
 *
 * @example
 * ```ts
 * const result = ok(42); // Result<number, never>
 * ```
 */
export function ok<T, E = never>(value: T): Result<T, E> {
	return { tag: "Ok", value };
}

/**
 * Creates an `Err` variant representing failure with the given error.
 * @template T The type of the success value (defaults to `never`)
 * @template E The type of the error
 * @param err The error value
 * @returns A Result representing failure
 *
 * @example
 * ```ts
 * const result = error("Something went wrong"); // Result<never, string>
 * ```
 */
export function error<T = never, E = unknown>(err: E): Result<T, E> {
	return { tag: "Err", error: err };
}

/**
 * Type guard that checks if a Result is `Ok`.
 * @param res The Result to check
 * @returns `true` if the Result is successful, narrowing the type to `Ok<T>`
 *
 * @example
 * ```ts
 * if (isOk(result)) {
 *   console.log(result.value); // TypeScript knows result.value exists
 * }
 * ```
 */
export function isOk<T, E>(res: Result<T, E>): res is Ok<T> {
	return res.tag === "Ok";
}

/**
 * Type guard that checks if a Result is `Err`.
 * @param res The Result to check
 * @returns `true` if the Result is a failure, narrowing the type to `Err<E>`
 */
export function isErr<T, E>(res: Result<T, E>): res is Err<E> {
	return res.tag === "Err";
}

/**
 * Returns `true` if the Result is `Ok` and the predicate returns `true` for the contained value.
 * @param res The Result to check
 * @param f The predicate function
 * @returns `true` if Ok and predicate passes
 */
export function isOkAnd<T, E>(res: Result<T, E>, f: (value: T) => boolean): boolean {
	return isOk(res) && f(res.value);
}

/**
 * Returns `true` if the Result is `Err` and the predicate returns `true` for the contained error.
 * @param res The Result to check
 * @param f The predicate function
 * @returns `true` if Err and predicate passes
 */
export function isErrAnd<T, E>(res: Result<T, E>, f: (error: E) => boolean): boolean {
	return isErr(res) && f(res.error);
}

/**
 * Converts a Result to an Option, discarding the error if present.
 * @param res The Result to convert
 * @returns Some with the value if Ok, None if Err
 *
 * @example
 * ```ts
 * toOk(ok(42));           // some(42)
 * toOk(error("failed"));  // none()
 * ```
 */
export function toOk<T, E>(res: Result<T, E>): Option<T> {
	return isOk(res) ? some(res.value) : none();
}

/**
 * Converts a Result to an Option containing the error, discarding the value if present.
 * @param res The Result to convert
 * @returns Some with the error if Err, None if Ok
 */
export function toErr<T, E>(res: Result<T, E>): Option<E> {
	return isErr(res) ? some(res.error) : none();
}

/**
 * Returns the contained value, throwing an error with the given message if `Err`.
 * @param res The Result to unwrap
 * @param msg The error message prefix if Err
 * @returns The contained value
 * @throws Error with the given message and error details if Err
 */
export function resultExpect<T, E>(res: Result<T, E>, msg: string): T {
	if (isOk(res)) return res.value;
	throw new Error(`${msg}: ${res.error}`);
}

/**
 * Returns the contained error, throwing an error with the given message if `Ok`.
 * @param res The Result to unwrap
 * @param msg The error message prefix if Ok
 * @returns The contained error
 * @throws Error with the given message if Ok
 */
export function expectErr<T, E>(res: Result<T, E>, msg: string): E {
	if (isErr(res)) return res.error;
	throw new Error(`${msg}: ${res.value}`);
}

/**
 * Returns the contained value, throwing a generic error if `Err`.
 * Prefer `resultExpect` for better error messages.
 * @param res The Result to unwrap
 * @returns The contained value
 * @throws Error if Err
 */
export function resultUnwrap<T, E>(res: Result<T, E>): T {
	if (isOk(res)) return res.value;
	throw new Error(`called \`Result::unwrap()\` on an \`Err\` value: ${(res as Err<E>).error}`);
}

/**
 * Returns the contained error, throwing a generic error if `Ok`.
 * @param res The Result to unwrap
 * @returns The contained error
 * @throws Error if Ok
 */
export function unwrapErr<T, E>(res: Result<T, E>): E {
	if (isErr(res)) return res.error;
	throw new Error(`called \`Result::unwrap_err()\` on an \`Ok\` value: ${(res as Ok<T>).value}`);
}

/**
 * Returns the contained value or a default value if `Err`.
 * @param res The Result to unwrap
 * @param defaultValue The value to return if Err
 * @returns The contained value or the default
 */
export function resultUnwrapOr<T, E>(res: Result<T, E>, defaultValue: T): T {
	return isOk(res) ? res.value : defaultValue;
}

/**
 * Returns the contained value or computes a default from the error if `Err`.
 * @param res The Result to unwrap
 * @param f Function that takes the error and produces a default value
 * @returns The contained value or the computed default
 */
export function resultUnwrapOrElse<T, E>(res: Result<T, E>, f: (error: E) => T): T {
	return isOk(res) ? res.value : f(res.error);
}

/**
 * Returns the contained value or a type's default value if `Err`.
 * @param res The Result to unwrap
 * @returns The contained value or a default
 */
export function resultUnwrapOrDefault<T, E>(res: Result<T, E>): T {
	return isOk(res) ? res.value : ("" as unknown as T);
}

/**
 * Transforms the contained value using the given function, if successful.
 * @template T The input value type
 * @template U The output value type
 * @template E The error type
 * @param res The Result to transform
 * @param f The transformation function
 * @returns A new Result with the transformed value, or the original Err
 *
 * @example
 * ```ts
 * resultMap(ok(42), n => n * 2);     // ok(84)
 * resultMap(error("fail"), n => n);  // error("fail")
 * ```
 */
export function resultMap<T, U, E>(res: Result<T, E>, f: (value: T) => U): Result<U, E> {
	return isOk(res) ? ok(f(res.value)) : error(res.error);
}

/**
 * Returns the transformed value or a default if `Err`.
 * @param res The Result to transform
 * @param defaultValue The value to return if Err
 * @param f The transformation function
 * @returns The transformed value or the default
 */
export function resultMapOr<T, U, E>(res: Result<T, E>, defaultValue: U, f: (value: T) => U): U {
	return isOk(res) ? f(res.value) : defaultValue;
}

/**
 * Returns the transformed value or computes a default from the error if `Err`.
 * @param res The Result to transform
 * @param defaultFn Function that takes the error and produces a default
 * @param f The transformation function
 * @returns The transformed value or the computed default
 */
export function resultMapOrElse<T, U, E>(res: Result<T, E>, defaultFn: (error: E) => U, f: (value: T) => U): U {
	return isOk(res) ? f(res.value) : defaultFn(res.error);
}

/**
 * Transforms the contained error using the given function, if failed.
 * @param res The Result to transform
 * @param f The error transformation function
 * @returns A new Result with the transformed error, or the original Ok
 *
 * @example
 * ```ts
 * mapErr(error("fail"), e => new Error(e)); // error(Error("fail"))
 * mapErr(ok(42), e => new Error(e));        // ok(42)
 * ```
 */
export function mapErr<T, E, F>(res: Result<T, E>, f: (error: E) => F): Result<T, F> {
	return isOk(res) ? ok(res.value) : error(f(res.error));
}

/**
 * Calls the provided function with the contained value (if Ok) for side effects.
 * Returns the original Result unchanged.
 * @param res The Result to inspect
 * @param f The function to call with the value
 * @returns The original Result
 */
export function resultInspect<T, E>(res: Result<T, E>, f: (value: T) => void): Result<T, E> {
	if (isOk(res)) f(res.value);
	return res;
}

/**
 * Calls the provided function with the contained error (if Err) for side effects.
 * Returns the original Result unchanged.
 * @param res The Result to inspect
 * @param f The function to call with the error
 * @returns The original Result
 */
export function inspectErr<T, E>(res: Result<T, E>, f: (error: E) => void): Result<T, E> {
	if (isErr(res)) f(res.error);
	return res;
}

/**
 * Returns the other Result if this is `Ok`, otherwise returns this `Err`.
 * @param res The first Result
 * @param other The Result to return if the first is Ok
 * @returns The error if first is Err, otherwise the second Result
 */
export function resultAnd<T, U, E>(res: Result<T, E>, other: Result<U, E>): Result<U, E> {
	return isOk(res) ? other : error(res.error);
}

/**
 * Calls the function with the contained value if `Ok`, otherwise returns the `Err`.
 * Also known as `flatMap` or `chain` in other libraries.
 * @param res The Result to chain
 * @param f Function that returns a new Result
 * @returns The result of the function, or the original Err
 *
 * @example
 * ```ts
 * const safeDivide = (n: number) => n === 0 ? error("div by zero") : ok(100 / n);
 * resultAndThen(ok(5), safeDivide);  // ok(20)
 * resultAndThen(ok(0), safeDivide);  // error("div by zero")
 * ```
 */
export function resultAndThen<T, U, E>(res: Result<T, E>, f: (value: T) => Result<U, E>): Result<U, E> {
	return isOk(res) ? f(res.value) : error(res.error);
}

/**
 * Returns this Result if `Ok`, otherwise returns the other Result.
 * @param res The first Result
 * @param other The fallback Result
 * @returns The first Result if Ok, otherwise the second
 */
export function resultOr<T, E, F>(res: Result<T, E>, other: Result<T, F>): Result<T, F> {
	return isOk(res) ? ok(res.value) : other;
}

/**
 * Returns this Result if `Ok`, otherwise calls the function with the error and returns the result.
 * @param res The first Result
 * @param f Function that takes the error and returns a fallback Result
 * @returns The first Result if Ok, otherwise the computed Result
 */
export function resultOrElse<T, E, F>(res: Result<T, E>, f: (error: E) => Result<T, F>): Result<T, F> {
	return isOk(res) ? ok(res.value) : f(res.error);
}

/**
 * Flattens a nested Result.
 * @param res A Result containing a Result
 * @returns The inner Result
 *
 * @example
 * ```ts
 * resultFlatten(ok(ok(42)));      // ok(42)
 * resultFlatten(ok(error("e")));  // error("e")
 * resultFlatten(error("outer"));  // error("outer")
 * ```
 */
export function resultFlatten<T, E>(res: Result<Result<T, E>, E>): Result<T, E> {
	return isOk(res) ? res.value : error(res.error);
}

/**
 * Transposes a Result of an Option into an Option of a Result.
 * @param res A Result containing an Option
 * @returns None if Ok(None), Some(Ok(v)) if Ok(Some(v)), Some(Err(e)) if Err(e)
 */
export function resultTranspose<T, E>(res: Result<Option<T>, E>): Option<Result<T, E>> {
	if (isErr(res)) return some(error(res.error));
	if (isNone(res.value)) return none();
	return some(ok(res.value.value));
}

/**
 * Pattern matches on a Result, calling the appropriate handler.
 * @param res The Result to match
 * @param handlers Object with `onOk` and `onErr` handlers
 * @returns The result of the called handler
 *
 * @example
 * ```ts
 * resultMatch(ok(42), {
 *   onOk: (n) => `Value: ${n}`,
 *   onErr: (e) => `Error: ${e}`
 * }); // "Value: 42"
 * ```
 */
export function resultMatch<T, E, U>(res: Result<T, E>, { onOk, onErr }: { onOk: (value: T) => U; onErr: (error: E) => U }): U {
	return isOk(res) ? onOk(res.value) : onErr(res.error);
}

/**
 * Executes a function and wraps the result in a Result.
 * Returns `Ok` with the result if the function succeeds, `Err` with the caught error if it throws.
 * @template T The return type of the function
 * @template E The error type (defaults to Error)
 * @param fn The function to execute
 * @returns Ok with the result on success, Err with the error on failure
 *
 * @example
 * ```ts
 * resultFromThrowable(() => JSON.parse('{"a":1}')); // ok({a: 1})
 * resultFromThrowable(() => JSON.parse('invalid')); // err(SyntaxError: ...)
 * ```
 */
export function resultFromThrowable<T, E = Error>(fn: () => T): Result<T, E> {
	try {
		return ok(fn());
	} catch (e) {
		return error(e as E);
	}
}

/**
 * Executes an async function and wraps the result in a Result.
 * Returns `Ok` with the result if the promise resolves, `Err` with the error if it rejects.
 * @template T The resolved type of the promise
 * @template E The error type (defaults to Error)
 * @param fn The async function to execute
 * @returns Promise resolving to Ok with the result on success, Err with the error on failure
 *
 * @example
 * ```ts
 * await resultFromThrowableAsync(() => fetch('/api').then(r => r.json())); // ok(data) or err(error)
 * ```
 */
export async function resultFromThrowableAsync<T, E = Error>(fn: () => Promise<T>): Promise<Result<T, E>> {
	try {
		return ok(await fn());
	} catch (e) {
		return error(e as E);
	}
}

/**
 * Converts a Promise into a Result.
 * Returns `Ok` with the resolved value, or `Err` with the rejection reason.
 * @template T The resolved type of the promise
 * @template E The error type (defaults to Error)
 * @param promise The promise to convert
 * @returns Promise resolving to Ok with the value on resolve, Err with the error on reject
 *
 * @example
 * ```ts
 * await fromPromise(fetch('/api').then(r => r.json())); // ok(data) or err(error)
 * await fromPromise(Promise.reject(new Error('fail'))); // err(Error: fail)
 * ```
 */
export async function fromPromise<T, E = Error>(promise: Promise<T>): Promise<Result<T, E>> {
	try {
		return ok(await promise);
	} catch (e) {
		return error(e as E);
	}
}

/**
 * Grouped export of all Result functions for convenient access.
 *
 * @example
 * ```ts
 * import { Result } from "@rydshift/mirror/declarative";
 *
 * const res = Result.ok(42);
 * const doubled = Result.map(res, n => n * 2);
 * ```
 */
export const Result = {
	ok,
	err: error,
	isOk,
	isErr,
	isOkAnd,
	isErrAnd,
	toOk,
	toErr,
	expect: resultExpect,
	expectErr,
	unwrap: resultUnwrap,
	unwrapErr,
	unwrapOr: resultUnwrapOr,
	unwrapOrElse: resultUnwrapOrElse,
	unwrapOrDefault: resultUnwrapOrDefault,
	map: resultMap,
	mapOr: resultMapOr,
	mapOrElse: resultMapOrElse,
	mapErr,
	inspect: resultInspect,
	inspectErr,
	and: resultAnd,
	andThen: resultAndThen,
	or: resultOr,
	orElse: resultOrElse,
	flatten: resultFlatten,
	transpose: resultTranspose,
	match: resultMatch,
	fromThrowable: resultFromThrowable,
	fromThrowableAsync: resultFromThrowableAsync,
	fromPromise,
};

/**
 * A structured error type inspired by Rust's `thiserror` crate.
 * Provides a consistent error format with a kind tag, message, and optional source error.
 *
 * @template K The literal string type for the error kind
 *
 * @example
 * ```ts
 * const NetworkError = defineThisError("NetworkError");
 * const err = NetworkError("Connection refused");
 * // { kind: "NetworkError", message: "Connection refused" }
 * ```
 */
export interface ThisError<K extends string = string> {
	readonly kind: K;
	readonly message: string;
	readonly source?: Error;
}

/**
 * Creates a ThisError with the given kind, message, and optional source error.
 * @param kind The error kind identifier
 * @param message The error message
 * @param source Optional underlying error that caused this error
 * @returns A ThisError object
 *
 * @example
 * ```ts
 * const err = createThisError("ValidationError", "Invalid email format");
 * ```
 */
export function createThisError<K extends string>(kind: K, message: string, source?: Error): ThisError<K> {
	return { kind, message, source };
}

/**
 * Creates a factory function for creating errors of a specific kind.
 * Useful for defining error types that can be reused throughout an application.
 * @param kind The error kind identifier
 * @returns A function that creates ThisError objects with the specified kind
 *
 * @example
 * ```ts
 * const NetworkError = defineThisError("NetworkError");
 * const err1 = NetworkError("Connection refused");
 * const err2 = NetworkError("Timeout", originalError);
 * ```
 */
export function defineThisError<K extends string>(kind: K) {
	return (message: string, source?: Error): ThisError<K> => ({
		kind,
		message,
		source,
	});
}

/**
 * Converts a ThisError to a standard JavaScript Error object.
 * The error name is set to the kind, and the cause is set to the source error if present.
 * @param e The ThisError to convert
 * @returns A standard Error object
 *
 * @example
 * ```ts
 * const thisErr = createThisError("ParseError", "Invalid JSON");
 * throw thisErrorToError(thisErr);
 * ```
 */
export function thisErrorToError(e: ThisError): Error {
	const err = new Error(e.message);
	err.name = e.kind;
	if (e.source) err.cause = e.source;
	return err;
}

/**
 * Grouped export of all ThisError functions for convenient access.
 */
export const ThisError = {
	create: createThisError,
	define: defineThisError,
	toError: thisErrorToError,
};
