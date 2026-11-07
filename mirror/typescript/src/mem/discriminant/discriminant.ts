import { debugTupleFieldsFinish } from "../../fmt/builders.ts";
import type { Debug, Hash, PartialEq } from "../../lang/traits.ts";
import type { Hasher } from "../../hash/hash.ts";

export type DiscriminantInteger = number | bigint;

export class Discriminant {
	constructor(
		readonly value: DiscriminantInteger,
		readonly debug: Debug<DiscriminantInteger>,
		readonly hash: Hash<DiscriminantInteger>,
	) {}
}

export interface DiscriminantVariant {
	readonly name: string;
	readonly value: DiscriminantInteger;
}

export type DiscriminantReader = (value: unknown) => Discriminant;

function variantName(value: unknown, variants: readonly DiscriminantVariant[]): string | undefined {
	if (value === null) return variants.some((variant) => variant.name === "None") ? "None" : undefined;
	if (typeof value === "string") return value;
	if (typeof value === "object") {
		if ("tag" in value && typeof value.tag === "string") return value.tag;
		if ("ok" in value && typeof value.ok === "boolean") return value.ok ? "Ok" : "Err";
	}
	return variants.some((variant) => variant.name === "Some") ? "Some" : undefined;
}

/** Reads a value's variant using the representation generated code gives its enum. */
export function reader(
	variants: readonly DiscriminantVariant[],
	debug: Debug<DiscriminantInteger>,
	hash: Hash<DiscriminantInteger>,
): DiscriminantReader {
	return (source) => {
		const name = variantName(source, variants);
		const variant = variants.find((candidate) => candidate.name === name) ?? variants[0];
		return new Discriminant(variant?.value ?? 0, debug, hash);
	};
}

export function make(value: DiscriminantInteger, debug: Debug<DiscriminantInteger>, hash: Hash<DiscriminantInteger>): Discriminant {
	return new Discriminant(value, debug, hash);
}

/** Reads through the discriminator a whole type layout carries. */
export function fromLayout(layout: { readonly discriminant?: DiscriminantReader }, value: unknown): Discriminant {
	const discriminator = layout.discriminant;
	if (discriminator === undefined) throw new Error("rydshift: a type layout has no discriminant reader");
	return discriminator(value);
}

export const partialEqRecord: PartialEq<Discriminant> = {
	eq: (left, right) => left.value === right.value,
};

export const hashRecord: Hash<Discriminant> = {
	hash: (value: Discriminant, state: Hasher) => value.hash.hash(value.value, state),
};

/**
 * The `Debug` of a `mem::Discriminant`: `Discriminant(3)`, the discriminant written by `inner`,
 * the `Debug` of the integer it is. Its other records are that integer's.
 */
export const debugRecord: Debug<Discriminant> = {
	fmt: (value, formatter) => debugTupleFieldsFinish(formatter, "Discriminant", [value.value], [value.debug]),
};
