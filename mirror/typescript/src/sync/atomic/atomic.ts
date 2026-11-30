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

export class AtomicCell<T> {
	constructor(public value: T, public readonly operations: AtomicOperations<T>) {}
}

export function newAtomic<T extends Integer>(value: T, operations: IntegerNamespace<T>): AtomicCell<T> {
	return new AtomicCell(value, operations);
}

/** What no `AtomicBool` has, which generated code never calls. */
function absent(operation: string): never {
	throw new Error(`rydshift: \`${operation}\` of an \`AtomicBool\`, which Rust has none of`);
}

const booleanOperations: AtomicOperations<boolean> = {
	wrappingAdd: () => absent("fetch_add"),
	wrappingSub: () => absent("fetch_sub"),
	bitAnd: (left, right) => left && right,
	bitOr: (left, right) => left || right,
	bitXor: (left, right) => left !== right,
	not: (value) => !value,
	max: () => absent("fetch_max"),
	min: () => absent("fetch_min"),
};

export function newAtomicBool(value: boolean): AtomicCell<boolean> { return new AtomicCell(value, booleanOperations); }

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

export function load<T extends Integer | boolean>(cell: AtomicCell<T>, ordering: AtomicOrdering): T {
	checkLoad(ordering);
	return cell.value;
}

export function store<T extends Integer | boolean>(cell: AtomicCell<T>, value: T, ordering: AtomicOrdering): undefined {
	checkStore(ordering);
	cell.value = value;
}

export function swap<T extends Integer | boolean>(cell: AtomicCell<T>, value: T, _ordering: AtomicOrdering): T {
	const previous = cell.value;
	cell.value = value;
	return previous;
}

function exchanged<T extends Integer | boolean>(cell: AtomicCell<T>, current: T, replacement: T): Result<T, T> {
	if (cell.value !== current) return err(cell.value);
	const previous = cell.value;
	cell.value = replacement;
	return ok(previous);
}

export function compareExchange<T extends Integer | boolean>(
	cell: AtomicCell<T>, current: T, replacement: T, _success: AtomicOrdering, failure: AtomicOrdering,
): Result<T, T> {
	checkFailure(failure, stdAt(ATOMIC_ACQ_REL_FAILURE), stdAt(ATOMIC_RELEASE_FAILURE));
	return exchanged(cell, current, replacement);
}

/** `compare_exchange_weak`, which never fails spuriously here: one thread holds the atomic. */
export function compareExchangeWeak<T extends Integer | boolean>(
	cell: AtomicCell<T>, current: T, replacement: T, _success: AtomicOrdering, failure: AtomicOrdering,
): Result<T, T> {
	checkFailure(failure, stdAt(ATOMIC_ACQ_REL_WEAK_FAILURE), stdAt(ATOMIC_RELEASE_WEAK_FAILURE));
	return exchanged(cell, current, replacement);
}

function modify<T extends Integer | boolean>(cell: AtomicCell<T>, change: (value: T) => T): T {
	const previous = cell.value;
	cell.value = change(previous);
	return previous;
}

export function fetchAdd<T extends Integer>(cell: AtomicCell<T>, value: T, _ordering: AtomicOrdering): T {
	return modify(cell, (held) => cell.operations.wrappingAdd(held, value));
}

export function fetchSub<T extends Integer>(cell: AtomicCell<T>, value: T, _ordering: AtomicOrdering): T {
	return modify(cell, (held) => cell.operations.wrappingSub(held, value));
}

export function fetchAnd<T extends Integer | boolean>(cell: AtomicCell<T>, value: T, _ordering: AtomicOrdering): T {
	return modify(cell, (held) => cell.operations.bitAnd(held, value));
}

export function fetchNand<T extends Integer | boolean>(cell: AtomicCell<T>, value: T, _ordering: AtomicOrdering): T {
	return modify(cell, (held) => cell.operations.not(cell.operations.bitAnd(held, value)));
}

export function fetchOr<T extends Integer | boolean>(cell: AtomicCell<T>, value: T, _ordering: AtomicOrdering): T {
	return modify(cell, (held) => cell.operations.bitOr(held, value));
}

export function fetchXor<T extends Integer | boolean>(cell: AtomicCell<T>, value: T, _ordering: AtomicOrdering): T {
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

export function tryUpdate<T extends Integer | boolean>(
	cell: AtomicCell<T>, _setOrder: AtomicOrdering, fetchOrder: AtomicOrdering,
	change: (value: T) => T | null,
): Result<T, T> {
	// The load refuses every ordering the weak exchange after it would, first.
	checkLoad(fetchOrder);
	const previous = cell.value;
	const next = change(previous);
	if (next === null) return err(previous);
	cell.value = next;
	return ok(previous);
}

export const fetchUpdate = tryUpdate;

export function update<T extends Integer | boolean>(
	cell: AtomicCell<T>, _setOrder: AtomicOrdering, fetchOrder: AtomicOrdering,
	change: (value: T) => T,
): T {
	checkLoad(fetchOrder);
	return modify(cell, change);
}

export function getMut<T extends Integer | boolean>(cell: AtomicCell<T>): Ref<T> {
	return ref(() => cell.value, (value) => { cell.value = value; });
}

export function intoInner<T extends Integer | boolean>(cell: AtomicCell<T>): T { return cell.value; }

export function DebugAtomic<T extends Integer | boolean>(inner: Debug<T>): Debug<AtomicCell<T>> {
	return { fmt: (cell, formatter: Formatter) => inner.fmt(cell.value, formatter) };
}

/** An integer atomic's `Default`: the atomic of its integer's default, zero. */
export function DefaultAtomic<T extends Integer>(operations: IntegerNamespace<T>): Default<AtomicCell<T>> {
	return { default: () => newAtomic(operations.Default.default(), operations) };
}

export function DefaultAtomicBool(): Default<AtomicCell<boolean>> {
	return { default: () => newAtomicBool(false) };
}

export function fence(ordering: AtomicOrdering): undefined {
	if (ordering === "Relaxed") {
		panic("there is no such thing as a relaxed fence", undefined, "report", stdAt(ATOMIC_FENCE_ORDERING));
	}
}

export const compilerFence = fence;
