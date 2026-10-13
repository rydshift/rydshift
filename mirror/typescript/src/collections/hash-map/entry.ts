import type { Default } from "../../lang/traits.ts";
import { unwrapSome } from "../../option/option.ts";
import type { Ref } from "../../lang/ref.ts";
import type { HashMap } from "./hash-map.ts";
import { get as getHashMap, getMut as getMutHashMap, insertPlace as insertPlaceHashMap, insertUndropped as insertUndroppedHashMap, storedKeyHashMap } from "./hash-map.ts";

export class Entry<K, V> {
  constructor(
    public readonly map: HashMap<K, V>,
    public readonly entryKey: K,
  ) {}
}

export function keyEntry<K, V>(self: Entry<K, V>): K {
  const stored = storedKeyHashMap(self.map, self.entryKey);
  return stored === null ? self.entryKey : unwrapSome<K>(stored);
}

export function andModify<K, V>(self: Entry<K, V>, modifier: (value: Ref<V>) => void): Entry<K, V> {
  const place = getMutHashMap(self.map, self.entryKey);
  if (place !== null) modifier(unwrapSome<Ref<V>>(place));
  return self;
}

export function andModifyValue<K, V>(self: Entry<K, V>, modifier: (value: V) => void): Entry<K, V> {
  const value = getHashMap(self.map, self.entryKey);
  if (value !== null) modifier(unwrapSome<V>(value));
  return self;
}

export function orInsert<K, V>(self: Entry<K, V>, value: V): Ref<V> {
  const place = getMutHashMap(self.map, self.entryKey);
  return place === null
    ? insertPlaceHashMap(self.map, self.entryKey, value)
    : unwrapSome(place);
}

export function orInsertWith<K, V>(self: Entry<K, V>, producer: () => V): Ref<V> {
  const place = getMutHashMap(self.map, self.entryKey);
  return place === null
    ? insertPlaceHashMap(self.map, self.entryKey, producer())
    : unwrapSome(place);
}

export function orInsertWithKey<K, V>(self: Entry<K, V>, producer: (key: K) => V): Ref<V> {
  const place = getMutHashMap(self.map, self.entryKey);
  return place === null
    ? insertPlaceHashMap(self.map, self.entryKey, producer(self.entryKey))
    : unwrapSome(place);
}

export function orDefault<K, V>(self: Entry<K, V>, defaultRecord: Default<V>): Ref<V> {
  return orInsertWith(self, defaultRecord.default);
}

export function orInsertValue<K, V>(self: Entry<K, V>, value: V): V {
  return orInsert(self, value).v;
}

export function orInsertWithValue<K, V>(self: Entry<K, V>, producer: () => V): V {
  return orInsertWith(self, producer).v;
}

export function orInsertWithKeyValue<K, V>(self: Entry<K, V>, producer: (key: K) => V): V {
  return orInsertWithKey(self, producer).v;
}

export function orDefaultValue<K, V>(self: Entry<K, V>, defaultRecord: Default<V>): V {
  return orDefault(self, defaultRecord).v;
}

export function insertEntry<K, V>(self: Entry<K, V>, value: V): Entry<K, V> {
  insertUndroppedHashMap(self.map, self.entryKey, value);
  return self;
}

