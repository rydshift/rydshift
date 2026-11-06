// What of `RawVec`'s room the runtime models: every request for room is granted, as an
// allocation that succeeds, and one Rust's layout refuses panics as Rust's does. A count is a
// `usize` as the runtime takes one, its maximum the power of two nearest it. Where nothing could
// hand on the elements' layout, as through a function pointer, room is granted unchecked, as the
// Swift runtime grants it.
import { LITERAL, panic } from "../lang/panic.ts";
import type { Location } from "../lang/location.ts";
import { stdLocations } from "../lang/std-locations.ts";
import { wide } from "../num/integer/crossing.ts";
import type { SortLayout } from "../slice/sort/layout.ts";

const ISIZE_MAX = (1n << 63n) - 1n;
const USIZE_MAX = (1n << 64n) - 1n;

/**
 * Room for `count` elements of `size` bytes: a capacity overflow where they do not fit an
 * `isize`, or, zero-sized, where they do not fit a `usize`.
 */
export function room(count: bigint, size: number): undefined {
  if (size === 0 ? count > USIZE_MAX : count * BigInt(size) > ISIZE_MAX) panic("capacity overflow", LITERAL, "report", stdLocations().collections.capacityOverflow);
  return undefined;
}

/** `with_capacity` of a vector whose elements are laid out as `layout` says. */
export function withCapacity<T>(capacity: number, layout: SortLayout | undefined): T[] {
  if (layout !== undefined) room(wide(capacity), layout.size);
  return [];
}

/**
 * `reserve` and `reserve_exact` of `values`, whose elements are laid out as `layout` says: room
 * that does not grow fits by its capacity, which fits an `isize`, so only room past one panics.
 */
export function reserve<T>(values: readonly T[], additional: number, layout: SortLayout | undefined): undefined {
  if (layout === undefined) return undefined;
  return room(BigInt(values.length) + wide(additional), layout.size);
}

/**
 * `VecDeque::reserve` and `reserve_exact`: its length and `additional` must fit a `usize`, as
 * its `expect` at `site` says, then room as a vector's.
 */
export function reserveRing(length: number, additional: number, layout: SortLayout | undefined, site: Location): undefined {
  const wanted = BigInt(length) + wide(additional);
  if (wanted > USIZE_MAX) panic("capacity overflow", LITERAL, "report", site);
  return layout === undefined ? undefined : room(wanted, layout.size);
}
