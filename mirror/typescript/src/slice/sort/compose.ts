// The layout of a type built of type parameters and projections, which generic code composes of
// the layouts of those parts it is handed, as rustc lays out the same parts. A layout one of its
// parts may be missing from, which only a collection's growth reads, is missing where one is.
import { enumeration as enumerationLayout } from "./enumeration.ts";
import type { SortLayout } from "./layout.ts";
import { arrayLayout, type LayoutRepr, REPR_RUST, type RustLayout, withoutNiche } from "./rust-layout.ts";
import { univariant } from "./univariant.ts";
import { tabulatedIdentity, UNTABULATED_IDENTITY } from "../../lang/type-id.ts";

/** A part's layout, which may be missing where only a collection's growth reads it. */
type Part = SortLayout | undefined;

/** Whether a composed type is `Copy`, `Freeze`, or free of drop glue: always, never, or where each part named is. */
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

/** A composed layout, whose identity is there only where `identified` looks it up. */
function composed(memory: RustLayout, copy: boolean, freeze: boolean, dropFree: boolean, name: string): SortLayout {
	return {
		...memory,
		copy,
		freeze,
		dropFree,
		name,
		identity: null,
	};
}

/** The identity of `layout`, which generic code reads only of a layout whose identity is there. */
export function identityOf(layout: SortLayout): string {
	if (layout.identity === null) throw new Error("rydshift: the identity of a composed type no generic code reads");
	return layout.identity;
}

/**
 * `layout`, of a composed type whose identity generic code reads: the program's table's, of rustc's hash of the type as its
 * item writes it, `template`, and of its atoms' identities.
 */
export function identified(layout: SortLayout, template: string, atoms: readonly SortLayout[]): SortLayout {
	const identity = tabulatedIdentity(template, atoms.map(identityOf));
	if (identity !== undefined) return { ...layout, identity };
	// A call hands the layouts of every impl's requirements, read only by the impl it selects,
	// and the build tabulates each instance that exists: where none does, a read fails.
	return {
		...layout,
		get identity(): string {
			return fail(UNTABULATED_IDENTITY);
		},
	};
}

/** An entry of the program's table of layouts: the template, its atoms' identities, and the instance's layout. */
export type TabledLayoutEntry = readonly [string, readonly string[], SortLayout];

const tabledKey = (template: string, atoms: readonly string[]): string => `${template}:${atoms.join(",")}`;

const tabledLayouts = new Map<string, SortLayout>();

/** Adds rustc's layout of each instance generic code is handed from the table, which the program's build, and that of each package it imports, tabulates. */
export function setTabled(entries: readonly TabledLayoutEntry[]): undefined {
	for (const [template, atoms, layout] of entries) tabledLayouts.set(tabledKey(template, atoms), layout);
}

/**
 * The layout of an instance of a type no layout of its parts composes, built of parameters no one site knows all of: the
 * program's table's, of rustc's hash of the type as its item writes it, `template`, and of its atoms' identities.
 */
export function tabled(template: string, atoms: readonly SortLayout[]): SortLayout {
	// As `identified`: an instance the build did not tabulate fails where it is read.
	return (
		tabledLayouts.get(tabledKey(template, atoms.map(identityOf))) ??
		unreadable("rydshift: an instance of a type whose layout the program's build did not tabulate")
	);
}

function fail(message: string): never {
	throw new Error(message);
}

/** A layout every read of which fails with `message`. */
function unreadable(message: string): SortLayout {
	return {
		get size(): never {
			return fail(message);
		},
		get align(): never {
			return fail(message);
		},
		get niche(): never {
			return fail(message);
		},
		get uninhabited(): never {
			return fail(message);
		},
		get fieldOffsets(): never {
			return fail(message);
		},
		get copy(): never {
			return fail(message);
		},
		get freeze(): never {
			return fail(message);
		},
		get dropFree(): never {
			return fail(message);
		},
		get name(): never {
			return fail(message);
		},
		get identity(): never {
			return fail(message);
		},
		get discriminant(): never {
			return fail(message);
		},
	};
}

/**
 * What a call hands for a requirement of an impl it does not select, a type that does not exist where it is handed: only
 * that impl's members read it, so nothing does.
 */
export const unframed: SortLayout = unreadable("rydshift: the layout of a type parameter the calling code gives no type of was read");
export const unread: SortLayout = unreadable("rydshift: the layout of a type a call hands only for an impl it does not select was read");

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
		parts.every((part) => part.dropFree),
		name,
	);
}

/** `[element; count]`, `Copy` and `Freeze` where its element is, whatever `count`, and free of drop glue where its element is or `count` is zero. */
export function array(element: SortLayout, count: number): SortLayout;
export function array(element: Part, count: number): Part;
export function array(element: Part, count: number): Part {
	if (element === undefined) return undefined;
	return composed(
		arrayLayout(element, count),
		element.copy,
		element.freeze,
		count === 0 || element.dropFree,
		`[${element.name}; ${count}]`,
	);
}

/**
 * A type rustc lays out whatever its parameters, as `Vec<T>`, whose `Copy`, `Freeze`, drop glue
 * and name are still theirs.
 */
export function laid(
	memory: RustLayout,
	copy: LayoutFlag<SortLayout>,
	freeze: LayoutFlag<SortLayout>,
	dropFree: LayoutFlag<SortLayout>,
	name: readonly NamePiece<SortLayout>[],
): SortLayout;
export function laid(
	memory: RustLayout,
	copy: LayoutFlag<Part>,
	freeze: LayoutFlag<Part>,
	dropFree: LayoutFlag<Part>,
	name: readonly NamePiece<Part>[],
): Part;
export function laid(
	memory: RustLayout,
	copy: LayoutFlag<Part>,
	freeze: LayoutFlag<Part>,
	dropFree: LayoutFlag<Part>,
	name: readonly NamePiece<Part>[],
): Part {
	const parts = [...flagParts(copy), ...flagParts(freeze), ...flagParts(dropFree), ...nameParts(name)];
	if (!present(parts)) return undefined;
	return composed(
		memory,
		flagValue(copy, (part) => part.copy),
		flagValue(freeze, (part) => part.freeze),
		flagValue(dropFree, (part) => part.dropFree),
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
	readonly dropFree: LayoutFlag<P>;
	readonly name: readonly NamePiece<P>[];
}

function aggregateParts(traits: AggregateTraits<Part>): readonly Part[] {
	return [...flagParts(traits.copy), ...flagParts(traits.freeze), ...flagParts(traits.dropFree), ...nameParts(traits.name)];
}

function isPresentPiece(piece: NamePiece<Part>): piece is NamePiece<SortLayout> {
	return piece !== undefined;
}

function finished(memory: RustLayout, traits: AggregateTraits<Part>): SortLayout {
	return composed(
		traits.hidesNiche ? withoutNiche(memory) : memory,
		flagValue(traits.copy, (part) => part.copy),
		flagValue(traits.freeze, (part) => part.freeze),
		flagValue(traits.dropFree, (part) => part.dropFree),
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
