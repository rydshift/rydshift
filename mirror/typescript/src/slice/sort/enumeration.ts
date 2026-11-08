// A struct's or an enum's layout of its variants' fields' layouts, as rustc's
// `layout_of_struct_or_enum` lays them out: a struct, or an enum of one present variant, as that
// variant; any other enum tagged in the niche of its largest variant where every other variant
// fits around it, and by a tag of its own otherwise, whichever is smaller.
import {
	aligned,
	alignedInteger,
	exactSize,
	fittingSigned,
	fittingUnsigned,
	fixesLayout,
	type LayoutInteger,
	type LayoutRepr,
	type LayoutSize,
	nicheAvailable,
	nicheMax,
	nicheOf,
	reserveNiche,
	type RustLayout,
	rustLayout,
	signExtended,
} from "./rust-layout.ts";
import { ALWAYS_SIZED, laidOut } from "./univariant.ts";

/** The layout of `!`: no value, nothing in memory. */
const NEVER: RustLayout = { size: 0, align: 1, uninhabited: true };

function isOneZeroSized(field: RustLayout): boolean {
	return field.size === 0 && field.align === 1;
}

/** Whether a variant can never be made and takes no room: it needs no tag. */
function absent(fields: readonly RustLayout[]): boolean {
	return fields.some((field) => field.uninhabited === true) && fields.every(isOneZeroSized);
}

function availableOf(layout: RustLayout): bigint {
	return layout.niche === undefined ? 0n : nicheAvailable(layout.niche);
}

/**
 * The layout of an enum of `variants`, each its fields' layouts, whose discriminants are
 * `discriminants`, each as the discriminant's integer holds it.
 */
export function enumeration(
	variants: readonly (readonly RustLayout[])[],
	discriminants: readonly bigint[],
	repr: LayoutRepr,
): RustLayout {
	const present = variants.filter((fields) => fixesLayout(repr) || !absent(fields));
	const first = present[0];
	if (first === undefined) return NEVER;
	if (present.length === 1 && !fixesLayout(repr)) return laidOut(first, repr, ALWAYS_SIZED).layout;
	const tagged = taggedLayout(variants, discriminants, repr);
	const filling = nicheFilling(variants, repr);
	if (filling === undefined) return tagged;
	if (exactSize(tagged.size) > exactSize(filling.size)) return filling;
	if (tagged.size === filling.size && availableOf(tagged) < availableOf(filling)) return filling;
	return tagged;
}

/** The enum tagged in the niche of its largest variant, where every other fits around it. */
function nicheFilling(variants: readonly (readonly RustLayout[])[], repr: LayoutRepr): RustLayout | undefined {
	if (fixesLayout(repr) || variants.length < 2) return undefined;
	const laid = variants.map((fields) => laidOut(fields, repr, ALWAYS_SIZED));
	const align = laid.reduce((largest, variant) => Math.max(largest, variant.layout.align), 1);
	// The last of the largest, as `max_by_key` takes it.
	let largest = 0;
	let largestSize: LayoutSize = 0;
	laid.forEach((variant, index) => {
		if (exactSize(variant.layout.size) >= exactSize(largestSize)) {
			largest = index;
			largestSize = variant.layout.size;
		}
	});
	const needsTag = (fields: readonly RustLayout[], index: number) => index !== largest && !absent(fields);
	const start = variants.findIndex(needsTag);
	const last = variants.findLastIndex(needsTag);
	const niche = laid[largest]?.layout.niche;
	if (start < 0 || niche === undefined) return undefined;
	const reserved = reserveNiche(niche, BigInt(last - start + 1));
	if (reserved === undefined) return undefined;
	const size = aligned(largestSize, align);
	for (const [index, variant] of laid.entries()) {
		if (index === largest || exactSize(variant.layout.size) <= exactSize(niche.offset)) continue;
		const offset = aligned(exactSize(niche.offset) + BigInt(niche.bytes), variant.layout.align);
		if (exactSize(offset) + exactSize(variant.layout.size) > exactSize(size)) return undefined;
	}
	return rustLayout(
		size,
		align,
		nicheOf(niche.offset, niche.bytes, reserved.niche.start, reserved.niche.end),
		laid.every((variant) => variant.layout.uninhabited === true),
		laid.map((variant) => variant.offsets),
	);
}

/** The discriminant's integer and its sign: an `isize` but where a `repr` says. */
function discriminant(repr: LayoutRepr): { readonly integer: LayoutInteger; readonly signed: boolean } {
	return repr.int ?? { integer: 8, signed: true };
}

/** The enum tagged by an integer of its own before each variant's fields. */
function taggedLayout(
	variants: readonly (readonly RustLayout[])[],
	discriminants: readonly bigint[],
	repr: LayoutRepr,
): RustLayout {
	const { integer: discriminantType, signed } = discriminant(repr);
	const necessary = discriminants.filter((_value, index) => {
		const fields = variants[index] ?? [];
		return repr.c === true || fields.every((field) => field.uninhabited !== true);
	});
	let minNegative = 0n;
	let maxPositive = 0n;
	for (const value of necessary) {
		if (signed) {
			const extended = signExtended(value, discriminantType);
			if (extended >= 0n) {
				maxPositive = extended > maxPositive ? extended : maxPositive;
			} else {
				minNegative = extended < minNegative ? extended : minNegative;
			}
		} else if (value > maxPositive) {
			maxPositive = value;
		}
	}
	const minimal = tagInteger(minNegative, maxPositive, repr);
	let prefixAlign: number = minimal;
	if (repr.c === true) {
		for (const fields of variants) {
			for (const field of fields) prefixAlign = Math.max(prefixAlign, field.align);
		}
	}
	let size: LayoutSize = 0;
	let align = 1;
	let startAlign = 256;
	const fieldOffsets: (readonly LayoutSize[])[] = [];
	for (const fields of variants) {
		const laid = laidOut(fields, repr, { kind: "prefixed", size: minimal, align: prefixAlign });
		fieldOffsets.push(laid.offsets);
		const firstField = laid.order.map((index) => fields[index]).find((field) => field !== undefined && !isOneZeroSized(field));
		if (firstField !== undefined) startAlign = Math.min(startAlign, firstField.align);
		if (exactSize(laid.layout.size) > exactSize(size)) size = laid.layout.size;
		align = Math.max(align, laid.layout.align);
	}
	size = aligned(size, align);
	let tag = minimal;
	const widened = alignedInteger(startAlign);
	if (!fixesLayout(repr) && widened !== undefined && widened > minimal) tag = widened;
	const tagMax = nicheMax(tag);
	const range = smallestRange(necessary.map((value) => value & tagMax), tag);
	return rustLayout(
		size,
		align,
		nicheOf(0, tag, range.start, range.end),
		variants.every((fields) => fields.some((field) => field.uninhabited === true)),
		fieldOffsets,
	);
}

function wider(left: LayoutInteger, right: LayoutInteger): LayoutInteger {
	return left > right ? left : right;
}

/**
 * `discr_range_of_repr`: the smallest integer that holds every discriminant, at least a C enum's
 * for `repr(C)`, or the integer a `repr` names.
 */
function tagInteger(minNegative: bigint, maxPositive: bigint, repr: LayoutRepr): LayoutInteger {
	if (repr.int !== undefined) return repr.int.integer;
	const asUnsigned = BigInt.asUintN(128, minNegative);
	const unsignedFit = fittingUnsigned(asUnsigned > maxPositive ? asUnsigned : maxPositive);
	const signedFit = wider(fittingSigned(minNegative), fittingSigned(BigInt.asIntN(128, maxPositive)));
	const atLeast: LayoutInteger = repr.c === true ? 4 : 1;
	return wider(unsignedFit <= signedFit ? unsignedFit : signedFit, atLeast);
}

/**
 * `WrappingRange::smallest_range_containing`: the narrowest range of `bytes` bytes, wrapping or
 * not, that holds every value, the one that does not wrap where they are as narrow.
 */
function smallestRange(values: readonly bigint[], bytes: number): { readonly start: bigint; readonly end: bigint } {
	const sorted = [...values].sort((left, right) => (left < right ? -1 : left > right ? 1 : 0));
	const low = sorted[0];
	const high = sorted[sorted.length - 1];
	if (low === undefined || high === undefined) return { start: 0n, end: 0n };
	const max = nicheMax(bytes);
	if (high - low <= 1n << BigInt(bytes * 8 - 1)) return { start: low, end: high };
	let best = { start: low, end: high };
	let bestWidth = (high - low) & max;
	for (let index = 0; index + 1 < sorted.length; index += 1) {
		const end = sorted[index];
		const start = sorted[index + 1];
		if (end === undefined || start === undefined || start === end) continue;
		const width = (end - start) & max;
		if (width < bestWidth) {
			best = { start, end };
			bestWidth = width;
		}
	}
	return best;
}
