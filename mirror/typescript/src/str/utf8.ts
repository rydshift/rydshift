export function isAscii(value: string): boolean {
	for (let index = 0; index < value.length; index += 1) if (value.charCodeAt(index) >= 0x80) return false;
	return true;
}

export function utf8Length(value: string): number {
	return isAscii(value) ? value.length : new TextEncoder().encode(value).length;
}

/**
 * What the program measures text in: UTF-8 bytes, as Rust does, or the UTF-16 code units a
 * JavaScript string is made of (`strings = "utf16"`). Every module of a program that measures
 * in units says so first.
 */
let measure: "bytes" | "units" = "bytes";

export function measureInUtf16(): undefined {
	measure = "units";
}

/** How much of a text `character` takes, in what the program measures text in. */
export function characterLength(character: string): number {
	if (measure === "units") return character.length;
	const code = character.codePointAt(0) ?? 0;
	return code < 0x80 ? 1 : code < 0x800 ? 2 : code < 0x1_0000 ? 3 : 4;
}

/** How long `value` is, in what the program measures text in. */
export function textLength(value: string): number {
	return measure === "units" ? value.length : utf8Length(value);
}

/** Whether `index`, a UTF-16 index into `value`, falls between two characters. */
function unitBoundary(value: string, index: number): boolean {
	if (!Number.isInteger(index) || index < 0 || index > value.length) return false;
	const before = value.charCodeAt(index - 1);
	const after = value.charCodeAt(index);
	return !(before >= 0xd800 && before <= 0xdbff && after >= 0xdc00 && after <= 0xdfff);
}

/**
 * The UTF-16 index of `offset`, an offset into `value` in what the program measures text in,
 * or null where it falls inside a character or past the end.
 */
export function utf16IndexFromByte(value: string, byteIndex: number): number | null {
	if (measure === "units") return unitBoundary(value, byteIndex) ? byteIndex : null;
	if (!Number.isInteger(byteIndex) || byteIndex < 0) return null;
	if (isAscii(value)) return byteIndex <= value.length ? byteIndex : null;
	if (byteIndex === 0) return 0;
	let bytes = 0;
	let utf16Index = 0;
	for (const character of value) {
		if (bytes === byteIndex) return utf16Index;
		bytes += utf8Length(character);
		utf16Index += character.length;
		if (bytes > byteIndex) return null;
	}
	return bytes === byteIndex ? utf16Index : null;
}

/** The offset of `utf16Index` into `value`, in what the program measures text in. */
export function byteIndexFromUtf16(value: string, utf16Index: number): number {
	if (measure === "units" || isAscii(value)) return utf16Index;
	return utf8Length(value.slice(0, utf16Index));
}

export function utf8Bytes(value: string): Uint8Array { return new TextEncoder().encode(value); }
