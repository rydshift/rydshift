// The records of the comparison, dereference and indexing traits of the standard library for a
// trait object of one of them: each method is the object's own, through the record its vtable
// holds, so a method the value's type does not override is the trait's default for that type.
import { greaterOrEqual, greaterThan, lessOrEqual, lessThan, notEqual } from "../cmp/cmp.ts";
import type { Dyn } from "./index.ts";
import { place } from "./dyn-places.ts";
import type { Location } from "./location.ts";
import type { PartialEq, PartialOrd } from "./traits.ts";

/** The trait's record an object's vtable holds: the vtable itself, for the object's own trait,
 * or a member of it, for a supertrait. */
type Held<Object, Record> = (object: Object) => Record;

export function objectPartialEq<Object extends Dyn<unknown>, U>(held: Held<Object, PartialEq<unknown, U>>): PartialEq<Object, U> {
  return {
    eq: (object, right, at) => held(object).eq(object.data, right, at),
    ne: (object, right, at) => notEqual(held(object), object.data, right, at),
  };
}

export function objectPartialOrd<Object extends Dyn<unknown>, U>(held: Held<Object, PartialOrd<unknown, U>>): PartialOrd<Object, U> {
  return {
    partialCmp: (object, right, at) => held(object).partialCmp(object.data, right, at),
    lt: (object, right, at) => lessThan(held(object), object.data, right, at),
    le: (object, right, at) => lessOrEqual(held(object), object.data, right, at),
    gt: (object, right, at) => greaterThan(held(object), object.data, right, at),
    ge: (object, right, at) => greaterOrEqual(held(object), object.data, right, at),
  };
}

export function objectDeref<Object extends Dyn<unknown>, Target>(
  held: Held<Object, { deref(value: unknown): Target }>,
): { deref(value: Object): Target } {
  return { deref: (object) => held(object).deref(object.data) };
}

export function objectDerefMut<Object extends Dyn<unknown>, Target>(
  held: Held<Object, { derefMut(value: unknown): Target }>,
): { derefMut(value: Object): Target } {
  return { derefMut: (object) => held(object).derefMut(place(object)) };
}

export function objectIndex<Object extends Dyn<unknown>, Index, Output>(
  held: Held<Object, { index(left: unknown, right: Index, at?: Location): Output }>,
): { index(left: Object, right: Index, at?: Location): Output } {
  return { index: (object, right, at) => held(object).index(object.data, right, at) };
}

export function objectIndexMut<Object extends Dyn<unknown>, Index, Output>(
  held: Held<Object, { indexMut(left: unknown, right: Index, at?: Location): Output }>,
): { indexMut(left: Object, right: Index, at?: Location): Output } {
  return { indexMut: (object, right, at) => held(object).indexMut(place(object), right, at) };
}
