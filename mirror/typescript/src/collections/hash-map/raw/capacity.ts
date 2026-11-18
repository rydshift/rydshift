// hashbrown's arithmetic of a table's room, over `usize` as Rust counts it: the buckets a table
// needs for a capacity, refused where the count or the table's bytes overflow, and how a
// reservation grows a table. A refusal panics as hashbrown's does where it is infallible, and is a
// `TryReserveError` where it is not.

import { LITERAL, panic } from "../../../lang/panic.ts";
import { stdAt } from "../../../lang/std-site.ts";
import { HASH_TABLE_CAPACITY_OVERFLOW } from "../../../lang/std-locations.ts";
import { type Count, exactCount } from "../../../vec/capacity.ts";
import type { Group } from "./group.ts";

const USIZE_MAX = (1n << 64n) - 1n;
const ISIZE_MAX = (1n << 63n) - 1n;

/** hashbrown's panic where the room asked for cannot be counted or laid out. */
export function hashCapacityOverflow(): never {
  return panic("Hash table capacity overflow", LITERAL, "report", stdAt(HASH_TABLE_CAPACITY_OVERFLOW));
}

/** `capacity_to_buckets` for a small table: rounded up so a table of small items fills a group. */
export function smallBuckets(capacity: number, group: Group, itemSize: number | undefined): number {
  const size = itemSize ?? 4;
  const minimum = group.width === 16 && size <= 1
    ? 14
    : (group.width === 16 && size <= 3) || (group.width === 8 && size <= 1)
    ? 7
    : 3;
  const wanted = Math.max(minimum, capacity);
  return wanted < 4 ? 4 : wanted < 8 ? 8 : 16;
}

/**
 * `capacity_to_buckets`, then `calculate_layout_for`: the buckets a table needs for `capacity`
 * items, or `undefined` where the count of them or the table's bytes overflow. A table whose
 * items' size was not handed is laid out unchecked, as a vector's room is.
 */
export function checkedBuckets(capacity: bigint, group: Group, itemSize: number | undefined): number | undefined {
  let buckets: bigint;
  if (capacity < 15n) {
    buckets = BigInt(smallBuckets(Number(capacity), group, itemSize));
  } else {
    const eightfold = capacity * 8n;
    if (eightfold > USIZE_MAX) return undefined;
    const adjusted = eightfold / 7n;
    buckets = 1n;
    while (buckets < adjusted) buckets *= 2n;
  }
  if (itemSize === undefined) return Number(buckets);
  // The control bytes are aligned to a group, past the items.
  const align = BigInt(group.width);
  const items = BigInt(itemSize) * buckets;
  if (items + align - 1n > USIZE_MAX) return undefined;
  const ctrlOffset = (items + align - 1n) & ~(align - 1n);
  const length = ctrlOffset + buckets + align;
  if (length > USIZE_MAX || length > ISIZE_MAX - (align - 1n)) return undefined;
  return Number(buckets);
}

/** The buckets of a table made for `capacity` items, refused as `with_capacity` refuses them. */
export function bucketsFor(capacity: Count, group: Group, itemSize: number | undefined): number {
  return checkedBuckets(exactCount(capacity), group, itemSize) ?? hashCapacityOverflow();
}

/** What a reservation does to a table: nothing, a rehash in place, a resize to a capacity, or a refusal. */
export type Reservation =
  | { readonly kind: "room" }
  | { readonly kind: "inPlace" }
  | { readonly kind: "resize"; readonly capacity: number }
  | { readonly kind: "overflow" };

/**
 * `reserve_rehash` of a table of `items` whose buckets hold `fullCapacity`, with `growthLeft` to
 * spare: a table at most half full of its capacity rehashes in place, and any other grows to the
 * next size up, where its buckets can be counted and laid out.
 */
export function reservation(
  items: number,
  growthLeft: number,
  fullCapacity: number,
  additional: Count,
  group: Group,
  itemSize: number | undefined,
): Reservation {
  const asked = exactCount(additional);
  if (asked <= BigInt(growthLeft)) return { kind: "room" };
  const newItems = BigInt(items) + asked;
  if (newItems > USIZE_MAX) return { kind: "overflow" };
  if (newItems <= BigInt(Math.floor(fullCapacity / 2))) return { kind: "inPlace" };
  const capacity = newItems > BigInt(fullCapacity + 1) ? newItems : BigInt(fullCapacity + 1);
  if (checkedBuckets(capacity, group, itemSize) === undefined) return { kind: "overflow" };
  return { kind: "resize", capacity: Number(capacity) };
}
