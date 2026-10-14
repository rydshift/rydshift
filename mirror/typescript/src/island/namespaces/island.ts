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
	i128,
	u8,
	u16,
	u32,
	u64,
	u128,
	f32,
	f64,
} from "../codec.ts";
export {
	of,
	text,
	unit,
	vec,
	array,
	option,
	result,
	names,
	variant,
	finish,
	writeVariant,
	readVariant,
} from "../wire.ts";
