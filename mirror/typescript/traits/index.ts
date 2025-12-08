import { Option } from "../data-structures/index.js";

export enum Ordering {
	Less = -1,
	Equal = 0,
	Greater = 1,
}

export interface Add<T> {
	add(self: T, other: T): T;
}

export interface Sub<T> {
	sub(self: T, other: T): T;
}

export interface Mul<T> {
	mul(self: T, other: T): T;
}

export interface Div<T> {
	div(self: T, other: T): T;
}

export interface Rem<T> {
	rem(self: T, other: T): T;
}

export interface Neg<T> {
	neg(self: T): T;
}

export interface Not<T> {
	not(self: T): T;
}

export interface BitAnd<T> {
	bitAnd(self: T, other: T): T;
}

export interface BitOr<T> {
	bitOr(self: T, other: T): T;
}

export interface BitXor<T> {
	bitXor(self: T, other: T): T;
}

export interface Shl<T> {
	shl(self: T, other: T): T;
}

export interface Shr<T> {
	shr(self: T, other: T): T;
}

export interface Clone<T> {
	clone(self: T): T;
}

export interface Debug<T> {
	debug(self: T): string;
}

export interface Display<T> {
	display(self: T): string;
}

export interface PartialEq<T> {
	eq(self: T, other: T): boolean;
	ne(self: T, other: T): boolean;
}

export interface Eq<T> extends PartialEq<T> {}

export interface PartialOrd<T> extends PartialEq<T> {
	partialCmp(self: T, other: T): Option<Ordering>;
	lt(self: T, other: T): boolean;
	le(self: T, other: T): boolean;
	gt(self: T, other: T): boolean;
	ge(self: T, other: T): boolean;
}

export interface Ord<T> extends Eq<T>, PartialOrd<T> {
	cmp(self: T, other: T): Ordering;
	max(self: T, other: T): T;
	min(self: T, other: T): T;
	clamp(self: T, min: T, max: T): T;
}

export interface Hasher {
	finish(): bigint;
	write(bytes: Uint8Array): void;
}

export interface Hash<T> {
	hash(self: T, state: Hasher): void;
}
