// The `Hasher` namespace: exactly the functions and records generated code reaches through it.
export {
	write,
	writeU8,
	writeU16,
	writeU32,
	writeU64,
	writeU128,
	writeUsize,
	writeI8,
	writeI16,
	writeI32,
	writeI64,
	writeI128,
	writeIsize,
	writeLengthPrefix,
	writeStr,
	finish,
} from "../hash.ts";
export { hashOne } from "../build.ts";
export { dynamic, dynamicHybrid, dynamicWide, of, ofHybrid, ofWide, original, record } from "../forwarding.ts";
