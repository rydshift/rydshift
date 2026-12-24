// The `Ptr` namespace: exactly the functions and records generated code reaches through it.
export {
	adapted,
	address,
	addressNumber,
	asRef,
	asRefDeref,
	asRefValue,
	at,
	counted,
	dereferenced,
	dereferencedSized,
	dynAddrEq,
	dynAddress,
	dynAddressNumber,
	dynData,
	dynEq,
	dynFromRaw,
	dynIntoRaw,
	dynPlaced,
	eq,
	fixed,
	fromRaw,
	intoRaw,
	intoRawGeneric,
	kept,
	laidOut,
	objectPlace,
	placeAddress,
	placed,
	placedGeneric,
	placedGenericPart,
	takesEither,
	placedPart,
	placedRow,
	placeOf,
	referenced,
	storage,
	wrapping,
} from "../ptr.ts";
export {
	CountedDynPointer,
	CountedPointer,
	CountedSlicePointer,
	CountedStrPointer,
	DynHash,
	DynOrd,
	DynPartialEq,
	DynPartialOrd,
	DynPointer,
	PointerClone,
	ThinHash,
	ThinOrd,
	ThinPartialEq,
	ThinPartialOrd,
	ThinPointer,
} from "../pointer-traits.ts";
export { elementAddress, guarded, guardLent, guardPlace, mapGuardFromRef, mapGuardObjectToRef, mapGuardToRef, optionPlaced, placedValue, resultPlaced, unplacedPart } from "../payloads.ts";
export { guardedObject } from "../../cell/borrow-guards.ts";
export { arrayLent, arrayRow, boxLent, cowLent, cowSlice, cowText, countedLent, countedObject, firstPart, indexedLent, lazyLent, lazyObject, lending, lentBy, referredLent } from "../lent.ts";
export { genericPart, genericParts, keptPart, objectPart, objectParts, valuePart } from "../parts.ts";
export { StrHash, StrOrd, StrPartialEq, StrPartialOrd, StrPointer, textEq } from "../text.ts";
export { genericPlace, handedAlign, handedElement, handedField, handedSize } from "../handed.ts";
export { lentCopies, lentCopy, lentGenericCopy } from "../copies.ts";
export {
	elementsObject,
	elementsPointer,
	placedRange,
	placedSlice,
	SliceHash,
	sliceEq,
	sliceErased,
	sliceLayoutAddress,
	sliceLayoutAddressNumber,
	SliceOrd,
	SlicePartialEq,
	SlicePartialOrd,
	SlicePointer,
} from "../slices.ts";
export {
	callableEq,
	CallableHash,
	callableObject,
	callableUpcast,
	CallableOrd,
	CallablePartialEq,
	CallablePartialOrd,
	CallablePointer,
	countedCallableObject,
	CountedCallablePointer,
} from "../callables.ts";
export {
	boxedGeneric,
	boxFromRaw,
	boxPlace,
	CellClone,
	CellDefault,
	CellError,
	cellGeneric,
	danglingCell,
	danglingObject,
} from "../boxes.ts";
export { boxedCell, laidOutElement } from "../../lang/ref.ts";
export { slicedArray } from "../../lang/address.ts";
