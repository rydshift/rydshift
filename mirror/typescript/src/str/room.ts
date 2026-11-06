// A string's room, which is its vector of bytes': granted, but refused where Rust's is.
import { wide } from "../num/integer/crossing.ts";
import { room } from "../vec/room.ts";
import { textLength } from "./utf8.ts";

/** `String::with_capacity`: an empty string, whose room in bytes must fit an `isize`. */
export function withCapacity(capacity: number): string {
  room(wide(capacity), 1);
  return "";
}

/** `reserve` and `reserve_exact`: room for `additional` bytes past the string's. */
export function reserve(value: string, additional: number): undefined {
  return room(BigInt(textLength(value)) + wide(additional), 1);
}
