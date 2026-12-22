/**
 * Where places of generic code lie: a part of a value of a generic type, by the layouts its code
 * is handed, and what a reference generic code keeps refers to, where that is a place.
 */
import type { PlaceAddress } from "../lang/address.ts";
import { placeOfRef, type Ref } from "../lang/ref.ts";
import { exactSize, fieldOffset, type RustLayout } from "../slice/sort/rust-layout.ts";

/** The bytes the field `field` of the variant `variant` lies into a value of `layout`. */
export function handedField(layout: RustLayout, variant: number, field: number): bigint {
	return exactSize(fieldOffset(layout, variant, field));
}

/** The bytes the element `index` of an array of elements of `layout` lies into it. */
export function handedElement(layout: RustLayout, index: bigint): bigint {
	return exactSize(layout.size) * index;
}

/** What a value of `layout` is aligned at. */
export function handedAlign(layout: RustLayout): bigint {
	return exactSize(layout.align);
}

/** The bytes a value of `layout` spans. */
export function handedSize(layout: RustLayout): bigint {
	return exactSize(layout.size);
}

/**
 * Where what `reference`, a reference generic code keeps, refers to lies: the place of its `Ref`,
 * or none where it is the object it refers to, which lies in itself.
 */
export function genericPlace<T>(reference: T | Ref<T>): PlaceAddress | undefined {
	return placeOfRef(reference);
}
