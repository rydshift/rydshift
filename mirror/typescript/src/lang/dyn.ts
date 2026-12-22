import type { Formatter } from "../fmt/fmt.ts";
import type { Option } from "../option/option.ts";
import { some } from "../option/option.ts";
import { type Ref, ref } from "./ref.ts";
import type { SortLayout } from "../slice/sort/layout.ts";
import type { PLACED } from "./dyn-places.ts";

/**
 * A pointer to a trait object: the value and its vtable, whatever pointer it is behind. An `Rc`, a
 * cell, a lock or a struct that holds one holds this as its value (`unsized.ts`). The vtable holds
 * the principal trait's methods directly and every trait's record (principal and supertraits)
 * under the trait's name, so `Debug::fmt` and `Display::fmt` of one object stay distinct.
 */
export interface Dyn<Vtable, Data = unknown> {
	readonly data: Data;
	/** Where the value lies, where the object was made of a place the program holds by value. */
	place?: import("./address.ts").PlaceAddress | undefined;
	readonly layout?: import("../slice/sort/layout.ts").SortLayout | undefined;
	readonly vtable: Vtable;
}

/** Whether `value`, a trait object of a type TypeScript writes as `unknown`, is a `Dyn`. */
export function isDyn(value: unknown): value is Dyn<unknown> {
  return typeof value === "object" && value !== null && "data" in value && "vtable" in value;
}

interface FormatRecord {
  fmt(value: unknown, formatter: Formatter): unknown;
}

/** The concrete layout of a sized trait object, which an object whose vtable's type is erased is too. */
export function layout(value: unknown): SortLayout {
  if (typeof value !== "object" || value === null || !("layout" in value) || !isLayout(value.layout)) {
    throw new Error("rydshift: a sized trait object has no layout");
  }
  return value.layout;
}

/**
 * The layout of `value`, of a type generic code is handed `layout` of: the value's own where the
 * type is a trait object's, which is unsized and so has no size of its own, and the value is the
 * object, which carries the layout of what it was made of.
 */
export function layoutOfValue(layout: SortLayout, value: unknown): SortLayout {
  if (layout.measure !== undefined) return { ...layout, ...layout.measure(value) };
  const unsized = layout.size === 0 || layout.size === 0n;
  if (!unsized || typeof value !== "object" || value === null) return layout;
  if (!("vtable" in value) || !("data" in value) || !("layout" in value)) return layout;
  return isLayout(value.layout) ? value.layout : layout;
}

function isLayout(value: unknown): value is SortLayout {
  return typeof value === "object" && value !== null && "size" in value && "align" in value &&
    (typeof value.size === "number" || typeof value.size === "bigint") &&
    typeof value.align === "number";
}

type FormatTrait =
  | "Debug"
  | "Display"
  | "LowerHex"
  | "UpperHex"
  | "Octal"
  | "Binary"
  | "LowerExp"
  | "UpperExp"
  | "Pointer";

/** A vtable that carries the formatting record `Trait`. */
export type DynVtable<Trait extends FormatTrait> = {
  readonly [Key in Trait]: FormatRecord;
};

/** The formatting record of a trait object, through its vtable. */
export interface ThroughVtable<Trait extends FormatTrait> {
  fmt(value: Dyn<DynVtable<Trait>>, formatter: Formatter): unknown;
}

function through<Trait extends FormatTrait>(trait: Trait): ThroughVtable<Trait> {
  return {
    fmt: (value, formatter) => value.vtable[trait].fmt(value.data, formatter),
  };
}

/** The key a vtable holds its value's drop glue under: a symbol, which no member named by a trait can be. */
export const DROP_GLUE: unique symbol = Symbol("rydshift.dropGlue");

/**
 * The key a vtable holds, under a symbol of its own, where its object may cross a worker's
 * message: the key the program registered the value's codec and the vtable under.
 */
export const COPY_KEY: unique symbol = Symbol("rydshift.copyKey");

/**
 * The record of `Error`: the error that caused a value's, where there is one, and the deprecated
 * `description` and `cause`.
 */
export interface ErrorRecord {
  source(value: unknown): Option<Dyn<ErrorVtable>>;
  description(value: unknown): string;
  cause(value: unknown): Option<Dyn<ErrorVtable>>;
}

/** What `Error::description` gives where an impl does not write its own, as no error of the standard library's does. */
export const DEPRECATED_DESCRIPTION = "description() is deprecated; use Display";

/**
 * The record of `Error` of a type whose `source` is `source`: its `description` the trait's
 * default, and its `cause` its source where `cause` does not say otherwise, as the trait's is.
 */
export function errorRecord<T>(
  source: (value: T) => Option<Dyn<ErrorVtable>>,
  cause: (value: T) => Option<Dyn<ErrorVtable>> = source,
): { source(value: T): Option<Dyn<ErrorVtable>>; description(value: T): string; cause(value: T): Option<Dyn<ErrorVtable>> } {
  return { source, description: (_value: T): string => DEPRECATED_DESCRIPTION, cause };
}

/**
 * The vtable of `dyn Error`: the record of `Error` of the value, spread and under the trait's
 * name, beside its `Debug` and `Display` records and the glue that drops a value it owns.
 */
export interface ErrorVtable
  extends ErrorRecord, DynVtable<"Debug" | "Display"> {
  readonly Error: ErrorRecord;
  readonly [DROP_GLUE]?: ((data: never) => unknown) | undefined;
  readonly [COPY_KEY]?: string;
  readonly [PLACED]?: boolean;
}

interface Owning {
  readonly data: unknown;
  readonly vtable: { readonly [DROP_GLUE]: (data: unknown) => unknown };
}

/** Whether `value` is a trait object whose vtable carries drop glue for the value it owns. */
function owns(value: unknown): value is Owning {
  if (
    typeof value !== "object" || value === null || !("data" in value) ||
    !("vtable" in value)
  ) return false;
  const vtable = value.vtable;
  return typeof vtable === "object" && vtable !== null && DROP_GLUE in vtable &&
    typeof vtable[DROP_GLUE] === "function";
}

/**
 * Drops the value a trait object owns. Its vtable holds that value's drop glue under
 * `DROP_GLUE` when the concrete type has any; a trait object made from a reference never does.
 */
export function drop(object: unknown): undefined {
  if (owns(object)) object.vtable[DROP_GLUE](object.data);
}

/** The vtable of `dyn Any`: the identity of the type of the value beside it. */
export interface AnyVtable {
  readonly typeId: string;
}

/**
 * Whether the value of a `dyn Any`, beside `vtable`, is of the type `identity` names: then it is a
 * value of that type.
 */
export function holds<T>(
  data: unknown,
  vtable: AnyVtable,
  identity: string,
): data is T {
  return vtable.typeId === identity;
}

/**
 * Whether the value of a `dyn Error`, laid out as `layout`, is of the type `identity` names: the
 * object keeps the identity of its value with its layout, as the error's vtable keeps its hidden
 * `type_id`. The identity of an error an island keeps is the island's alone.
 */
export function holdsError<T>(
  data: unknown,
  layout: SortLayout | undefined,
  identity: string,
): data is T {
  if (layout === undefined) throw new Error("rydshift: a `dyn Error` made without the layout of its value");
  if (layout.identity === null) {
    throw new Error("rydshift: a downcast of an error an island keeps, whose type only the island knows");
  }
  return layout.identity === identity;
}

/**
 * `downcast_mut` of a `dyn Any` whose value is of a value-like type, which `identity` names: a
 * reference object onto that value, which writes into the trait object.
 */
export function downcastMut<T>(
  object: { data: unknown; readonly vtable: AnyVtable },
  identity: string,
): Option<Ref<T>> {
  return lentWhere(object, (data): data is T => holds<T>(data, object.vtable, identity));
}

/** `downcast_mut` of a `dyn Error` whose value is of a value-like type, as of a `dyn Any`. */
export function downcastErrorMut<T>(
  object: { data: unknown; readonly layout?: SortLayout | undefined },
  identity: string,
): Option<Ref<T>> {
  return lentWhere(object, (data): data is T => holdsError<T>(data, object.layout, identity));
}

/** A reference object onto the value of `object`, where `held` says it is a `T`. */
function lentWhere<T>(object: { data: unknown }, held: (data: unknown) => data is T): Option<Ref<T>> {
  const data = object.data;
  if (!held(data)) return null;
  let current: T = data;
  return some(ref(() => current, (value: T) => {
    current = value;
    object.data = value;
  }));
}

export const Debug: ThroughVtable<"Debug"> = through("Debug");

export const Display: ThroughVtable<"Display"> = through("Display");

export const LowerHex: ThroughVtable<"LowerHex"> = through("LowerHex");

export const UpperHex: ThroughVtable<"UpperHex"> = through("UpperHex");

export const Octal: ThroughVtable<"Octal"> = through("Octal");

export const Binary: ThroughVtable<"Binary"> = through("Binary");

export const LowerExp: ThroughVtable<"LowerExp"> = through("LowerExp");

export const UpperExp: ThroughVtable<"UpperExp"> = through("UpperExp");

export const Pointer: ThroughVtable<"Pointer"> = through("Pointer");
