import type { AssertUnwindSafe as AssertUnwindSafeObject } from "./unwind.ts";
import type { Location as LocationObject } from "./location.ts";

export * as Unit from "./namespaces/unit.ts";
export * as Tuple from "./namespaces/tuple.ts";
export * as Closure from "./namespaces/closure.ts";
export * as RefRecord from "./namespaces/ref-record.ts";
export * as Dyn from "./namespaces/dyn.ts";
export * as Destructor from "./namespaces/destructor.ts";
export * as Never from "./namespaces/never.ts";
export * as TypeId from "./namespaces/type-id.ts";
export * as Unwind from "./namespaces/unwind.ts";
export * as AssertUnwindSafe from "./namespaces/assert-unwind-safe.ts";
export type AssertUnwindSafe<T> = AssertUnwindSafeObject<T>;
export * as Location from "./namespaces/location.ts";
export type Location = LocationObject;
export type { PanicHook, PanicHookInfo } from "./panic.ts";
/**
 * A pointer to a trait object: the value and its vtable. For `&dyn Trait` and `Box<dyn Trait>`
 * the data is the concrete value; for a trait object behind runtime wrappers
 * (`Rc<RefCell<dyn Trait>>`) it is those wrappers around it. The vtable holds the principal
 * trait's methods directly and every trait's record (principal and supertraits) under the
 * trait's name, so `Debug::fmt` and `Display::fmt` of one object stay distinct.
 */
export interface Dyn<Vtable, Data = unknown> {
	readonly data: Data;
	readonly layout?: import("../slice/sort/layout.ts").SortLayout | undefined;
	readonly vtable: Vtable;
}
export type DynBound<Value, ObjectRecord, Record> = Value extends Dyn<unknown> ? ObjectRecord : Record;

export { abortImmediatelyOnPanic, abortOnPanic, continued, continueUnwinding, LITERAL, panic, panicFormatted, panicLiteral, RustPanic, unwinding } from "./panic.ts";
export { asRef, assignInPlace, assignThrough, cell, deref, fieldRef, indexRef, isRef, ref, REF_BRAND } from "./ref.ts";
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
