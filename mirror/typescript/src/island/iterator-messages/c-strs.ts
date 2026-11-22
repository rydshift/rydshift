// The codec of `CStr::bytes` in a worker's message: the C string, its nul last, and where it
// points into it, made again pointing into a copy of it.
import { CStrBytes } from "../../ffi/bytes.ts";
import type { Iter } from "../../iter/iter.ts";
import { panic } from "../../lang/panic.ts";
import { cBytes } from "../c-strs.ts";
import type { Adapted } from "./items.ts";
import { readCount, writeCount } from "./items.ts";

/** `ffi::c_str::Bytes`: the C string it points into, then where. */
export function cStrBytes(): Adapted<number> {
	return {
		holds: (value: Iter<number>) => value instanceof CStrBytes,
		write(writer, value) {
			if (!(value instanceof CStrBytes)) return panic("rydshift: a worker's message holds as a C string's bytes an iterator of another kind");
			cBytes.encode(writer, value.text.slice());
			return writeCount(writer, value.position);
		},
		read(reader) {
			const text = cBytes.decode(reader);
			return new CStrBytes(text, readCount(reader), {});
		},
		clone: (value) => (value instanceof CStrBytes ? new CStrBytes(value.text, value.position, value.place) : undefined),
	};
}
