// The layout of a type as rustc composes it of its parts' (`rustc_abi::layout`, at the pinned
// toolchain): its size, which its sorts read, and what composing reads of it (its alignment, its
// largest niche, whether it has a value). Generic code composes the layout of a type built of
// those it is handed, as rustc would of the same parts, for a target whose integers align to
// their size and whose aggregates align to a byte at least.

/**
 * A scalar's values that are no value of its type, which an enum around it may use as tags:
 * rustc's `Niche`, its valid values `start..=end` wrapping within `bytes` bytes, at `offset`.
 */
export interface LayoutNiche {
	readonly offset: LayoutSize;
	readonly bytes: number;
	readonly start: bigint;
	readonly end: bigint;
}

/** What composing reads of a type's layout: rustc's `LayoutData`, as far as its size, its alignment and its niche follow from it. */
export interface RustLayout {
	readonly size: LayoutSize;
	readonly align: number;
	readonly niche?: LayoutNiche;
	readonly uninhabited?: true;
	readonly fieldOffsets?: readonly (readonly LayoutSize[])[];
}

/** A byte count, exact past the largest exactly represented JavaScript number. */
export type LayoutSize = number | bigint;

const MAXIMUM_NUMBER_SIZE = BigInt(Number.MAX_SAFE_INTEGER);

/** A layout byte count as an exact integer. */
export function exactSize(size: LayoutSize): bigint {
	return BigInt(size);
}

/** An exact byte count in the compact representation a layout uses. */
export function layoutSize(size: bigint): LayoutSize {
	return size <= MAXIMUM_NUMBER_SIZE ? Number(size) : size;
}

/** Adds exact layout byte counts. */
export function addedSize(left: LayoutSize, right: LayoutSize): LayoutSize {
	return layoutSize(exactSize(left) + exactSize(right));
}

/** The largest value of `bytes` bytes, unsigned. */
export function nicheMax(bytes: number): bigint {
	return (1n << BigInt(bytes * 8)) - 1n;
}

/** How many values of `niche`'s scalar are no value of its type. */
export function nicheAvailable(niche: LayoutNiche): bigint {
	return (niche.start - (niche.end + 1n)) & nicheMax(niche.bytes);
}

/** The niche of a scalar at `offset` with the valid values `start..=end`, where it has any. */
export function nicheOf(offset: LayoutSize, bytes: number, start: bigint, end: bigint): LayoutNiche | undefined {
	const niche = { offset, bytes, start, end };
	return nicheAvailable(niche) > 0n ? niche : undefined;
}

/** `value`, a value of `bytes` bytes, as the signed integer of that width it is. */
export function signExtended(value: bigint, bytes: number): bigint {
	return BigInt.asIntN(bytes * 8, value);
}

function magnitude(value: bigint): bigint {
	return value < 0n ? -value : value;
}

/**
 * `Niche::reserve`: the first of `count` values taken for tags, and the scalar's valid values
 * with them, where it has that many.
 */
export function reserveNiche(niche: LayoutNiche, count: bigint): { readonly start: bigint; readonly niche: LayoutNiche } | undefined {
	const max = nicheMax(niche.bytes);
	const available = (niche.start - niche.end - 1n) & max;
	if (count > available) return undefined;
	const moveStart = () => {
		const moved = (niche.start - count) & max;
		return { start: moved, niche: { ...niche, start: moved } };
	};
	const moveEnd = () => {
		const first = (niche.end + 1n) & max;
		const moved = (niche.end + count) & max;
		return { start: first, niche: { ...niche, end: moved } };
	};
	const distanceEndZero = max - niche.end;
	if (count === 1n && !(niche.start === 0n && niche.end === 1n)) {
		const nextUp = magnitude(signExtended((niche.end + 1n) & max, niche.bytes));
		const nextDown = magnitude(signExtended((niche.start - 1n) & max, niche.bytes));
		return nextDown <= nextUp ? moveStart() : moveEnd();
	}
	if (niche.start > niche.end) return moveEnd();
	if (niche.start <= distanceEndZero) return count <= niche.start ? moveStart() : moveEnd();
	const moved = (niche.end + count) & max;
	const overshotZero = moved >= 1n && moved <= niche.end;
	return overshotZero ? moveStart() : moveEnd();
}

/** A layout of `size` and `align`, with its niche and whether it has no value where it has either. */
export function rustLayout(
	size: LayoutSize,
	align: number,
	niche: LayoutNiche | undefined,
	uninhabited: boolean,
	fieldOffsets?: readonly (readonly LayoutSize[])[],
): RustLayout {
	const inhabited = niche === undefined ? { size, align } : { size, align, niche };
	const laid = fieldOffsets === undefined ? inhabited : { ...inhabited, fieldOffsets };
	return uninhabited ? { ...laid, uninhabited } : laid;
}

/** The offset of `field` in `variant`, as supplied by the `offset_of` intrinsic. */
export function fieldOffset<L extends RustLayout>(layout: L, variant: number, field: number): LayoutSize {
	const offsets = layout.fieldOffsets?.[variant];
	const offset = offsets?.[field];
	if (offset === undefined) throw new Error("rydshift: an offset query outside its type's fields");
	return offset;
}

/** `Layout::new`: the size and alignment of a type's layout, which is all a `Layout` holds. */
export function queriedLayout<L extends RustLayout>(layout: L): RustLayout {
	return { size: layout.size, align: layout.align };
}

/** `size_of_val` of a slice or text: `length` elements of `element`'s layout. */
export function unsizedSize<L extends RustLayout>(element: L, length: number): LayoutSize {
	return layoutSize(exactSize(element.size) * BigInt(length));
}

/** `Layout::for_value` of a slice or text: `length` elements of `element`'s layout. */
export function unsizedLayout<L extends RustLayout>(element: L, length: number): RustLayout {
	return { size: unsizedSize(element, length), align: element.align };
}

/**
 * The layout of a value whose unsized tail has the layout `tail`, laid as Rust's `size_of_val`
 * lays it after the prefix of the type around it: the tail starts at `offset` rounded up to its
 * alignment, which a `repr(packed)` caps at `packed` where that is not 0, and the whole is the
 * larger of `align` and that alignment, its size rounded up to it.
 */
export function enclosingLayout<L extends RustLayout>(
	tail: L,
	offset: number | bigint,
	align: number | bigint,
	packed: number | bigint,
): RustLayout {
	const cap = BigInt(packed);
	const own = BigInt(tail.align);
	const tailAlign = cap === 0n || own < cap ? own : cap;
	const prefixAlign = BigInt(align);
	const whole = prefixAlign > tailAlign ? prefixAlign : tailAlign;
	const start = roundedUp(BigInt(offset), tailAlign);
	const size = roundedUp(start + exactSize(tail.size), whole);
	return { size: layoutSize(size), align: Number(whole) };
}

/** `value` rounded up to a multiple of `align`, a power of two. */
function roundedUp(value: bigint, align: bigint): bigint {
	return (value + align - 1n) & ~(align - 1n);
}

/**
 * `Layout::array`: the size and alignment of the repeated layout, which is all a `Layout` holds,
 * or its zero-sized error past `isize::MAX`. The element is any layout, a type's whole one too.
 */
export function queriedArray<L extends RustLayout>(
	element: L,
	count: number | bigint,
): { readonly ok: true; readonly value: RustLayout } | { readonly ok: false; readonly error: undefined } {
	const usizeMax = (1n << 64n) - 1n;
	const rawCount = typeof count === "bigint" ? count : BigInt(count);
	const exactCount = rawCount > usizeMax ? usizeMax : rawCount;
	const bytes = exactCount * exactSize(element.size);
	const limit = (1n << 63n) - 1n - BigInt(element.align - 1);
	if (bytes > limit) return { ok: false, error: undefined };
	return { ok: true, value: { size: layoutSize(bytes), align: element.align } };
}

/**
 * `Layout::from_size_align`: the layout of `size` bytes aligned to `align`, or its zero-sized
 * error where `align` is no power of two or `size` rounded up to it passes `isize::MAX`.
 */
export function fromSizeAlign(
	size: number | bigint,
	align: number | bigint,
): { readonly ok: true; readonly value: RustLayout } | { readonly ok: false; readonly error: undefined } {
	const exactAlign = BigInt(align);
	if (exactAlign === 0n || (exactAlign & (exactAlign - 1n)) !== 0n) return { ok: false, error: undefined };
	const exactBytes = BigInt(size);
	if (exactBytes > (1n << 63n) - exactAlign) return { ok: false, error: undefined };
	return { ok: true, value: { size: layoutSize(exactBytes), align: Number(exactAlign) } };
}

/** `[element; count]`. */
export function arrayLayout<L extends RustLayout>(element: L, count: LayoutSize): RustLayout {
	return rustLayout(
		layoutSize(exactSize(element.size) * exactSize(count)),
		element.align,
		exactSize(count) === 0n ? undefined : element.niche,
		element.uninhabited === true && exactSize(count) !== 0n,
	);
}

/**
 * The same, its niche hidden: what an `UnsafeCell` holds, which may change behind a shared
 * reference, so no enum may tag itself in it.
 */
export function withoutNiche<L extends RustLayout>(layout: L): RustLayout {
	return rustLayout(layout.size, layout.align, undefined, layout.uninhabited === true, layout.fieldOffsets);
}

/** An integer of the target as a tag or a discriminant, by its width in bytes: rustc's `Integer`. */
export type LayoutInteger = 1 | 2 | 4 | 8 | 16;

/** The smallest integer that holds `value`, unsigned. */
export function fittingUnsigned(value: bigint): LayoutInteger {
	if (value <= 0xffn) return 1;
	if (value <= 0xffffn) return 2;
	if (value <= 0xffff_ffffn) return 4;
	if (value <= 0xffff_ffff_ffff_ffffn) return 8;
	return 16;
}

/** The smallest integer that holds `value`, signed. */
export function fittingSigned(value: bigint): LayoutInteger {
	if (value >= -0x80n && value <= 0x7fn) return 1;
	if (value >= -0x8000n && value <= 0x7fffn) return 2;
	if (value >= -0x8000_0000n && value <= 0x7fff_ffffn) return 4;
	if (value >= -0x8000_0000_0000_0000n && value <= 0x7fff_ffff_ffff_ffffn) return 8;
	return 16;
}

/** The integer aligned to `align` and as wide, where there is one. */
export function alignedInteger(align: number): LayoutInteger | undefined {
	switch (align) {
		case 1:
		case 2:
		case 4:
		case 8:
		case 16:
			return align;
		default:
			return undefined;
	}
}

/** A type's `#[repr]`, as far as its layout follows from it. */
export interface LayoutRepr {
	readonly c?: true;
	/** The integer of an enum's discriminant a `repr` names, and whether it is signed. */
	readonly int?: { readonly integer: LayoutInteger; readonly signed: boolean };
	readonly pack?: number;
	readonly align?: number;
}

/** `repr(Rust)`. */
export const REPR_RUST: LayoutRepr = {};

/** Whether a `repr` fixes the order of a struct's fields and an enum's layout. */
export function fixesLayout(repr: LayoutRepr): boolean {
	return repr.c === true || repr.int !== undefined;
}

/** Rounds `size` up to a multiple of `align`. */
export function aligned(size: LayoutSize, align: number): LayoutSize {
	const exact = exactSize(size);
	const exactAlign = BigInt(align);
	return layoutSize(((exact + exactAlign - 1n) / exactAlign) * exactAlign);
}
