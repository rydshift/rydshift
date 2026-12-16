// The parts of the values that cross, which a mutable reference an island function gives back
// is found among: each codec says where the part at a position of its value is, in the order the
// parts cross, and where a range of its elements or bytes is.

import { ref, type Ref } from "../lang/ref.ts";
import { some, unwrapSome } from "../option/option.ts";
import { err, ok } from "../result/result.ts";
import { utf16IndexFromByte } from "../str/utf8.ts";
import { RustString } from "../string/rust-string.ts";
import { set, sliceMut, type Slice } from "../vec/indexing.ts";
import { SliceMut } from "../vec/slice-mut.ts";

/** A codec that finds the parts of the values it crosses, where a reference given back is. */
export interface Parted {
  /** The place of the part at `index` of the value at `place`, in the order the parts cross. */
  part?(place: Ref<unknown>, index: number): Lent;
  /** The `length` elements or bytes from `start` of the value at `place`. */
  range?(place: Ref<unknown>, start: number, length: number): unknown;
}

/** A place lent to change, and the codec of what is there. */
export interface Lent {
  readonly place: Ref<unknown>;
  readonly wire: Parted;
}

export function misplaced(what: string): never {
  throw new Error(`the island gave back a mutable reference into ${what}, which the place it names does not hold`);
}

function elementsAt(place: Ref<unknown>): Slice<unknown> {
  const elements = place.v;
  if (Array.isArray(elements) || elements instanceof SliceMut) return elements;
  return misplaced("elements");
}

/** The parts of a sequence: each element, and a range of them. */
export function elementParts(element: Parted): Parted {
  return {
    part(place, index) {
      const elements = elementsAt(place);
      if (index >= elements.length) misplaced(`element ${index} of ${elements.length}`);
      return {
        place: ref(
          () => elements instanceof SliceMut ? elements.array[elements.start + index] : elements[index],
          (value) => set(elements, index, value),
        ),
        wire: element,
      };
    },
    range(place, start, length) {
      return sliceMut(elementsAt(place), start, start + length);
    },
  };
}

/** The value an option holds, at the option's own place. */
export function optionParts(payload: Parted): Parted {
  return {
    part(place) {
      if (place.v === null) misplaced("an option that holds nothing");
      return {
        place: ref(() => unwrapSome<unknown>(place.v), (value) => { place.v = some(value); }),
        wire: payload,
      };
    },
  };
}

/** The value of either side of a result. */
export function resultParts(value: Parted, error: Parted): Parted {
  return {
    part(place) {
      const outcome = place.v;
      if (!(outcome instanceof Object)) return misplaced("a result");
      return Reflect.get(outcome, "ok") === true
        ? { place: ref(() => Reflect.get(outcome, "value"), (left) => { place.v = ok(left); }), wire: value }
        : { place: ref(() => Reflect.get(outcome, "error"), (left) => { place.v = err(left); }), wire: error };
    },
  };
}

/** The field at `index` of a struct or a tuple, each by its key and codec in the order they cross. */
export function fieldPart(place: Ref<unknown>, index: number, fields: readonly (readonly [string, () => Parted])[]): Lent {
  const record = place.v;
  const field = fields[index];
  if (!(record instanceof Object) || field === undefined) return misplaced(`field ${index}`);
  const [key, codec] = field;
  return {
    place: ref(() => Reflect.get(record, key), (value) => { Reflect.set(record, key, value); }),
    wire: codec(),
  };
}

/** The field at `index` of the variant an enum's value is, as `variants` lists them by name. */
export function variantPart(
  place: Ref<unknown>,
  index: number,
  variants: Readonly<Record<string, readonly (readonly [string, () => Parted])[]>>,
): Lent {
  const record = place.v;
  const tag = record instanceof Object ? Reflect.get(record, "tag") : undefined;
  const fields = typeof tag === "string" ? variants[tag] : undefined;
  if (fields === undefined) return misplaced("an enum's value");
  return fieldPart(place, index, fields);
}

/** The bytes from `start` of the text at `place`, which a change writes back into it. */
export function textRange(place: Ref<unknown>, start: number, length: number): Ref<string> {
  const textOf = (): string => {
    const held = place.v;
    if (typeof held === "string") return held;
    if (held instanceof RustString) return held.text;
    return misplaced("text");
  };
  const bounds = (): [number, number] => {
    const text = textOf();
    const first = utf16IndexFromByte(text, start);
    const last = utf16IndexFromByte(text, start + length);
    if (first === null || last === null) return misplaced("text, between its characters");
    return [first, last];
  };
  return ref(
    () => {
      const [first, last] = bounds();
      return textOf().slice(first, last);
    },
    (value) => {
      const [first, last] = bounds();
      const text = textOf();
      const changed = text.slice(0, first) + value + text.slice(last);
      const held = place.v;
      if (held instanceof RustString) held.text = changed;
      else place.v = changed;
    },
  );
}

/** The parts of text: a range of its bytes. */
export const textParts: Parted = { range: textRange };

function lazily([key, wire]: readonly [string, Parted]): readonly [string, () => Parted] {
  return [key, () => wire];
}

/** The parts of a value whose fields are `fields`, each by its key and codec in the order they cross. */
export function keyedParts(fields: readonly (readonly [string, Parted])[]): Parted {
  const listed = fields.map(lazily);
  return { part: (place, index) => fieldPart(place, index, listed) };
}

/** The parts of a value of an enum's variants, each listed by its name as `keyedParts` lists them. */
export function variantParts(variants: Readonly<Record<string, readonly (readonly [string, Parted])[]>>): Parted {
  const listed = Object.fromEntries(
    Object.entries(variants).map(([name, fields]) => [name, fields.map(lazily)]),
  );
  return { part: (place, index) => variantPart(place, index, listed) };
}

/** The parts of a collection, each the place the `index`th of `places` is. */
export function placedParts<Collection>(
  held: (value: unknown) => value is Collection,
  places: (collection: Collection, index: number) => { readonly place: Ref<unknown>; readonly wire: Parted } | undefined,
): Parted {
  return {
    part(place, index) {
      const collection = place.v;
      if (!held(collection)) return misplaced("a collection");
      return places(collection, index) ?? misplaced(`part ${index} of a collection`);
    },
  };
}

