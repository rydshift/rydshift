// `CStr::bytes`: the bytes of a C string before its nul, stepped by a pointer into them that stops
// at the nul, and the records of its derived `Clone` and `Debug`.

import { debugStruct, fieldDebugStruct, finishDebugStruct } from "../fmt/builders.ts";
import { type FmtResult, type Formatter, writeStrFormatter } from "../fmt/fmt.ts";
import { pointer } from "../fmt/pointer.ts";
import { Iter } from "../iter/iter.ts";
import { address } from "../lang/address.ts";
import type { Clone, Debug } from "../lang/traits.ts";
import type { Option } from "../option/option.ts";

/** `ffi::c_str::Bytes`: the C string, with its nul, and where it points into it. What it was made
 * of stands for the C string's place, whose address its `Debug` writes. */
export class CStrBytes extends Iter<number> {
	constructor(
		readonly text: readonly number[],
		public position: number,
		readonly place: object,
	) {
		super();
	}

	/** The byte it points at, which is the nul where it has none left. */
	private pointed(): number {
		return this.text[this.position] ?? 0;
	}

	next(): Option<number> {
		const byte = this.pointed();
		if (byte === 0) return null;
		this.position += 1;
		return byte;
	}

	override sizeHint(): [number, Option<number>] {
		return this.pointed() === 0 ? [0, 0] : [1, null];
	}

	/** `strlen` from where it points. */
	override count(): number {
		const end = this.text.indexOf(0, this.position);
		return (end === -1 ? this.text.length : end) - this.position;
	}
}

/** `CStr::bytes`. */
export function bytes(text: readonly number[]): CStrBytes {
	return new CStrBytes(text, 0, {});
}

/** The derive's: the same pointer into the same C string. */
export function cloneBytes(): Clone<CStrBytes> {
	return { clone: (stepped) => new CStrBytes(stepped.text, stepped.position, stepped.place) };
}

/** The derive's, of its pointer, as `fmt::Pointer` writes it, and of its marker, which names the
 * slice of the target's `c_char` it points into. */
function debugBytes(marked: string): Debug<CStrBytes> {
	const marker: Debug<undefined> = { fmt: (_value, formatter) => writeStrFormatter(formatter, `PhantomData<${marked}>`) };
	const pointed: Debug<bigint> = { fmt: (at, formatter): FmtResult => pointer(formatter, at) };
	return {
		fmt: (stepped, formatter: Formatter) => {
			const at = address(stepped.place) + BigInt(stepped.position);
			return finishDebugStruct(fieldDebugStruct(fieldDebugStruct(debugStruct(formatter, "Bytes"), "ptr", at, pointed), "phantom", undefined, marker));
		},
	};
}

/** Where `c_char` is `i8`, and where it is `u8`. */
export const DebugCStrBytes: Debug<CStrBytes> = debugBytes("&[i8]");
export const DebugCStrBytesUnsigned: Debug<CStrBytes> = debugBytes("&[u8]");
