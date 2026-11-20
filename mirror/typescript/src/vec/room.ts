// What of `RawVec`'s room the runtime models: every request for room is granted, as an
// allocation that succeeds, and one Rust's layout refuses panics as Rust's does. A count is a
// `usize` as the runtime takes one, its maximum the power of two nearest it. Where nothing could
// hand on the elements' layout, as through a function pointer, room is granted unchecked, as the
// Swift runtime grants it.
import { LITERAL, panic } from "../lang/panic.ts";
import type { Location } from "../lang/location.ts";
import { stdAt } from "../lang/std-site.ts";
import { CAPACITY_OVERFLOW } from "../lang/std-locations.ts";
import type { SortLayout } from "../slice/sort/layout.ts";
import { exactSize, type LayoutSize } from "../slice/sort/rust-layout.ts";
import { type Count, exactCount, layoutOf, made, reserved, reservedExactly, shrunk, triedReserved } from "./capacity.ts";
import { reservation, type TryReserveError } from "../collections/try-reserve-error/try-reserve-error.ts";
import type { Result } from "../result/index.ts";

const ISIZE_MAX = (1n << 63n) - 1n;
const USIZE_MAX = (1n << 64n) - 1n;

/** Whether `count` elements of `size` bytes fit an `isize`, or, zero-sized, a `usize`. */
export function fits(count: bigint, size: LayoutSize): boolean {
  const exact = exactSize(size);
  return exact === 0n ? count <= USIZE_MAX : count * exact <= ISIZE_MAX;
}

/** Room for `count` elements of `size` bytes: a capacity overflow where they do not fit. */
export function room(count: bigint, size: LayoutSize): undefined {
  if (!fits(count, size)) panic("capacity overflow", LITERAL, "report", stdAt(CAPACITY_OVERFLOW));
  return undefined;
}

/** `with_capacity` of a vector whose elements are laid out as `layout` says. */
export function withCapacity<T>(capacity: Count, layout: SortLayout | undefined): T[] {
  if (layout !== undefined) room(exactCount(capacity), layout.size);
  return made([], layout, capacity);
}

/**
 * `reserve` of `values`, whose elements are laid out as `layout` says: grown as `RawVec` grows
 * where the vector keeps its cap, and otherwise checked as room that past an `isize` panics.
 */
export function reserve<T>(values: readonly T[], additional: Count, layout: SortLayout | undefined): undefined {
  if (layoutOf(values) !== undefined) return reserved(values, additional);
  if (layout === undefined) return undefined;
  return room(BigInt(values.length) + exactCount(additional), layout.size);
}

/** `reserve_exact`, which grows to exactly the room asked for. */
export function reserveExact<T>(values: readonly T[], additional: Count, layout: SortLayout | undefined): undefined {
  if (layoutOf(values) !== undefined) return reservedExactly(values, additional);
  if (layout === undefined) return undefined;
  return room(BigInt(values.length) + exactCount(additional), layout.size);
}

/**
 * `try_reserve` and `try_reserve_exact`: grown as `reserve` grows, or, where the room asked for
 * cannot be laid out, a `TryReserveError` and the vector as it was.
 */
export function tryReserve<T>(values: readonly T[], additional: Count, layout: SortLayout | undefined): Result<undefined, TryReserveError> {
  return reservation(triedRoom(values, additional, layout, false));
}

export function tryReserveExact<T>(values: readonly T[], additional: Count, layout: SortLayout | undefined): Result<undefined, TryReserveError> {
  return reservation(triedRoom(values, additional, layout, true));
}

function triedRoom<T>(values: readonly T[], additional: Count, layout: SortLayout | undefined, exactly: boolean): boolean {
  if (layoutOf(values) !== undefined) return triedReserved(values, additional, exactly);
  const wanted = BigInt(values.length) + exactCount(additional);
  return wanted <= USIZE_MAX && (layout === undefined || fits(wanted, layout.size));
}

/** `shrink_to_fit`. */
export function shrinkToFit<T>(values: readonly T[]): undefined {
  return shrunk(values, 0);
}

/** `shrink_to(minimum)`. */
export function shrinkTo<T>(values: readonly T[], minimum: number): undefined {
  return shrunk(values, minimum);
}

/**
 * `VecDeque::reserve` and `reserve_exact`: its length and `additional` must fit a `usize`, as
 * its `expect` at `site` says, then room as a vector's.
 */
export function reserveRing(length: number, additional: Count, layout: SortLayout | undefined, site: Location): undefined {
  const wanted = BigInt(length) + exactCount(additional);
  if (wanted > USIZE_MAX) panic("capacity overflow", LITERAL, "report", site);
  return layout === undefined ? undefined : room(wanted, layout.size);
}

/** `extend_reserve`: `reserve`, of a vector that keeps its elements' layout. */
export function extendReserve<T>(values: readonly T[], additional: number): undefined {
  return reserve(values, additional, undefined);
}
