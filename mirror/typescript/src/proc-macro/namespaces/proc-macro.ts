// The `ProcMacro` namespace: `proc_macro`'s free functions, its constructors, and the records of
// the types of which no value exists.
export { bridge, f32Suffixed, f32Unsuffixed, f64Suffixed, f64Unsuffixed, isAvailable, punctNew } from "../proc-macro.ts";
export {
	FromStrBridged as FromStr,
	UnmadeClone as Clone,
	UnmadeDebug as Debug,
	UnmadeDisplay as Display,
	UnmadeError as Error,
	UnmadePartialEq as PartialEq,
} from "../records.ts";
