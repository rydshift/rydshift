/** The drop glue of a map's keys and values, for the entries the map drops itself. */
export type EntryDrops<K, V> = {
  readonly key?: ((key: K) => void) | undefined;
  readonly value?: ((value: V) => void) | undefined;
};
