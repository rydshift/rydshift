import type { Count } from "../vec/capacity.ts";
import { amortizedByteCapacity, checkedByteCapacity, exactByteCapacity, triedBuffer } from "../vec/capacity.ts";
import type { Ref } from "../lang/ref.ts";
import { reservation, type TryReserveError } from "../collections/try-reserve-error/try-reserve-error.ts";
import type { Result } from "../result/index.ts";
import { RustString } from "./rust-string.ts";

export function withCapacityValue(capacityValue: Count): number {
	return checkedByteCapacity(capacityValue);
}

export function reservedCapacity(value: RustString, additional: Count): number {
	const required = BigInt(value.len) + (typeof additional === "bigint" ? additional : BigInt(additional));
	return required <= BigInt(value.cap) ? value.cap : amortizedByteCapacity(value.cap, value.len, additional);
}

export function exactReservedCapacity(value: RustString, additional: Count): number {
	const required = BigInt(value.len) + (typeof additional === "bigint" ? additional : BigInt(additional));
	return required <= BigInt(value.cap) ? value.cap : exactByteCapacity(value.len, additional);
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
	if (fits) place.v = new RustString(value.text, value.len, buffer.cap);
	return reservation(fits);
}
