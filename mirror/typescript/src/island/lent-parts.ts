// The part of what a call lent an island that a shared reference it gives back is to: the value the
// path of parts leads to, found by the codecs it was written with, and where it lies, by the
// program's own layout of each type on the way (`rydshift_ir::island::lent_layouts`).

import { PlaceAddress, rowPlace } from "../lang/address.ts";
import { isRef, placeOfRef, type Ref } from "../lang/ref.ts";
import { SliceMut } from "../vec/slice-mut.ts";
import type { LentValue } from "./given-references.ts";
import { type CollectionMeasures, collectionPart } from "./lent-collections.ts";
import type { Lent } from "./parts.ts";

/** A part: how many bytes into what holds it, and its type's position among the layouts. */
export type LentPart = readonly [offset: bigint, layout: number];

/** Where the parts of a type lie, or nothing of one with no part a reference is to. */
export type LentLayout =
  | { readonly fields: readonly LentPart[] }
  | { readonly variants: Readonly<Record<string, readonly LentPart[]>> }
  | { readonly element: number; readonly size: bigint; readonly align: bigint; readonly apart: boolean }
  | { readonly boxed: number }
  | { readonly held: readonly number[]; readonly measures: CollectionMeasures }
  | undefined;

/** The layouts of the types a call lends, each named by its type at the same position. */
export interface LentLayouts {
  readonly kinds: readonly string[];
  readonly layouts: readonly LentLayout[];
}

/** What a reference may be to: its type, its place in the program's value, and where that lies where it is known. */
export interface FoundPart {
  readonly kind: string | undefined;
  readonly place: Ref<unknown>;
  readonly lying: PlaceAddress | undefined;
}

/**
 * What `path` leads to in the value `lent` refers to, then what that holds where it is a box, which
 * the island's path to what it holds is the same as: none where the codecs do not find it.
 */
export function lentParts(lent: LentValue, path: readonly number[], layouts: LentLayouts): FoundPart[] {
  let found: Lent = { place: lent.reference, wire: lent.wire };
  let lying = lent.lying();
  let kind = layouts.kinds.indexOf(lent.kind);
  for (const step of path) {
    const held = unboxed({ place: found.place, lying, kind }, layouts).at(-1);
    const layout = held === undefined ? undefined : layouts.layouts[held.kind];
    const next = held === undefined || layout === undefined || "boxed" in layout
      ? undefined
      : partOf(layout, held.place.v, held.lying, step);
    const part = found.wire.part?.(found.place, step);
    if (part === undefined) return [];
    // A collection's part is where the collection lends it, which the codec has the parts of.
    found = next?.place === undefined ? part : { place: next.place, wire: part.wire };
    lying = next?.lying;
    kind = next?.kind ?? -1;
  }
  return unboxed({ place: found.place, lying, kind }, layouts)
    .map((part) => ({ ...part, kind: layouts.kinds[part.kind] }));
}

interface Laid {
  readonly place: Ref<unknown>;
  readonly lying: PlaceAddress | undefined;
  readonly kind: number;
}

/** `outer`, then what it holds where it is a box, and what that holds in turn. */
function unboxed(outer: Laid, layouts: LentLayouts): Laid[] {
  const held = [outer];
  let current = outer;
  for (let layout = layouts.layouts[current.kind]; layout !== undefined && "boxed" in layout; layout = layouts.layouts[current.kind]) {
    const box = current.place.v;
    current = { place: isRef<unknown>(box) ? box : current.place, lying: boxLying(box), kind: layout.boxed };
    held.push(current);
  }
  return held;
}

/** Where what a box holds lies: in the cell the box is, or in itself, an object. */
function boxLying(held: unknown): PlaceAddress | undefined {
  return typeof held === "object" && held !== null ? new PlaceAddress(held, 0n) : undefined;
}

function partOf(
  layout: Exclude<LentLayout, undefined | { readonly boxed: number }>,
  holder: unknown,
  lying: PlaceAddress | undefined,
  step: number,
): { readonly lying: PlaceAddress | undefined; readonly kind: number; readonly place?: Ref<unknown> } | undefined {
  if ("held" in layout) {
    const part = collectionPart(holder, layout.measures, step);
    const kind = part === undefined ? undefined : layout.held[part.held];
    if (part === undefined || kind === undefined) return undefined;
    return { lying: placeOfRef(part.place), kind, place: part.place };
  }
  if ("element" in layout) {
    const { element, size, align, apart } = layout;
    const offset = BigInt(step) * size;
    if (!apart) return { lying: lying?.at(offset), kind: element };
    if (holder instanceof SliceMut) {
      return { lying: rowPlace(holder.array, size, align, BigInt(holder.start) * size + offset), kind: element };
    }
    return Array.isArray(holder) ? { lying: rowPlace(holder, size, align, offset), kind: element } : undefined;
  }
  const fields = "fields" in layout ? layout.fields : layout.variants[variantOf(holder, layout.variants)];
  const part = fields?.[step];
  return part === undefined ? undefined : { lying: lying?.at(part[0]), kind: part[1] };
}

/** The name of the variant `value` is of those `variants` names: of the runtime's enums, and the program's. */
function variantOf(value: unknown, variants: Readonly<Record<string, unknown>>): string {
  if ("Some" in variants && "None" in variants) return value === null ? "None" : "Some";
  if (typeof value !== "object" || value === null) return String(value);
  if ("Ok" in variants && "Err" in variants) return Reflect.get(value, "ok") === true ? "Ok" : "Err";
  return String(Reflect.get(value, "tag"));
}
