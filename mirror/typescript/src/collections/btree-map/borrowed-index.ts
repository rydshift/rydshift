// A generic `Index<&Q>` keeps the records Rust selected for its borrowed key.

import type { Location } from "../../lang/location.ts";
import { LITERAL, panic } from "../../lang/panic.ts";
import type { Ord } from "../../lang/traits.ts";
import type { BTreeMap } from "./btree-map.ts";
import { valueAt } from "./tree/node.ts";
import { searchBorrowedTree } from "./tree/search.ts";

/** Indexes with `Q`, borrowing each stored `K` as Rust's `BTreeMap::get` does. */
export function indexBorrowed<K, V, Q>(
  self: BTreeMap<K, V>,
  key: Q,
  borrowing: { borrow(value: K): Q },
  ordering: Ord<Q>,
  at?: Location,
): V {
  if (self.root === null) panic("no entry found for key", LITERAL, "report", at);
  const result = searchBorrowedTree(
    self.root,
    key,
    (sought, stored) => ordering.cmp(sought, borrowing.borrow(stored)),
  );
  if (!result.found) panic("no entry found for key", LITERAL, "report", at);
  return valueAt(result.kv);
}
