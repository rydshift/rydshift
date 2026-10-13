import type { BTreeEntry as BTreeEntryObject, BTreeMap as BTreeMapObject } from "./btree-map.ts";

export * as BTreeMap from "./namespaces/btree-map.ts";
export type BTreeMap<K, V> = BTreeMapObject<K, V>;
export * as BTreeEntry from "./namespaces/btree-entry.ts";
export type BTreeEntry<K, V> = BTreeEntryObject<K, V>;
