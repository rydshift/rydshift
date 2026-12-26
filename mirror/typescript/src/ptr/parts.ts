// What a placed getter gives of each part it finds: the reference to its place, the object that
// lies there, or the value.
import type { ArrayIter } from "../iter/iter.ts";
import { placePart } from "../lang/address.ts";
import { deref, placeOfRef, type Ref, SliceRef } from "../lang/ref.ts";

/** A part a placed getter gives as the reference to its place, where the program keeps that. */
export function keptPart<T>(reference: Ref<T>): Ref<T> {
	return reference;
}

/**
 * A part a placed getter gives as the object it refers to, which lies where its `Ref` is placed:
 * the program reads the addresses of references to it.
 */
export function objectPart<T>(reference: Ref<T>): T {
	const value = reference.v;
	const place = placeOfRef(reference);
	if (typeof value === "object" && value !== null && place !== undefined) placePart(value, place);
	return value;
}

/**
 * The parts an iterator of a placed getter gives as the objects they refer to, an iterator of
 * the same kind: a shared borrow keeps each where it lies while the iterator reads it.
 */
export function objectParts<T>(places: ArrayIter<Ref<T>>): ArrayIter<T> {
	return places.mapped((place) => objectPart(place));
}

/** A part a placed getter gives generic code: an object as itself, where it lies, and a value as its place. */
export function genericPart<T>(reference: Ref<T>): T | Ref<T> {
	if (reference instanceof SliceRef) return reference;
	return typeof reference.v === "object" && reference.v !== null ? objectPart(reference) : reference;
}

/** The parts an iterator of a placed getter gives generic code, an iterator of the same kind. */
export function genericParts<T>(places: ArrayIter<Ref<T>>): ArrayIter<T | Ref<T>> {
	return places.mapped((place) => genericPart(place));
}

/** A part a placed getter gives as the value it refers to, where the program reads no place of it. */
export function valuePart<T>(reference: Ref<T>): T {
	return reference.v;
}

/** What each of `places`, the places of keys looked up, holds, or the object that is one itself. */
export function valuesOf<T>(places: readonly (T | Ref<T>)[]): T[] {
	return places.map((place) => deref(place));
}

/** How a set operation holds the elements it lends: as what is given of the place of each, which is read back to compare it. */
export interface ElementPart<T, P> {
	give(place: Ref<T>): P;
	read(part: P): T;
}

/** Each element as the reference to its place. */
export function keptElement<T>(): ElementPart<T, Ref<T>> {
	return { give: keptPart, read: (place) => place.v };
}

/** Each element as the object it is, which lies there. */
export function objectElement<T>(): ElementPart<T, T> {
	return { give: objectPart, read: (object) => object };
}

/** Each element as generic code holds it. */
export function genericElement<T>(): ElementPart<T, T | Ref<T>> {
	return { give: genericPart, read: deref };
}
