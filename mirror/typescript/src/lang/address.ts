import { bufferOf } from "../vec/capacity.ts";

/** Where the addresses of objects start, past the null page, and how far apart they are. */
const FIRST_ADDRESS = 0x1000n;
const ADDRESS_STRIDE = 0x10n;

const addresses = new WeakMap<object, bigint>();
let nextAddress = FIRST_ADDRESS;

/** What an object that views another as one of another type keeps it under. */
export const VIEWED: unique symbol = Symbol("rydshift.viewed");

/** `view`, which is the object `origin` as one of another type, and lies where it does. */
export function viewing<View extends object>(view: View, origin: object): View {
	Object.defineProperty(view, VIEWED, { value: origin });
	return view;
}

/** The object `object` is a view of, through views of views: itself where it views none. */
export function viewedOrigin(object: object): object {
	const origin: unknown = Reflect.get(object, VIEWED);
	return typeof origin === "object" && origin !== null ? viewedOrigin(origin) : object;
}

/** The values boxed at no allocation, each at its alignment, as Rust's box of a zero-sized value is. */
const dangling = new WeakMap<object, bigint>();

/** `object`, boxed where it takes no bytes, lies at `align`, as every such box of its type does. */
export function danglingAt(object: object, align: bigint): void {
	dangling.set(object, align);
}

/** Where each object last handed out of a row lay in it. */
const rowPlaces = new WeakMap<object, bigint>();

/**
 * Gives each element of `array` that is an object the address it lies at in the row at `row`,
 * `size` bytes apart: the address of a pointer to it is its place's, as it is while a reference
 * to it borrows the row.
 */
export function placeElements(array: readonly unknown[], row: bigint, size: bigint): void {
	for (let index = 0; index < array.length; index += 1) {
		const element = array[index];
		if (typeof element !== "object" || element === null || dangling.has(element)) continue;
		rowPlaces.set(element, row + BigInt(index) * size);
	}
}

/** Where each object last borrowed as a part of another lies in it. */
const partPlaces = new WeakMap<object, PlaceAddress>();

/** `object` is the part of another at `place`: a pointer to it has the address of that place. */
export function placePart(object: object, place: PlaceAddress): void {
	if (place.storage !== object) partPlaces.set(object, place);
}

/** Where `object` lies in what it was handed out of, where it was. */
function lyingIn(object: object): bigint | undefined {
	return dangling.get(object) ?? rowPlaces.get(object) ?? partPlaces.get(object)?.address;
}

/** The address of `object`, which is its own for as long as it lives and no other object's. */
export function address(object: object): bigint {
	const boxed = lyingIn(object);
	if (boxed !== undefined) return boxed;
	const known = addresses.get(object);
	if (known !== undefined) return known;
	const origin: unknown = Reflect.get(object, VIEWED);
	if (typeof origin === "object" && origin !== null) return address(origin);
	const given = nextAddress;
	nextAddress += ADDRESS_STRIDE;
	addresses.set(object, given);
	return given;
}

/**
 * The address of `storage`, which stands for `size` bytes: no other object's address falls within
 * them.
 */
export function reserved(storage: object, size: bigint): bigint {
	const lying = lyingIn(storage);
	if (lying !== undefined) return lying;
	const known = addresses.get(storage);
	if (known !== undefined) return known;
	const given = nextAddress;
	const spanned = size > ADDRESS_STRIDE ? size : ADDRESS_STRIDE;
	nextAddress += (spanned + ADDRESS_STRIDE - 1n) / ADDRESS_STRIDE * ADDRESS_STRIDE;
	addresses.set(storage, given);
	return given;
}

/** Whether where any array's elements lie was read, which a program that reads no address never does. */
let laid = false;

/** Where the elements each array keeps lie, and the bytes they were given. */
const elements = new WeakMap<object, { readonly address: bigint; readonly spanned: bigint }>();

/**
 * The address of the first element `array` keeps, where its elements are `size` bytes in all: its
 * own, apart from the array's, and another once they outgrow the bytes they were given, as a
 * vector's elements move when it grows.
 */
export function elementsAddress(array: object, size: bigint): bigint {
	const known = elements.get(array);
	if (known !== undefined && size <= known.spanned) return known.address;
	laid = true;
	const spanned = size > ADDRESS_STRIDE ? (size + ADDRESS_STRIDE - 1n) / ADDRESS_STRIDE * ADDRESS_STRIDE : ADDRESS_STRIDE;
	const given = { address: nextAddress, spanned };
	nextAddress += spanned;
	elements.set(array, given);
	return given.address;
}

/**
 * The elements `array` keeps lie at `at`, in `spanned` bytes another side has, until they outgrow
 * them. Elements of no bytes lie at their alignment, wherever that side says.
 */
export function elementsAt(array: object, at: bigint, spanned: bigint): void {
	if (spanned === 0n) return;
	laid = true;
	elements.set(array, { address: at, spanned });
}

/**
 * Where a place the program holds by value lies, as the address Rust gives it: `offset` bytes
 * into storage the runtime reserves for the variable or allocation the place is a part of.
 */
export class PlaceAddress {
	constructor(
		readonly storage: object,
		readonly offset: bigint,
	) {}

	/** The address Rust compares, orders and hashes a pointer to the place by. */
	get address(): bigint {
		return address(this.storage) + this.offset;
	}

	/** Where the part `offset` bytes into the place lies. */
	at(offset: bigint): PlaceAddress {
		return new PlaceAddress(this.storage, this.offset + offset);
	}
}

/** The size of the elements of each array a reference to one of them is placed by, and where they lie where a variable holds the array. */
const layouts = new WeakMap<
	readonly unknown[],
	{ readonly size: bigint; readonly align: bigint; readonly lying: PlaceAddress | undefined }
>();

/** The arrays the program made slices of, whose elements start where each does. */
const sliced = new WeakSet<object>();

/** `array`, an array of the program's, made the slice of its elements. */
export function slicedArray<A extends object>(array: A): A {
	sliced.add(array);
	return array;
}

/**
 * `array`'s elements are `size` bytes each at `align`, and lie at `lying` where a variable holds
 * it, or, those of an array made a slice, where that is.
 */
export function layElements(array: readonly unknown[], size: bigint, align: bigint, lying: PlaceAddress | undefined): void {
	laid = true;
	const viewed = rowViews.get(array);
	if (viewed !== undefined) {
		// The elements a copy views lie where the row it was made of has them.
		if (!layouts.has(viewed.array)) layElements(viewed.array, size, align, undefined);
		return;
	}
	if (lying === undefined && sliced.has(array)) {
		reserved(array, size * BigInt(array.length));
		layouts.set(array, { size, align, lying: new PlaceAddress(array, 0n) });
		return;
	}
	layouts.set(array, { size, align, lying });
}

/** The row each copy of one lies in, and which of its elements the copy starts at. */
const rowViews = new WeakMap<readonly unknown[], { readonly array: readonly unknown[]; readonly start: number }>();

/**
 * `copy`, which holds what `array` does from element `start`, lies where those elements do, as a
 * copy generic code is handed in place of a shared row does.
 */
export function viewRow(copy: readonly unknown[], array: readonly unknown[], start: number): void {
	const viewed = rowViews.get(array);
	rowViews.set(copy, viewed === undefined ? { array, start } : { array: viewed.array, start: viewed.start + start });
}

/** `taken` holds the elements `array` gave up, which lie where they did, as a vector's buffer does as it moves. */
export function moveElements(array: readonly unknown[], taken: readonly unknown[]): void {
	if (!laid) return;
	const lying = elements.get(array);
	const layout = layouts.get(array);
	const viewed = rowViews.get(array);
	if (lying !== undefined) elements.set(taken, lying);
	if (layout !== undefined) layouts.set(taken, layout);
	if (viewed !== undefined) rowViews.set(taken, viewed);
	elements.delete(array);
	layouts.delete(array);
	rowViews.delete(array);
}

/** Whether the elements of `array` were laid out where they lie. */
export function isLaidOut(array: readonly unknown[]): boolean {
	const viewed = rowViews.get(array);
	return viewed === undefined ? layouts.has(array) : isLaidOut(viewed.array);
}

/**
 * Where what holds `array`, of elements of `size` bytes each, lies: the variable they were laid out
 * in, or the array itself where it was made a slice. None where its elements are an allocation's.
 */
function heldAt(array: readonly unknown[], size: bigint): PlaceAddress | undefined {
	const lying = layouts.get(array)?.lying;
	if (lying !== undefined || !sliced.has(array)) return lying;
	reserved(array, size * BigInt(array.length));
	return new PlaceAddress(array, 0n);
}

/**
 * Where element `index` of `array` lies, if its elements were laid out: elements of no size held
 * by no variable lie at their alignment, as those of Rust's dangling buffer do.
 */
export function elementPlace(array: readonly unknown[], index: number): PlaceAddress | undefined {
	const viewed = rowViews.get(array);
	if (viewed !== undefined) return elementPlace(viewed.array, viewed.start + index);
	const layout = layouts.get(array);
	if (layout === undefined) return undefined;
	const offset = BigInt(index) * layout.size;
	if (layout.lying !== undefined) return layout.lying.at(offset);
	return layout.size === 0n ? new FixedPlace(layout.align) : new ElementPlace(array, layout.size, offset);
}

/**
 * Where the elements of `array`, of `size` bytes each, start: where the variable that holds it
 * lies, else in storage of their own, and at `align` where they take no bytes, as those of a
 * vector that allocated none do.
 */
export function rowAddress(array: readonly unknown[], size: bigint, align: bigint): bigint {
	const viewed = rowViews.get(array);
	if (viewed !== undefined) return rowAddress(viewed.array, size, align) + BigInt(viewed.start) * size;
	const lying = heldAt(array, size);
	if (lying !== undefined) return lying.address;
	const held = BigInt(heldElements(array)) * size;
	return held === 0n ? align : elementsAddress(array, held);
}

/** Where the part `offset` bytes into the elements of `array`, of `size` bytes each, lies, as `rowAddress` places them. */
export function rowPlace(array: readonly unknown[], size: bigint, align: bigint, offset: bigint): PlaceAddress {
	const viewed = rowViews.get(array);
	if (viewed !== undefined) return rowPlace(viewed.array, size, align, offset + BigInt(viewed.start) * size);
	const lying = heldAt(array, size);
	if (lying !== undefined) return lying.at(offset);
	return BigInt(heldElements(array)) * size === 0n ? new FixedPlace(align + offset) : new ElementPlace(array, size, offset);
}

/** Where a run of an array's elements is in the allocation they are in. */
export interface RunPlace {
	/** The array. */
	readonly array: readonly unknown[];
	/** Where the array's first element lies, and which element of the allocation it is. */
	readonly base: PlaceAddress;
	readonly start: bigint;
	readonly allocation: bigint;
	/** Which element of the allocation the run starts at. */
	readonly first: bigint;
}

/** Lays `elements`, given back from `lent`'s allocation from its element `first` on, where they lie there. */
export function layGivenBack(elements: readonly unknown[], lent: RunPlace, first: bigint): void {
	viewRow(elements, lent.array, Number(first - lent.start));
}

/**
 * The allocation the elements of `array`, of `size` bytes each where nothing laid them out, are
 * in, and which of its elements the one at `start` is, so what is lent of them again is found
 * there. None of elements of no size or of an array that holds none, which are in none.
 */
export function runPlace(array: readonly unknown[], start: number, size: bigint): RunPlace | undefined {
	const layout = layouts.get(array);
	const stride = layout?.size ?? size;
	const place = rowPlace(array, stride, layout?.align ?? size, BigInt(start) * stride);
	const allocation = placedAllocation(place);
	if (allocation === undefined || stride === 0n) return undefined;
	const base = rowPlace(array, stride, layout?.align ?? size, 0n);
	return { array, base, allocation, first: place.offset / stride, start: base.offset / stride };
}

/** A place at `at`, an address no storage of the runtime's stands for, as a dangling pointer's. */
class FixedPlace extends PlaceAddress {
	constructor(private readonly fixed: bigint) {
		super(FixedPlace, 0n);
	}

	override get address(): bigint {
		return this.fixed;
	}

	override at(offset: bigint): PlaceAddress {
		return new FixedPlace(this.fixed + offset);
	}
}

/** The place at the address `at`. */
export function fixedPlace(at: bigint): PlaceAddress {
	return new FixedPlace(at);
}

/** Where the storage `place` is part of starts, where the runtime reserved storage for it. */
export function placedAllocation(place: PlaceAddress): bigint | undefined {
	return place instanceof FixedPlace ? undefined : place.address - place.offset;
}

/** How many elements `array` has room for: a vector's capacity, which its elements move past. */
export function heldElements(array: readonly unknown[]): number {
	const buffer = bufferOf(array);
	return buffer === undefined || buffer.cap < array.length ? array.length : buffer.cap;
}

/** Where a part of the elements an array keeps lies, `offset` bytes past the first. */
class ElementPlace extends PlaceAddress {
	constructor(
		private readonly array: readonly unknown[],
		private readonly size: bigint,
		offset: bigint,
	) {
		super(array, offset);
	}

	override get address(): bigint {
		return elementsAddress(this.array, BigInt(heldElements(this.array)) * this.size) + this.offset;
	}

	override at(offset: bigint): PlaceAddress {
		return new ElementPlace(this.array, this.size, this.offset + offset);
	}
}

/**
 * A value with an address of its own outside the program's objects: one an island keeps, at the
 * island's address of it, with the metadata a pointer to it carries where only that knows its
 * size, which a sized value's has none of.
 */
export abstract class Placed {
	abstract readonly address: bigint;
	abstract readonly extent: bigint | undefined;
}
