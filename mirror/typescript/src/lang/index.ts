import type { Dyn as DynObject } from "./dyn.ts";
import type { AssertUnwindSafe as AssertUnwindSafeObject } from "./unwind.ts";
import type { Location as LocationObject } from "./location.ts";

export * as Unit from "./namespaces/unit.ts";
export * as Tuple from "./namespaces/tuple.ts";
export * as Closure from "./namespaces/closure.ts";
export * as RefRecord from "./namespaces/ref-record.ts";
export * as Dyn from "./namespaces/dyn.ts";
export * as Unsized from "./namespaces/unsized.ts";
export * as Destructor from "./namespaces/destructor.ts";
export * as Never from "./namespaces/never.ts";
export * as TypeId from "./namespaces/type-id.ts";
export * as Unwind from "./namespaces/unwind.ts";
export * as AssertUnwindSafe from "./namespaces/assert-unwind-safe.ts";
export type AssertUnwindSafeType<T> = AssertUnwindSafeObject<T>;
export * as Location from "./namespaces/location.ts";
export type LocationType = LocationObject;
export type { PanicHook, PanicHookInfo } from "./panic.ts";
export type DynBound<Value, ObjectRecord, Record> = Value extends DynObject<unknown> ? ObjectRecord : Record;

export { abortImmediatelyOnPanic, abortOnPanic, continued, continueUnwinding, LITERAL, panic, panicFormatted, panicLiteral, RustPanic, unwinding } from "./panic.ts";
export { fill, knot, unfilled } from "./knot.ts";
export { asRef, assignInPlace, assignThrough, cell, deref, derefPlace, fieldRef, indexRef, isRef, lent, lentField, mappedRef, ref, REF_BRAND } from "./ref.ts";
export type { Ref } from "./ref.ts";
export type { DynVtable, ErrorVtable } from "./dyn.ts";
export type { Glue, Remade } from "./closure.ts";
export type { Applied, TypeLambda } from "./type-lambda.ts";
export type {
	Binary,
	Clone,
	Debug,
	Default,
	Display,
	Hash,
	LowerExp,
	LowerHex,
	Octal,
	Ord,
	PartialEq,
	PartialOrd,
	UpperExp,
	UpperHex,
} from "./traits.ts";
export type { Dyn as DynType } from "./dyn.ts";
