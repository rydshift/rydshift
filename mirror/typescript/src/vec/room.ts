// What of `RawVec`'s room the runtime models: every request for room is granted, as an
// allocation that succeeds, and one Rust's layout refuses panics as Rust's does. A count is a
// `usize` as the runtime takes one, its maximum the power of two nearest it. Where nothing could
// hand on the elements' layout, as through a function pointer, room is granted unchecked, as the
// Swift runtime grants it.
import { LITERAL, panic } from "../lang/panic.ts";
import type { Location } from "../lang/location.ts";
import { stdLocations } from "../lang/std-locations.ts";
import type { SortLayout } from "../slice/sort/layout.ts";
import { exactSize, type LayoutSize } from "../slice/sort/rust-layout.ts";
import { type Count, exactCount, layoutOf, made, reserved, reservedExactly, shrunk } from "./capacity.ts";

const ISIZE_MAX = (1n << 63n) - 1n;
const USIZE_MAX = (1n << 64n) - 1n;

/**
 * Room for `count` elements of `size` bytes: a capacity overflow where they do not fit an
 * `isize`, or, zero-sized, where they do not fit a `usize`.
 */
export function room(count: bigint, size: LayoutSize): undefined {
  const exact = exactSize(size);
  if (exact === 0n ? count > USIZE_MAX : count * exact > ISIZE_MAX) panic("capacity overflow", LITERAL, "report", stdLocations().collections.capacityOverflow);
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
