// A struct's, a tuple's or an enum variant's layout of its fields' layouts, as rustc's
// `layout_of_univariant` lays them out: reordered for `repr(Rust)`, largest alignments first
// with the largest niche towards one end, each field at the next offset its alignment allows.
import {
	aligned,
	exactSize,
	fixesLayout,
	type LayoutNiche,
	type LayoutRepr,
	type LayoutSize,
	layoutSize,
	nicheAvailable,
	type RustLayout,
	rustLayout,
} from "./rust-layout.ts";

/**
 * How a run of fields is laid out: alone, alone with a last field that may be unsized, which
 * stays last, or after an enum's tag of `size` bytes aligned to `align`.
 */
export type StructKind =
	| { readonly kind: "alwaysSized" }
	| { readonly kind: "maybeUnsized" }
	| { readonly kind: "prefixed"; readonly size: LayoutSize; readonly align: number };

export const ALWAYS_SIZED: StructKind = { kind: "alwaysSized" };

/** Towards which end of a struct the largest niche is placed. */
type NicheBias = "start" | "end";

/** A univariant layout and the fields' indexes by increasing offset. */
export interface LaidVariant {
	readonly layout: RustLayout;
	readonly offsets: readonly LayoutSize[];
	readonly order: readonly number[];
}

/** The values of a field's niche that are no value of its type: none where it has no niche. */
function available(field: RustLayout): bigint {
	return field.niche === undefined ? 0n : nicheAvailable(field.niche);
}

/** The trailing zero bits of a positive integer, however wide. */
function trailingZeros(value: LayoutSize): number {
	let count = 0;
	let rest = exactSize(value);
	while (rest > 0n && rest % 2n === 0n) {
		rest /= 2n;
		count += 1;
	}
	return count;
}

/** The layout of a struct or a tuple of `fields`. */
export function univariant(fields: readonly RustLayout[], repr: LayoutRepr, maybeUnsized: boolean): RustLayout {
	return laidOut(fields, repr, maybeUnsized ? { kind: "maybeUnsized" } : ALWAYS_SIZED).layout;
}

/**
 * `layout_of_univariant`: biased towards the start, or the end where that leaves more room
 * before the niche than either side of it did.
 */
export function laidOut(fields: readonly RustLayout[], repr: LayoutRepr, kind: StructKind): LaidVariant {
	const laid = biased(fields, repr, kind, "start");
	if (kind.kind === "maybeUnsized") return laid;
	const niche = laid.layout.niche;
	if (niche === undefined) return laid;
	const head = exactSize(niche.offset);
	const tail = exactSize(laid.layout.size) - head - BigInt(niche.bytes);
	if (!(fields.length > 1 && head !== 0n && tail > 0n)) return laid;
	const alternative = biased(fields, repr, kind, "end");
	const alternativeNiche = alternative.layout.niche;
	if (alternativeNiche === undefined) return laid;
	const alternativeHead = exactSize(alternativeNiche.offset);
	return alternativeHead > head && alternativeHead > tail ? alternative : laid;
}

/** The key that orders fields of equal alignment group and niche by where their niche is. */
function innerNicheKey(field: RustLayout, bias: NicheBias): bigint {
	const niche = field.niche;
	if (niche === undefined) return 0n;
	return bias === "start" ? exactSize(niche.offset) : BigInt.asUintN(64, ~(exactSize(field.size) - BigInt(niche.bytes) - exactSize(niche.offset)));
}

/** `layout_of_univariant_biased`. */
function biased(fields: readonly RustLayout[], repr: LayoutRepr, kind: StructKind, bias: NicheBias): LaidVariant {
	const pack = repr.pack;
	let align = 1;
	const order = fields.map((_field, index) => index);
	const end = kind.kind === "maybeUnsized" ? Math.max(fields.length - 1, 0) : fields.length;
	if (!fixesLayout(repr) && fields.length > 1) {
		const excludingTail = fields.slice(0, end);
		const maxFieldAlign = excludingTail.reduce((largest, field) => Math.max(largest, field.align), 1);
		const largestNicheSize = excludingTail.reduce((largest, field) => {
			const size = available(field);
			return size > largest ? size : largest;
		}, 0n);
		const groupKey = (field: RustLayout): number => {
			if (pack !== undefined) return Math.min(field.align, pack);
			const sizeAsAlign = trailingZeros(exactSize(field.size) > BigInt(field.align) ? field.size : field.align);
			if (largestNicheSize === 0n) return sizeAsAlign;
			if (bias === "start") return Math.min(trailingZeros(maxFieldAlign), sizeAsAlign);
			return available(field) === largestNicheSize ? trailingZeros(field.align) : sizeAsAlign;
		};
		const before: (first: RustLayout, second: RustLayout) => boolean =
			kind.kind === "prefixed"
				? (first, second) => {
					const firstGroup = groupKey(first);
					const secondGroup = groupKey(second);
					if (firstGroup !== secondGroup) return firstGroup < secondGroup;
					return available(first) < available(second);
				}
				: (first, second) => {
					const firstGroup = groupKey(first);
					const secondGroup = groupKey(second);
					if (firstGroup !== secondGroup) return firstGroup > secondGroup;
					const firstNiche = available(first);
					const secondNiche = available(second);
					if (firstNiche !== secondNiche) return bias === "start" ? firstNiche > secondNiche : firstNiche < secondNiche;
					return innerNicheKey(first, bias) < innerNicheKey(second, bias);
				};
		const optimizing = stablySorted(order.slice(0, end), (left, right) => {
			const first = fields[left];
			const second = fields[right];
			return first !== undefined && second !== undefined && before(first, second);
		});
		order.splice(0, end, ...optimizing);
	}
	let offset = 0n;
	const offsets: LayoutSize[] = fields.map(() => 0);
	let largestNiche: LayoutNiche | undefined;
	let largestNicheAvailable = 0n;
	if (kind.kind === "prefixed") {
		const effective = pack === undefined ? kind.align : Math.min(kind.align, pack);
		align = Math.max(align, effective);
		offset = exactSize(aligned(kind.size, effective));
	}
	for (const index of order) {
		const field = fields[index];
		if (field === undefined) continue;
		const fieldAlign = pack === undefined ? field.align : Math.min(field.align, pack);
		offset = exactSize(aligned(offset, fieldAlign));
		offsets[index] = layoutSize(offset);
		align = Math.max(align, fieldAlign);
		const niche = field.niche;
		if (niche !== undefined) {
			const nicheSize = nicheAvailable(niche);
			const preferred = bias === "start" ? nicheSize > largestNicheAvailable : nicheSize >= largestNicheAvailable;
			if (preferred) {
				largestNicheAvailable = nicheSize;
				largestNiche = { ...niche, offset: layoutSize(exactSize(niche.offset) + offset) };
			}
		}
		offset += exactSize(field.size);
	}
	if (repr.align !== undefined) align = Math.max(align, repr.align);
	const layout = rustLayout(
		aligned(offset, align),
		align,
		largestNiche,
		fields.some((field) => field.uninhabited === true),
		[offsets],
	);
	return { layout, offsets, order };
}

/** `indexes` sorted by `before`, equal ones kept in order, as Rust's `sort_by_key` keeps them. */
function stablySorted(indexes: readonly number[], before: (left: number, right: number) => boolean): number[] {
	// `Array.prototype.sort` is stable.
	return [...indexes].sort((left, right) => (before(left, right) ? -1 : before(right, left) ? 1 : 0));
}
