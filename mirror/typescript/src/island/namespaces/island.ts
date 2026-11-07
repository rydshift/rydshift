// The `Island` namespace: exactly the functions generated code reaches through it.
export {
	load,
	claim,
	call,
	begin,
	send,
	sendChanging,
} from "../island.ts";
export { handle, release } from "../handle.ts";
export { fmtError, formatted, formatter } from "../format.ts";
export {
	bool,
	char,
	i8,
	i16,
	i32,
	i64,
	i64Number,
	i128,
	i128Number,
	u8,
	u16,
	u32,
	u64,
	u64Number,
	u128,
	u128Number,
	f32,
	f64,
} from "../codec.ts";
export {
	of,
	text,
	string,
	rustString,
	unit,
	vec,
	ownedVec,
	array,
	option,
	result,
	names,
	variant,
	finish,
	writeVariant,
	readVariant,
} from "../wire.ts";
