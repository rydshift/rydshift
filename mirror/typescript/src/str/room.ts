// A string's room, which is its vector of bytes': granted, but refused where Rust's is.
import { fits, room } from "../vec/room.ts";
import { type Count, exactCount } from "../vec/capacity.ts";
import { reservation, type TryReserveError } from "../collections/try-reserve-error/try-reserve-error.ts";
import type { Result } from "../result/result.ts";
import { textLength } from "./utf8.ts";

/** `String::with_capacity`: an empty string, whose room in bytes must fit an `isize`. */
export function withCapacity(capacity: Count): string {
  room(exactCount(capacity), 1);
  return "";
}

/** `reserve` and `reserve_exact`: room for `additional` bytes past the string's. */
export function reserve(value: string, additional: Count): undefined {
  return room(BigInt(textLength(value)) + exactCount(additional), 1);
}

/** `try_reserve` and `try_reserve_exact`: whether room for `additional` bytes past the string's fits. */
export function tryReserve(value: string, additional: Count): Result<undefined, TryReserveError> {
  return reservation(fits(BigInt(textLength(value)) + exactCount(additional), 1));
}
