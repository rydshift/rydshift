// The layout of a type built of type parameters and projections, which generic code composes of
// the layouts of those parts it is handed, as rustc lays out the same parts. A layout one of its
// parts may be missing from, which only a collection's growth reads, is missing where one is.
import { panic } from "../../lang/panic.ts";
import { enumeration as enumerationLayout } from "./enumeration.ts";
import type { SortLayout } from "./layout.ts";
import { arrayLayout, type LayoutRepr, REPR_RUST, type RustLayout, withoutNiche } from "./rust-layout.ts";
import { univariant } from "./univariant.ts";

/** A part's layout, which may be missing where only a collection's growth reads it. */
type Part = SortLayout | undefined;

/** Whether a composed type is `Copy`, or `Freeze`: always, never, or where each part named is. */
export type LayoutFlag<P extends Part> = boolean | readonly P[];

/** A piece of a composed type's name as rustc writes it: text, or a part's name. */
export type NamePiece<P extends Part> = string | P;

function present(parts: readonly Part[]): parts is readonly SortLayout[] {
	return parts.every((part) => part !== undefined);
}

/** What `flag` says of a type whose parts are all there. */
function flagValue(flag: LayoutFlag<Part>, read: (part: SortLayout) => boolean): boolean {
	return typeof flag === "boolean" ? flag : flag.every((part) => part !== undefined && read(part));
}

function flagParts(flag: LayoutFlag<Part>): readonly Part[] {
	return typeof flag === "boolean" ? [] : flag;
}

function nameParts(name: readonly NamePiece<Part>[]): readonly Part[] {
	return name.filter((piece) => typeof piece !== "string");
}

function joined(name: readonly NamePiece<SortLayout>[]): string {
	return name.map((piece) => (typeof piece === "string" ? piece : piece.name)).join("");
}

/** A composed layout: generic code that names a type whose identity it reads is handed it whole. */
function composed(memory: RustLayout, copy: boolean, freeze: boolean, name: string): SortLayout {
	return {
		...memory,
		copy,
		freeze,
		name,
		get identity(): string {
			return panic("rydshift: the identity of a composed type, which generic code is handed whole");
		},
	};
}

/** A tuple of `parts`, whose last may be unsized, named as rustc names a tuple. */
export function tuple(parts: readonly SortLayout[]): SortLayout;
export function tuple(parts: readonly Part[]): Part;
export function tuple(parts: readonly Part[]): Part {
	if (!present(parts)) return undefined;
	const name = parts.length === 1 ? `(${parts.map((part) => part.name).join(", ")},)` : `(${parts.map((part) => part.name).join(", ")})`;
	return composed(
		univariant(parts, REPR_RUST, parts.length > 0),
		parts.every((part) => part.copy),
		parts.every((part) => part.freeze),
		name,
	);
}

/** `[element; count]`, `Copy` and `Freeze` where its element is, whatever `count`. */
export function array(element: SortLayout, count: number): SortLayout;
export function array(element: Part, count: number): Part;
export function array(element: Part, count: number): Part {
	if (element === undefined) return undefined;
	return composed(arrayLayout(element, count), element.copy, element.freeze, `[${element.name}; ${count}]`);
}

/**
 * A type rustc lays out whatever its parameters, as `Vec<T>`, whose `Copy`, `Freeze` and name
 * are still theirs.
 */
export function laid(
	memory: RustLayout,
	copy: LayoutFlag<SortLayout>,
	freeze: LayoutFlag<SortLayout>,
	name: readonly NamePiece<SortLayout>[],
): SortLayout;
export function laid(memory: RustLayout, copy: LayoutFlag<Part>, freeze: LayoutFlag<Part>, name: readonly NamePiece<Part>[]): Part;
export function laid(memory: RustLayout, copy: LayoutFlag<Part>, freeze: LayoutFlag<Part>, name: readonly NamePiece<Part>[]): Part {
	const parts = [...flagParts(copy), ...flagParts(freeze), ...nameParts(name)];
	if (!present(parts)) return undefined;
	return composed(
		memory,
		flagValue(copy, (part) => part.copy),
		flagValue(freeze, (part) => part.freeze),
		joined(name.filter(isPresentPiece)),
	);
}

/** What a struct, an enum or a closure is besides its fields' layouts. */
export interface AggregateTraits<P extends Part> {
	readonly repr: LayoutRepr;
	/** Whether it is `UnsafeCell`, which may change behind a shared reference: it hides its field's niche. */
	readonly hidesNiche: boolean;
	readonly copy: LayoutFlag<P>;
	readonly freeze: LayoutFlag<P>;
	readonly name: readonly NamePiece<P>[];
}

function aggregateParts(traits: AggregateTraits<Part>): readonly Part[] {
	return [...flagParts(traits.copy), ...flagParts(traits.freeze), ...nameParts(traits.name)];
}

function isPresentPiece(piece: NamePiece<Part>): piece is NamePiece<SortLayout> {
	return piece !== undefined;
}

function finished(memory: RustLayout, traits: AggregateTraits<Part>): SortLayout {
	return composed(
		traits.hidesNiche ? withoutNiche(memory) : memory,
		flagValue(traits.copy, (part) => part.copy),
		flagValue(traits.freeze, (part) => part.freeze),
		joined(traits.name.filter(isPresentPiece)),
	);
}

/** A struct or a closure of `fields`, whose last may be unsized where `maybeUnsized`. */
export function structure(fields: readonly SortLayout[], maybeUnsized: boolean, traits: AggregateTraits<SortLayout>): SortLayout;
export function structure(fields: readonly Part[], maybeUnsized: boolean, traits: AggregateTraits<Part>): Part;
export function structure(fields: readonly Part[], maybeUnsized: boolean, traits: AggregateTraits<Part>): Part {
	if (!present(fields) || !present(aggregateParts(traits))) return undefined;
	return finished(univariant(fields, traits.repr, maybeUnsized), traits);
}

/** An enum of `variants`, each its fields, whose discriminants are `discriminants` as its integer holds each. */
export function enumeration(
	variants: readonly (readonly SortLayout[])[],
	discriminants: readonly bigint[],
	traits: AggregateTraits<SortLayout>,
): SortLayout;
export function enumeration(variants: readonly (readonly Part[])[], discriminants: readonly bigint[], traits: AggregateTraits<Part>): Part;
export function enumeration(variants: readonly (readonly Part[])[], discriminants: readonly bigint[], traits: AggregateTraits<Part>): Part {
	const laidVariants: (readonly SortLayout[])[] = [];
	for (const fields of variants) {
		if (!present(fields)) return undefined;
		laidVariants.push(fields);
	}
	if (!present(aggregateParts(traits))) return undefined;
	return finished(enumerationLayout(laidVariants, discriminants, traits.repr), traits);
}
