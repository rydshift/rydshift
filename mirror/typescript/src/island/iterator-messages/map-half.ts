// The codecs of a map's `IntoKeys` and `IntoValues` in a worker's message: the entries it has
// left, each giving up one half as the other is dropped.
import { type MapHalf, keysByValue, valuesByValue } from "../../collections/map-half.ts";
import type { ArrayIter } from "../../iter/iter.ts";
import { of, type Wire } from "../wire.ts";

/** `IntoKeys`: the entries it has left, made again dropping each value as its key is taken. */
export function mapKeys<K, V>(
	entries: Wire<ArrayIter<[K, V]>>,
	dropKey: ((key: K) => void) | undefined,
	dropValue: ((value: V) => void) | undefined,
): Wire<MapHalf<K, V, K>> {
	return of<MapHalf<K, V, K>>({
		encode: (writer, value) => entries.encode(writer, value.entries),
		decode: (reader) => keysByValue(entries.decode(reader), { key: dropKey, value: dropValue }),
	});
}

/** `IntoValues`: the entries it has left, made again dropping each key as its value is taken. */
export function mapValues<K, V>(
	entries: Wire<ArrayIter<[K, V]>>,
	dropKey: ((key: K) => void) | undefined,
	dropValue: ((value: V) => void) | undefined,
): Wire<MapHalf<K, V, V>> {
	return of<MapHalf<K, V, V>>({
		encode: (writer, value) => entries.encode(writer, value.entries),
		decode: (reader) => valuesByValue(entries.decode(reader), { key: dropKey, value: dropValue }),
	});
}
