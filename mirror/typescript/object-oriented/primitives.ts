// Option types

export class Some<T> {
	readonly value: T;

	constructor(value: T) {
		this.value = value;
	}

	isSome(): this is Some<T> {
		return true;
	}

	isNone(): this is None {
		return false;
	}

	isSomeAnd(f: (value: T) => boolean): boolean {
		return f(this.value);
	}

	isNoneOr(f: (value: T) => boolean): boolean {
		return f(this.value);
	}

	expect(_msg: string): T {
		return this.value;
	}

	unwrap(): T {
		return this.value;
	}

	unwrapOr(_defaultValue: T): T {
		return this.value;
	}

	unwrapOrElse(_f: () => T): T {
		return this.value;
	}

	unwrapOrDefault(): T {
		return this.value;
	}

	map<U>(f: (value: T) => U): Some<U> {
		return new Some(f(this.value));
	}

	mapOr<U>(_defaultValue: U, f: (value: T) => U): U {
		return f(this.value);
	}

	mapOrElse<U>(_defaultFn: () => U, f: (value: T) => U): U {
		return f(this.value);
	}

	inspect(f: (value: T) => void): Some<T> {
		f(this.value);
		return this;
	}

	okOr<E>(_err: E): Result<T, E> {
		return new Ok(this.value);
	}

	okOrElse<E>(_errFn: () => E): Result<T, E> {
		return new Ok(this.value);
	}

	and<U>(other: Option<U>): Option<U> {
		return other;
	}

	andThen<U>(f: (value: T) => Option<U>): Option<U> {
		return f(this.value);
	}

	or(_other: Option<T>): Some<T> {
		return this;
	}

	orElse(_f: () => Option<T>): Some<T> {
		return this;
	}

	filter(predicate: (value: T) => boolean): Option<T> {
		if (predicate(this.value)) {
			return this;
		}
		return new None();
	}

	xor(other: Option<T>): Option<T> {
		if (other.isNone()) {
			return this;
		}
		return new None();
	}

	zip<U>(other: Option<U>): Option<[T, U]> {
		if (other.isSome()) {
			return new Some([this.value, other.value] as [T, U]);
		}
		return new None();
	}

	zipWith<U, R>(other: Option<U>, f: (a: T, b: U) => R): Option<R> {
		if (other.isSome()) {
			return new Some(f(this.value, other.value));
		}
		return new None();
	}

	flatten<U>(this: Some<Option<U>>): Option<U> {
		return this.value;
	}

	transpose<U, E>(this: Some<Result<U, E>>): Result<Option<U>, E> {
		if (this.value.isOk()) {
			return new Ok(new Some(this.value.value));
		}
		return new Err(this.value.error);
	}
}

export class None {
	isSome(): this is Some<never> {
		return false;
	}

	isNone(): this is None {
		return true;
	}

	isSomeAnd(_f: (value: never) => boolean): boolean {
		return false;
	}

	isNoneOr(_f: (value: never) => boolean): boolean {
		return true;
	}

	expect(msg: string): never {
		throw new Error(msg);
	}

	unwrap(): never {
		throw new Error("called `Option::unwrap()` on a `None` value");
	}

	unwrapOr<T>(defaultValue: T): T {
		return defaultValue;
	}

	unwrapOrElse<T>(f: () => T): T {
		return f();
	}

	unwrapOrDefault<T>(): T {
		return "" as unknown as T;
	}

	map<U>(_f: (value: never) => U): None {
		return this;
	}

	mapOr<U>(defaultValue: U, _f: (value: never) => U): U {
		return defaultValue;
	}

	mapOrElse<U>(defaultFn: () => U, _f: (value: never) => U): U {
		return defaultFn();
	}

	inspect(_f: (value: never) => void): None {
		return this;
	}

	okOr<T, E>(err: E): Result<T, E> {
		return new Err(err);
	}

	okOrElse<T, E>(errFn: () => E): Result<T, E> {
		return new Err(errFn());
	}

	and<U>(_other: Option<U>): None {
		return this;
	}

	andThen<U>(_f: (value: never) => Option<U>): None {
		return this;
	}

	or<T>(other: Option<T>): Option<T> {
		return other;
	}

	orElse<T>(f: () => Option<T>): Option<T> {
		return f();
	}

	filter(_predicate: (value: never) => boolean): None {
		return this;
	}

	xor<T>(other: Option<T>): Option<T> {
		return other;
	}

	zip<U>(_other: Option<U>): None {
		return this;
	}

	zipWith<U, R>(_other: Option<U>, _f: (a: never, b: U) => R): None {
		return this;
	}

	flatten(): None {
		return this;
	}

	transpose<U, E>(): Result<Option<U>, E> {
		return new Ok(new None());
	}
}

export type Option<T> = Some<T> | None;

export const Option = {
	some<T>(value: T): Option<T> {
		return new Some(value);
	},
	none<T>(): Option<T> {
		return new None();
	},
};

// Result types

export class Ok<T> {
	readonly value: T;

	constructor(value: T) {
		this.value = value;
	}

	isOk(): this is Ok<T> {
		return true;
	}

	isErr(): this is Err<never> {
		return false;
	}

	isOkAnd(f: (value: T) => boolean): boolean {
		return f(this.value);
	}

	isErrAnd(_f: (error: never) => boolean): boolean {
		return false;
	}

	ok(): Option<T> {
		return new Some(this.value);
	}

	err(): Option<never> {
		return new None();
	}

	expect(_msg: string): T {
		return this.value;
	}

	expectErr(msg: string): never {
		throw new Error(`${msg}: ${this.value}`);
	}

	unwrap(): T {
		return this.value;
	}

	unwrapErr(): never {
		throw new Error(
			`called \`Result::unwrap_err()\` on an \`Ok\` value: ${this.value}`,
		);
	}

	unwrapOr(_defaultValue: T): T {
		return this.value;
	}

	unwrapOrElse(_f: (error: never) => T): T {
		return this.value;
	}

	unwrapOrDefault(): T {
		return this.value;
	}

	map<U>(f: (value: T) => U): Ok<U> {
		return new Ok(f(this.value));
	}

	mapOr<U>(_defaultValue: U, f: (value: T) => U): U {
		return f(this.value);
	}

	mapOrElse<U>(_defaultFn: (error: never) => U, f: (value: T) => U): U {
		return f(this.value);
	}

	mapErr<F>(_f: (error: never) => F): Ok<T> {
		return this;
	}

	inspect(f: (value: T) => void): Ok<T> {
		f(this.value);
		return this;
	}

	inspectErr(_f: (error: never) => void): Ok<T> {
		return this;
	}

	and<U, E>(other: Result<U, E>): Result<U, E> {
		return other;
	}

	andThen<U, E>(f: (value: T) => Result<U, E>): Result<U, E> {
		return f(this.value);
	}

	or<E>(_other: Result<T, E>): Ok<T> {
		return this;
	}

	orElse<E>(_f: (error: never) => Result<T, E>): Ok<T> {
		return this;
	}

	flatten<U, E>(this: Ok<Result<U, E>>): Result<U, E> {
		return this.value;
	}

	transpose<U, E>(this: Ok<Option<U>>): Option<Result<U, E>> {
		if (this.value.isSome()) {
			return new Some(new Ok(this.value.value));
		}
		return new None();
	}
}

export class Err<E> {
	readonly error: E;

	constructor(error: E) {
		this.error = error;
	}

	isOk(): this is Ok<never> {
		return false;
	}

	isErr(): this is Err<E> {
		return true;
	}

	isOkAnd(_f: (value: never) => boolean): boolean {
		return false;
	}

	isErrAnd(f: (error: E) => boolean): boolean {
		return f(this.error);
	}

	ok(): Option<never> {
		return new None();
	}

	err(): Option<E> {
		return new Some(this.error);
	}

	expect(msg: string): never {
		throw new Error(`${msg}: ${this.error}`);
	}

	expectErr(_msg: string): E {
		return this.error;
	}

	unwrap(): never {
		throw new Error(
			`called \`Result::unwrap()\` on an \`Err\` value: ${this.error}`,
		);
	}

	unwrapErr(): E {
		return this.error;
	}

	unwrapOr<T>(defaultValue: T): T {
		return defaultValue;
	}

	unwrapOrElse<T>(f: (error: E) => T): T {
		return f(this.error);
	}

	unwrapOrDefault<T>(): T {
		return "" as unknown as T;
	}

	map<U>(_f: (value: never) => U): Err<E> {
		return this;
	}

	mapOr<U>(defaultValue: U, _f: (value: never) => U): U {
		return defaultValue;
	}

	mapOrElse<U>(defaultFn: (error: E) => U, _f: (value: never) => U): U {
		return defaultFn(this.error);
	}

	mapErr<F>(f: (error: E) => F): Err<F> {
		return new Err(f(this.error));
	}

	inspect(_f: (value: never) => void): Err<E> {
		return this;
	}

	inspectErr(f: (error: E) => void): Err<E> {
		f(this.error);
		return this;
	}

	and<U>(_other: Result<U, E>): Err<E> {
		return this;
	}

	andThen<U>(_f: (value: never) => Result<U, E>): Err<E> {
		return this;
	}

	or<T>(other: Result<T, E>): Result<T, E> {
		return other;
	}

	orElse<T, F>(f: (error: E) => Result<T, F>): Result<T, F> {
		return f(this.error);
	}

	flatten(): Err<E> {
		return this;
	}

	transpose<U>(): Option<Result<U, E>> {
		return new Some(new Err(this.error));
	}
}

export type Result<T, E> = Ok<T> | Err<E>;

export const Result = {
	ok<T, E>(value: T): Result<T, E> {
		return new Ok(value);
	},
	err<T, E>(error: E): Result<T, E> {
		return new Err(error);
	},
};

// ThisError

export interface ThisError<K extends string = string> {
	readonly kind: K;
	readonly message: string;
	readonly source?: Error;
}

export namespace ThisError {
	export function create<K extends string>(
		kind: K,
		message: string,
		source?: Error,
	): ThisError<K> {
		return { kind, message, source };
	}

	export function define<K extends string>(kind: K) {
		return (message: string, source?: Error): ThisError<K> => ({
			kind,
			message,
			source,
		});
	}

	export function toError(e: ThisError): Error {
		const err = new Error(e.message);
		err.name = e.kind;
		if (e.source) err.cause = e.source;
		return err;
	}
}
