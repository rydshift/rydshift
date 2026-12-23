// What a placed getter gives of each part it finds: the reference to its place, the object that
// lies there, or the value.
import type { ArrayIter } from "../iter/iter.ts";
import { of } from "../iter/sources.ts";
import { placePart } from "../lang/address.ts";
import { placeOfRef, type Ref, SliceRef } from "../lang/ref.ts";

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
	return of(places.asSlice().map(objectPart), undefined, places.reading);
}

/** A part a placed getter gives generic code: an object as itself, where it lies, and a value as its place. */
export function genericPart<T>(reference: Ref<T>): T | Ref<T> {
	if (reference instanceof SliceRef) return reference;
	return typeof reference.v === "object" && reference.v !== null ? objectPart(reference) : reference;
}

/** The parts an iterator of a placed getter gives generic code, an iterator of the same kind. */
export function genericParts<T>(places: ArrayIter<Ref<T>>): ArrayIter<T | Ref<T>> {
	return of(places.asSlice().map(genericPart), undefined, places.reading);
}

/** A part a placed getter gives as the value it refers to, where the program reads no place of it. */
export function valuePart<T>(reference: Ref<T>): T {
	return reference.v;
}
