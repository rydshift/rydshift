import type { Formatter } from "../../fmt/fmt.ts";
import { LITERAL, panic } from "../../lang/panic.ts";
import type { Location } from "../../lang/location.ts";
import type { Debug, Default } from "../../lang/traits.ts";
import { ref, type Ref } from "../../lang/ref.ts";
import { err, ok } from "../../result/result.ts";
import type { Result } from "../../result/result.ts";
import type { Integer } from "../../num/integer/spec.ts";
import type { IntegerNamespace } from "../../num/integer/types.ts";
import { stdAt } from "../../lang/std-site.ts";
import {
	ATOMIC_ACQUIRE_STORE,
	ATOMIC_ACQ_REL_FAILURE,
	ATOMIC_ACQ_REL_LOAD,
	ATOMIC_ACQ_REL_STORE,
	ATOMIC_ACQ_REL_WEAK_FAILURE,
	ATOMIC_FENCE_ORDERING,
	ATOMIC_RELEASE_FAILURE,
	ATOMIC_RELEASE_LOAD,
	ATOMIC_RELEASE_WEAK_FAILURE,
} from "../../lang/std-locations.ts";

export type AtomicOrdering = "Relaxed" | "Release" | "Acquire" | "AcqRel" | "SeqCst";

interface AtomicOperations<T> {
	wrappingAdd(left: T, right: T): T;
	wrappingSub(left: T, right: T): T;
	bitAnd(left: T, right: T): T;
	bitOr(left: T, right: T): T;
	bitXor(left: T, right: T): T;
	not(value: T): T;
	max(left: T, right: T): T;
	min(left: T, right: T): T;
}

/**
 * An atomic whose value is in an island, which another thread may change between a read and a
 * write: its value is replaced only where it is still the one read.
 */
export interface AtomicLink<T> {
	exchange(current: T, replacement: T): { readonly exchanged: boolean; readonly value: T };
}

export class AtomicCell<T> {
	declare link?: AtomicLink<T> | undefined;

	constructor(public value: T, public readonly operations: AtomicOperations<T>) {}
}

export function newAtomic<T extends Integer>(value: T, operations: IntegerNamespace<T>): AtomicCell<T> {
	return new AtomicCell(value, operations);
}

/**
 * What a value an atomic holds may be: an integer, a `bool`, or the raw pointer of an `AtomicPtr`,
 * the object it points at or null.
 */
export type AtomicValue = Integer | boolean | object | null;

/** What no `AtomicBool` has, which generated code never calls. */
function absent(operation: string, atomic: string): never {
	throw new Error(`rydshift: \`${operation}\` of an \`${atomic}\`, which Rust has none of`);
}

/** What an `AtomicPtr` does to the address it holds, which the compiler sets aside for an island. */
function setAside(operation: string): never {
	throw new Error(`rydshift: \`${operation}\` of an \`AtomicPtr\` was not set aside for an island; this is a bug in rydshift`);
}

const booleanOperations: AtomicOperations<boolean> = {
	wrappingAdd: () => absent("fetch_add", "AtomicBool"),
	wrappingSub: () => absent("fetch_sub", "AtomicBool"),
	bitAnd: (left, right) => left && right,
	bitOr: (left, right) => left || right,
	bitXor: (left, right) => left !== right,
	not: (value) => !value,
	max: () => absent("fetch_max", "AtomicBool"),
	min: () => absent("fetch_min", "AtomicBool"),
};

export function newAtomicBool(value: boolean): AtomicCell<boolean> { return new AtomicCell(value, booleanOperations); }

/**
 * An `AtomicPtr`'s operations: it swaps and compares its pointer. Its `fetch_*` change the address,
 * which reaches memory, so translated code never calls them; Rust has no `fetch_max` or `fetch_min`.
 */
function pointerOperations<T>(): AtomicOperations<T> {
	return {
		wrappingAdd: () => setAside("fetch_ptr_add"),
		wrappingSub: () => setAside("fetch_ptr_sub"),
		bitAnd: () => setAside("fetch_and"),
		bitOr: () => setAside("fetch_or"),
		bitXor: () => setAside("fetch_xor"),
		not: () => setAside("fetch_not"),
		max: () => absent("fetch_max", "AtomicPtr"),
		min: () => absent("fetch_min", "AtomicPtr"),
	};
}

/** An `AtomicPtr` of the pointer `value`, compared by the object it points at. */
export function newAtomicPtr<T extends object | null>(value: T): AtomicCell<T> {
	return new AtomicCell(value, pointerOperations<T>());
}

// Rust's atomics track no caller: an ordering an operation cannot have panics in the library,
// each at the arm of its own.
function checkLoad(ordering: AtomicOrdering): void {
	if (ordering === "Release") panic("there is no such thing as a release load", LITERAL, "report", stdAt(ATOMIC_RELEASE_LOAD));
	if (ordering === "AcqRel") panic("there is no such thing as an acquire-release load", LITERAL, "report", stdAt(ATOMIC_ACQ_REL_LOAD));
}

function checkStore(ordering: AtomicOrdering): void {
	if (ordering === "Acquire") panic("there is no such thing as an acquire store", LITERAL, "report", stdAt(ATOMIC_ACQUIRE_STORE));
	if (ordering === "AcqRel") panic("there is no such thing as an acquire-release store", LITERAL, "report", stdAt(ATOMIC_ACQ_REL_STORE));
}

function checkFailure(ordering: AtomicOrdering, acqRel: Location, release: Location): void {
	if (ordering === "AcqRel") panic("there is no such thing as an acquire-release failure ordering", LITERAL, "report", acqRel);
	if (ordering === "Release") panic("there is no such thing as a release failure ordering", LITERAL, "report", release);
}

export function load<T extends AtomicValue>(cell: AtomicCell<T>, ordering: AtomicOrdering): T {
	checkLoad(ordering);
	return cell.value;
}

export function store<T extends AtomicValue>(cell: AtomicCell<T>, value: T, ordering: AtomicOrdering): undefined {
	checkStore(ordering);
	cell.value = value;
}

export function swap<T extends AtomicValue>(cell: AtomicCell<T>, value: T, _ordering: AtomicOrdering): T {
	return modify(cell, () => value);
}

function exchanged<T extends AtomicValue>(cell: AtomicCell<T>, current: T, replacement: T): Result<T, T> {
	if (cell.link !== undefined) {
		const exchange = cell.link.exchange(current, replacement);
		return exchange.exchanged ? ok(exchange.value) : err(exchange.value);
	}
	if (cell.value !== current) return err(cell.value);
	const previous = cell.value;
	cell.value = replacement;
	return ok(previous);
}

export function compareExchange<T extends AtomicValue>(
	cell: AtomicCell<T>, current: T, replacement: T, _success: AtomicOrdering, failure: AtomicOrdering,
): Result<T, T> {
	checkFailure(failure, stdAt(ATOMIC_ACQ_REL_FAILURE), stdAt(ATOMIC_RELEASE_FAILURE));
	return exchanged(cell, current, replacement);
}

/** `compare_exchange_weak`, which never fails spuriously here: one thread holds the atomic. */
export function compareExchangeWeak<T extends AtomicValue>(
	cell: AtomicCell<T>, current: T, replacement: T, _success: AtomicOrdering, failure: AtomicOrdering,
): Result<T, T> {
	checkFailure(failure, stdAt(ATOMIC_ACQ_REL_WEAK_FAILURE), stdAt(ATOMIC_RELEASE_WEAK_FAILURE));
	return exchanged(cell, current, replacement);
}

function modify<T extends AtomicValue>(cell: AtomicCell<T>, change: (value: T) => T): T {
	const link = cell.link;
	if (link === undefined) {
		const previous = cell.value;
		cell.value = change(previous);
		return previous;
	}
	// One step of the island's: the change of the value read, made where it is still the one there.
	let previous = cell.value;
	for (;;) {
		const exchange = link.exchange(previous, change(previous));
		if (exchange.exchanged) return previous;
		previous = exchange.value;
	}
}

export function fetchAdd<T extends Integer>(cell: AtomicCell<T>, value: T, _ordering: AtomicOrdering): T {
	return modify(cell, (held) => cell.operations.wrappingAdd(held, value));
}

export function fetchSub<T extends Integer>(cell: AtomicCell<T>, value: T, _ordering: AtomicOrdering): T {
	return modify(cell, (held) => cell.operations.wrappingSub(held, value));
}

export function fetchAnd<T extends AtomicValue>(cell: AtomicCell<T>, value: T, _ordering: AtomicOrdering): T {
	return modify(cell, (held) => cell.operations.bitAnd(held, value));
}

export function fetchNand<T extends AtomicValue>(cell: AtomicCell<T>, value: T, _ordering: AtomicOrdering): T {
	return modify(cell, (held) => cell.operations.not(cell.operations.bitAnd(held, value)));
}

export function fetchOr<T extends AtomicValue>(cell: AtomicCell<T>, value: T, _ordering: AtomicOrdering): T {
	return modify(cell, (held) => cell.operations.bitOr(held, value));
}

export function fetchXor<T extends AtomicValue>(cell: AtomicCell<T>, value: T, _ordering: AtomicOrdering): T {
	return modify(cell, (held) => cell.operations.bitXor(held, value));
}

export function fetchMax<T extends Integer>(cell: AtomicCell<T>, value: T, _ordering: AtomicOrdering): T {
	return modify(cell, (held) => cell.operations.max(held, value));
}

export function fetchMin<T extends Integer>(cell: AtomicCell<T>, value: T, _ordering: AtomicOrdering): T {
	return modify(cell, (held) => cell.operations.min(held, value));
}

export function fetchNot(cell: AtomicCell<boolean>, _ordering: AtomicOrdering): boolean {
	return modify(cell, (held) => cell.operations.not(held));
}

export function tryUpdate<T extends AtomicValue>(
	cell: AtomicCell<T>, _setOrder: AtomicOrdering, fetchOrder: AtomicOrdering,
	change: (value: T) => T | null,
): Result<T, T> {
	// The load refuses every ordering the weak exchange after it would, first.
	checkLoad(fetchOrder);
	let previous = cell.value;
	for (;;) {
		const next = change(previous);
		if (next === null) return err(previous);
		if (cell.link === undefined) {
			cell.value = next;
			return ok(previous);
		}
		const exchange = cell.link.exchange(previous, next);
		if (exchange.exchanged) return ok(previous);
		previous = exchange.value;
	}
}

export const fetchUpdate = tryUpdate;

export function update<T extends AtomicValue>(
	cell: AtomicCell<T>, _setOrder: AtomicOrdering, fetchOrder: AtomicOrdering,
	change: (value: T) => T,
): T {
	checkLoad(fetchOrder);
	return modify(cell, change);
}

export function getMut<T extends AtomicValue>(cell: AtomicCell<T>): Ref<T> {
	return ref(() => cell.value, (value) => { cell.value = value; });
}

export function intoInner<T extends AtomicValue>(cell: AtomicCell<T>): T { return cell.value; }

export function DebugAtomic<T extends AtomicValue>(inner: Debug<T>): Debug<AtomicCell<T>> {
	return { fmt: (cell, formatter: Formatter) => inner.fmt(cell.value, formatter) };
}

/** An integer atomic's `Default`: the atomic of its integer's default, zero. */
export function DefaultAtomic<T extends Integer>(operations: IntegerNamespace<T>): Default<AtomicCell<T>> {
	return { default: () => newAtomic(operations.Default.default(), operations) };
}

export function DefaultAtomicBool(): Default<AtomicCell<boolean>> {
	return { default: () => newAtomicBool(false) };
}

/** An `AtomicPtr`'s `Default`: a null pointer. */
export function DefaultAtomicPtr<T extends object>(): Default<AtomicCell<T | null>> {
	return { default: () => newAtomicPtr<T | null>(null) };
}

export function fence(ordering: AtomicOrdering): undefined {
	if (ordering === "Relaxed") {
		panic("there is no such thing as a relaxed fence", undefined, "report", stdAt(ATOMIC_FENCE_ORDERING));
	}
}

export const compilerFence = fence;
