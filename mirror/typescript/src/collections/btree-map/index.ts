import type { BTreeMap as BTreeMapObject } from "./btree-map.ts";
import type { BTreeEntry as BTreeEntryObject } from "./entry.ts";

export * as BTreeMap from "./namespaces/btree-map.ts";
export type BTreeMapType<K, V> = BTreeMapObject<K, V>;
export * as BTreeEntry from "./namespaces/btree-entry.ts";
export type BTreeEntryType<K, V> = BTreeEntryObject<K, V>;
