import type { Entry as EntryObject } from "./entry.ts";
import type { HashMap as HashMapObject } from "./hash-map.ts";

export * as HashMap from "./namespaces/hash-map.ts";
export type HashMap<K, V> = HashMapObject<K, V>;
export * as Entry from "./namespaces/entry.ts";
export type Entry<K, V> = EntryObject<K, V>;
