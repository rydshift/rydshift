import type { Count } from "../vec/capacity.ts";
import { amortizedByteCapacity, checkedByteCapacity, exactByteCapacity, triedBuffer } from "../vec/capacity.ts";
import type { Ref } from "../lang/ref.ts";
import { reservation, type TryReserveError } from "../collections/try-reserve-error/try-reserve-error.ts";
import type { Result } from "../result/result.ts";
import { RustString } from "./rust-string.ts";

export function withCapacityValue(capacityValue: Count): number {
	return checkedByteCapacity(capacityValue);
}

/** Whether `length` bytes and `additional` more fit in `capacityValue`, exactly. */
function fits(length: number, capacityValue: number, additional: Count): boolean {
	if (typeof additional === "number") {
		const required = length + additional;
		if (Number.isSafeInteger(required)) return required <= capacityValue;
	}
	return BigInt(length) + (typeof additional === "bigint" ? additional : BigInt(additional)) <= BigInt(capacityValue);
}

/** The capacity `reserve(additional)` leaves a string of `length` bytes in `capacityValue`. */
export function grownCapacity(length: number, capacityValue: number, additional: Count): number {
	return fits(length, capacityValue, additional) ? capacityValue : amortizedByteCapacity(capacityValue, length, additional);
}

export function reservedCapacity(value: RustString, additional: Count): number {
	return grownCapacity(value.len, value.cap, additional);
}

export function exactReservedCapacity(value: RustString, additional: Count): number {
	return fits(value.len, value.cap, additional) ? value.cap : exactByteCapacity(value.len, additional);
}

/**
 * `try_reserve` and `try_reserve_exact` of the string `place` holds: its bytes' room grown as
 * `reserve` grows it, or a `TryReserveError` and the string as it was.
 */
export function tryReserve(place: Ref<RustString>, additional: Count): Result<undefined, TryReserveError> {
	return triedString(place, additional, false);
}

export function tryReserveExact(place: Ref<RustString>, additional: Count): Result<undefined, TryReserveError> {
	return triedString(place, additional, true);
}

function triedString(place: Ref<RustString>, additional: Count, exactly: boolean): Result<undefined, TryReserveError> {
	const value = place.v;
	const buffer = { layout: { size: 1, align: 1 }, cap: value.cap };
	const fits = triedBuffer(buffer, value.len, additional, exactly);
	if (fits) place.v = new RustString(value.text, value.len, buffer.cap, value.buffer);
	return reservation(fits);
}
