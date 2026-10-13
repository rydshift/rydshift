/** The ASCII methods of `u8`: classification and case conversion of single bytes. */

const UPPER_A = 0x41;
const UPPER_Z = 0x5a;
const LOWER_A = 0x61;
const LOWER_Z = 0x7a;
const DIGIT_0 = 0x30;
const DIGIT_9 = 0x39;
/** The bit that separates an ASCII letter's cases. */
const CASE_BIT = 0x20;

export function isUppercase(byte: number): boolean {
	return byte >= UPPER_A && byte <= UPPER_Z;
}

export function isLowercase(byte: number): boolean {
	return byte >= LOWER_A && byte <= LOWER_Z;
}

export function isDigit(byte: number): boolean {
	return byte >= DIGIT_0 && byte <= DIGIT_9;
}

export function isAlphabetic(byte: number): boolean {
	return isUppercase(byte) || isLowercase(byte);
}

export function toLowercase(byte: number): number {
	return isUppercase(byte) ? byte | CASE_BIT : byte;
}

export const isAscii = (byte: number): boolean => byte < 0x80;

export const isAsciiAlphanumeric = (byte: number): boolean => isAlphabetic(byte) || isDigit(byte);

export const isAsciiOctdigit = (byte: number): boolean => byte >= DIGIT_0 && byte <= 0x37;

export const isAsciiHexdigit = (byte: number): boolean =>
		isDigit(byte) || (byte >= UPPER_A && byte <= 0x46) || (byte >= LOWER_A && byte <= 0x66);

/** `!"#$%&'()*+,-./`, `:;<=>?@`, `` [\]^_` `` and `{|}~`. */
export const isAsciiPunctuation = (byte: number): boolean =>
		(byte >= 0x21 && byte <= 0x2f) || (byte >= 0x3a && byte <= 0x40) || (byte >= 0x5b && byte <= 0x60) ||
		(byte >= 0x7b && byte <= 0x7e);

export const isAsciiGraphic = (byte: number): boolean => byte >= 0x21 && byte <= 0x7e;

/** Space, tab, line feed, form feed and carriage return, as in the WhatWG definition std uses. */
export const isAsciiWhitespace = (byte: number): boolean =>
		byte === 0x20 || byte === 0x09 || byte === 0x0a || byte === 0x0c || byte === 0x0d;

export const isAsciiControl = (byte: number): boolean => byte < 0x20 || byte === 0x7f;

export const toAsciiUppercase = (byte: number): number => isLowercase(byte) ? byte & ~CASE_BIT : byte;

export const eqIgnoreAsciiCase = (left: number, right: number): boolean => toLowercase(left) === toLowercase(right);
