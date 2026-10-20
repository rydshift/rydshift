// The shape of the table of Rust's `HashMap` (hashbrown's `RawTable`): how many buckets it has,
// how many entries it holds and how many more it takes before it grows. It grows when Rust's
// does, and growing hashes every key again, as Rust's does, so a key type whose `Hash` can be
// seen is hashed as often.

/** The width of a group of control bytes on the target the map stands in for: x86-64's SSE2. */
const GROUP_WIDTH = 16;

export class Table {
  constructor(
    /** One less than the number of buckets; 0 for the table of no buckets. */
    public bucketMask = 0,
    public items = 0,
    public growthLeft = 0,
    /** The size of an entry, which sets how many buckets a small table starts with. */
    public readonly entrySize = GROUP_WIDTH,
  ) {}
}

/** The entries a table of `bucketMask` holds before it grows: all but one bucket in eight. */
function bucketMaskToCapacity(bucketMask: number): number {
  return bucketMask < 8 ? bucketMask : ((bucketMask + 1) / 8) * 7;
}

/** The buckets a table needs for `capacity` entries (`capacity_to_buckets`). */
function capacityToBuckets(capacity: number, entrySize: number): number {
  if (capacity < 15) {
    // A small table of small entries rounds up so its buckets are at least a group's width.
    const minimum = entrySize <= 1 ? 14 : entrySize <= 3 ? 7 : 3;
    const wanted = Math.max(minimum, capacity);
    return wanted < 4 ? 4 : wanted < 8 ? 8 : 16;
  }
  const adjusted = Math.floor((capacity * 8) / 7);
  let buckets = 1;
  while (buckets < adjusted) buckets *= 2;
  return buckets;
}

/** A table for `capacity` entries (`with_capacity`). */
export function withCapacity(capacity: number, entrySize?: number): Table {
  if (capacity === 0) return new Table(0, 0, 0, entrySize);
  const buckets = capacityToBuckets(capacity, entrySize ?? GROUP_WIDTH);
  return new Table(buckets - 1, 0, bucketMaskToCapacity(buckets - 1), entrySize);
}

export function copyTable(table: Table): Table {
  return new Table(table.bucketMask, table.items, table.growthLeft, table.entrySize);
}

/**
 * Makes room for `additional` more entries. When there is none, the table is resized as
 * `reserve_rehash` resizes it, and `rehash` is called to hash every key again, before the new
 * shape is taken: a hash that panics leaves the table as it was.
 */
export function reserve(table: Table, additional: number, rehash: () => void): undefined {
  if (additional <= table.growthLeft) return;
  const newItems = table.items + additional;
  const fullCapacity = bucketMaskToCapacity(table.bucketMask);
  const buckets = capacityToBuckets(Math.max(newItems, fullCapacity + 1), table.entrySize);
  if (table.items > 0) rehash();
  table.bucketMask = buckets - 1;
  table.growthLeft = bucketMaskToCapacity(buckets - 1) - table.items;
}

/** Records an entry inserted into an empty bucket. */
export function inserted(table: Table): undefined {
  table.items += 1;
  table.growthLeft -= 1;
}

/** Records an entry erased; its bucket is left empty, as it is unless its group is full. */
export function erased(table: Table): undefined {
  table.items -= 1;
  table.growthLeft += 1;
}

/** Empties the table, which keeps its buckets. */
export function cleared(table: Table): undefined {
  if (table.items === 0) return;
  table.items = 0;
  table.growthLeft = bucketMaskToCapacity(table.bucketMask);
}

/** What `extend` reserves before it inserts: all of the hint into an empty map, half otherwise. */
export function extendReserve(table: Table, hint: number): number {
  return table.items === 0 ? hint : Math.ceil(hint / 2);
}
