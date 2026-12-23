// What an option, a result and a cell's guard lend where the program reads the addresses of
// references to it: each part at the place it lies at in what holds it.
import { BorrowRef, guardedObject, type Lender, lendsAt, map as mapBorrowRef, transferBorrowRef } from "../cell/borrow-guards.ts";
import { type PlaceAddress, rowPlace } from "../lang/address.ts";
import { isRef, placeOfRef, type Ref, UnplacedRef } from "../lang/ref.ts";
import { type Option, some, unwrapSome } from "../option/option.ts";
import type { Result } from "../result/result.ts";
import { SliceMut } from "../vec/slice-mut.ts";
import { fixed, laidOut, placed } from "./ptr.ts";

/** A part as what refers to it at the place it lies at: a `Ref`, or the object it is. */
type Placing<T, P> = (part: T, place: PlaceAddress) => P;

/** The reference to `value`, held by value, that lies at `place`, which no write reaches. */
export function placedValue<T>(value: T, place: PlaceAddress): Ref<T> {
	return placed(fixed(value), place);
}

/** A part the program reads no address of, as it is. */
export function unplacedPart<T>(part: T): T {
	return part;
}

/** `held`, an option's `as_ref` or `as_mut`, its payload lent by `placing` at `place`. */
export function optionPlaced<T, P>(held: Option<T>, place: PlaceAddress, placing: Placing<T, P>): Option<P> {
	return held === null ? null : some(placing(unwrapSome<T>(held), place));
}

/**
 * `held`, a result's `as_mut`, what it holds lent where the result at `place` holds it: `Ok`'s by
 * `ok` at `okOffset` and `Err`'s by `err` at `errOffset`.
 */
export function resultPlaced<T, E, P, F>(
	held: Result<T, E>, place: PlaceAddress, okOffset: bigint, ok: Placing<T, P>, errOffset: bigint, err: Placing<E, F>,
): Result<P, F> {
	return held.ok
		? { ok: true, value: ok(held.value, place.at(okOffset)) }
		: { ok: false, error: err(held.error, place.at(errOffset)) };
}

/** Where what `guard` lends lies. The back end refuses a crate that reads that of one no borrow placed. */
export function guardPlace<T>(guard: Lender<T>): PlaceAddress {
	const lying = lendsAt(guard);
	if (lying !== undefined) return lying;
	throw new Error("rydshift: the address of what a guard lends, which no borrow placed");
}

/** What `guard` lends, held by value, as the reference to where it lies. */
export function guarded<T>(guard: Lender<T>): Ref<T> {
	return placed(isRef(guard) ? guard : fixed(guard.v), guardPlace(guard));
}

/**
 * What `guard` lends generic code through a bound, which may change it and read where it lies or
 * not: the reference to where it lies, and one whose address throws where no borrow placed it.
 */
export function guardLent<T>(guard: Lender<T>): Ref<T> {
	const lent = isRef(guard) ? guard : fixed(guard.v);
	const lying = lendsAt(guard);
	return lying === undefined ? new UnplacedRef(lent) : placed(lent, lying);
}

/**
 * `Ref::map` of what is held by value to a part held so whose address the program reads:
 * `operation` takes the reference to where the one lies and gives that to where the other does.
 */
export function mapGuardToRef<T, U>(source: BorrowRef<T>, operation: (lent: Ref<T>) => Ref<U>): BorrowRef<U> {
	return guardOfPart(source, operation(guarded(source)));
}

/** The same of an object, which `operation` takes. */
export function mapGuardObjectToRef<T, U>(source: BorrowRef<T>, operation: (lent: T) => Ref<U>): BorrowRef<U> {
	return guardOfPart(source, operation(guardedObject(source)));
}

/** The guard of `part`, a part of what `source` lends, which it takes the borrow of. */
function guardOfPart<T, U>(source: BorrowRef<T>, part: Ref<U>): BorrowRef<U> {
	const held = { part };
	transferBorrowRef(source);
	return new BorrowRef({
		owner: source.borrow.owner,
		read: () => held.part.v,
		turn: (mapping) => Reflect.set(held, "part", fixed(mapping(held.part.v))),
		lying: () => placeOfRef(held.part),
	});
}

/** `Ref::map` of what is held by value, whose reference `operation` takes, to any other part. */
export function mapGuardFromRef<T, U>(source: BorrowRef<T>, operation: (lent: Ref<T>) => U): BorrowRef<U> {
	return mapBorrowRef(source, () => operation(guarded(source)));
}

/**
 * Where the element of `row` at `index`, or `index` past the last back from the end where
 * `fromEnd`, lies, its elements `size` bytes at `align`. A pattern that binds the element reads
 * it only where there is one.
 */
export function elementAddress(
	row: readonly unknown[] | SliceMut<unknown>, index: number, fromEnd: boolean, size: bigint, align: bigint, lying?: PlaceAddress,
): PlaceAddress {
	const [array, start] = row instanceof SliceMut ? [row.array, row.start] : [row, 0];
	laidOut(row, size, align, lying);
	return rowPlace(array, size, align, BigInt(start + (fromEnd ? row.length - 1 - index : index)) * size);
}
