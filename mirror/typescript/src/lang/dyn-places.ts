import type { Dyn } from "./dyn.ts";
import { fieldRef, isRef, PlacedRef, type Ref } from "./ref.ts";
import type { SortLayout } from "../slice/sort/layout.ts";

/**
 * The key a vtable is marked by where the value of its object is one a `&mut` reaches through a
 * `Ref`: a method that takes the value by `&mut` is handed a place of it, not the value.
 */
export const PLACED: unique symbol = Symbol("rydshift.placed");

/** A trait object whose data is written where it is read. */
interface Placed<Data> {
  data: Data;
  readonly layout?: SortLayout | undefined;
  readonly place?: import("./address.ts").PlaceAddress | undefined;
  readonly vtable: unknown;
}

function marked(vtable: unknown): boolean {
  return typeof vtable === "object" && vtable !== null && PLACED in vtable;
}

/**
 * What a method that takes the value of `object` by `&mut` is handed: a place of its data where
 * its vtable is marked, the data itself otherwise.
 */
export function place<Data>(object: Placed<Data>): Data | Ref<Data> {
  return marked(object.vtable) ? fieldRef(object, "data") : object.data;
}

/**
 * What a method that keeps the place of its receiver `&self` is handed of `object`: its data where
 * that is an object, which lies in itself, and otherwise a `Ref` of it where the object was made of
 * a place, which has that place's address, or of no place.
 */
export function kept<Data>(object: Placed<Data>): Data | Ref<Data> {
  const data = object.data;
  if ((typeof data === "object" && data !== null) || typeof data === "function") return data;
  const read: Ref<Data> = fieldRef(object, "data");
  return object.place === undefined ? read : new PlacedRef(read, object.place);
}

/**
 * An object made of `place`, a `&mut` of its value: where that is a `Ref`, the object's data is
 * the value behind it, read and written through it.
 */
export function lent<Vtable, Data>(
  place: Data | Ref<Data>,
  layout: SortLayout | undefined,
  vtable: Vtable,
): Dyn<Vtable, Data> {
  if (!isRef(place)) return { data: place, layout, vtable };
  return {
    get data(): Data {
      return place.v;
    },
    set data(value: Data) {
      place.v = value;
    },
    layout,
    vtable,
  };
}

/**
 * The object of the value at `key` of `holder`, with the layout and vtable of `pair`: its data is
 * read and written in `holder`.
 */
export function field<Vtable, Holder, Key extends keyof Holder>(
  holder: Holder,
  key: Key,
  pair: { readonly layout?: SortLayout | undefined; readonly vtable: Vtable },
): Dyn<Vtable, Holder[Key]> {
  return {
    get data(): Holder[Key] {
      return holder[key];
    },
    set data(value: Holder[Key]) {
      holder[key] = value;
    },
    layout: pair.layout,
    vtable: pair.vtable,
  };
}

/** `source` with the vtable `vtable`, as an upcast views it: its data is `source`'s, read and written there. */
export function viewed<Vtable, Data>(source: Placed<Data>, vtable: Vtable): Dyn<Vtable, Data> {
  return {
    get data(): Data {
      return source.data;
    },
    set data(value: Data) {
      source.data = value;
    },
    layout: source.layout,
    place: source.place,
    vtable,
  };
}
