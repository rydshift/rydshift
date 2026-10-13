export function isAscii(value: string): boolean {
	for (let index = 0; index < value.length; index += 1) if (value.charCodeAt(index) >= 0x80) return false;
	return true;
}

export function utf8Length(value: string): number {
	return isAscii(value) ? value.length : new TextEncoder().encode(value).length;
}

export function utf16IndexFromByte(value: string, byteIndex: number): number | null {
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

export function byteIndexFromUtf16(value: string, utf16Index: number): number {
	if (isAscii(value)) return utf16Index;
	return utf8Length(value.slice(0, utf16Index));
}

export function utf8Bytes(value: string): Uint8Array { return new TextEncoder().encode(value); }
