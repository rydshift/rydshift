// The `Cell` namespace: exactly the functions and records generated code reaches through it.
export {
	newCell as new,
	get,
	set,
	replaceCell as replace,
	takeCell as take,
	intoInnerCell as intoInner,
	getMutCell as getMut,
	getMutRefCell as getMutRef,
	fromMutCell as fromMut,
	swapCell as swap,
	PartialEqCell as PartialEq,
	PartialOrdCell as PartialOrd,
	OrdCell as Ord,
	CloneCell as Clone,
	DebugCell as Debug,
	DefaultCell as Default,
} from "../cell.ts";
