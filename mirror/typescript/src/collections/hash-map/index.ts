import type { Entry as EntryObject } from "./entry.ts";
import type { HashMap as HashMapObject } from "./hash-map.ts";

export * as HashMap from "./namespaces/hash-map.ts";
export type HashMapType<K, V, S> = HashMapObject<K, V, S>;
export * as Entry from "./namespaces/entry.ts";
export type EntryType<K, V> = EntryObject<K, V>;
export type { HashDrain } from "./drain.ts";
