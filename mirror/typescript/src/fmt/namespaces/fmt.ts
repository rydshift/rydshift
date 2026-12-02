// The `Fmt` namespace: exactly the functions and records generated code reaches through it.
export {
	writeStr,
	OK_UNIT,
	outcome,
} from "../fmt.ts";
export {
	arg,
	count,
	compose,
	asStr,
	CloneArguments as Clone,
	CopyArguments as Copy,
	DebugArguments as Debug,
	DisplayArguments as Display,
} from "../arguments.ts";
export {
	debugStructFieldsFinish,
	debugTupleFieldsFinish,
} from "../builders.ts";
export { format, display, render, writeString, assertFailed, text, shown } from "../text.ts";
export { defaultWriteChar, defaultWriteFmt } from "../write.ts";
export { DebugVariantName } from "../c-like-enum.ts";
