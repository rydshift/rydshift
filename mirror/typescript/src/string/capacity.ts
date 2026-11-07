import type { Count } from "../vec/capacity.ts";
import { amortizedByteCapacity, checkedByteCapacity, exactByteCapacity } from "../vec/capacity.ts";
import type { RustString } from "./rust-string.ts";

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
