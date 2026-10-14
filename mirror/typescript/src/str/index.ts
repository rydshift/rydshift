import type { FromUtf8Error as FromUtf8ErrorObject, Utf8Error as Utf8ErrorObject } from "./utf8-error.ts";

export * as Str from "./namespaces/str.ts";
export * as Utf8Error from "./namespaces/utf8-error.ts";
export type Utf8Error = Utf8ErrorObject;
export * as FromUtf8Error from "./namespaces/from-utf8-error.ts";
export type FromUtf8Error = FromUtf8ErrorObject;

export type { StrPattern } from "./str.ts";
export { byteIndexFromUtf16, isAscii, utf16IndexFromByte, utf8Bytes, utf8Length } from "./utf8.ts";
