import type { Formatter } from "../fmt/fmt.ts";
import type { Dyn } from "./index.ts";

interface FormatRecord { fmt(value: unknown, formatter: Formatter): unknown }

type FormatTrait = "Debug" | "Display" | "LowerHex" | "UpperHex" | "Octal" | "Binary" | "LowerExp" | "UpperExp";

/** A vtable that carries the formatting record `Trait`. */
export type DynVtable<Trait extends FormatTrait> = { readonly [Key in Trait]: FormatRecord };

function through<Trait extends FormatTrait>(trait: Trait): { fmt(value: Dyn<DynVtable<Trait>>, formatter: Formatter): unknown } {
	return { fmt: (value, formatter) => value.vtable[trait].fmt(value.data, formatter) };
}

/**
 * The formatting record of a trait object behind runtime wrappers (`Ref<dyn Trait>`,
 * `Rc<RefCell<dyn Trait>>`). `build` makes the wrappers' record from the record of what they
 * hold, which here dispatches through the vtable of the value being formatted.
 */
export function wrapped<Trait extends FormatTrait, Data>(
	trait: Trait,
	build: (inner: FormatRecord) => { fmt(value: Data, formatter: Formatter): unknown },
): { fmt(value: Dyn<DynVtable<Trait>, Data>, formatter: Formatter): unknown } {
	return {
		fmt: (value, formatter) =>
			build({ fmt: (concrete, inner) => value.vtable[trait].fmt(concrete, inner) }).fmt(value.data, formatter),
	};
}

interface Owning { readonly data: unknown; readonly vtable: { readonly drop_glue: (data: unknown) => unknown } }

/** Whether `value` is a trait object whose vtable carries drop glue for the value it owns. */
function owns(value: unknown): value is Owning {
	if (typeof value !== "object" || value === null || !("data" in value) || !("vtable" in value)) return false;
	const vtable = value.vtable;
	return typeof vtable === "object" && vtable !== null && "drop_glue" in vtable && typeof vtable.drop_glue === "function";
}

/**
 * Drops the value a trait object owns. Its vtable holds that value's drop glue under `drop_glue`
 * when the concrete type has any; a trait object made from a reference never does.
 */
export function drop(object: unknown): undefined {
	if (owns(object)) object.vtable.drop_glue(object.data);
}

export const Debug = through("Debug");

export const Display = through("Display");

export const LowerHex = through("LowerHex");

export const UpperHex = through("UpperHex");

export const Octal = through("Octal");

export const Binary = through("Binary");

export const LowerExp = through("LowerExp");

export const UpperExp = through("UpperExp");
