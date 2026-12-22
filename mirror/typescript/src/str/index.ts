import type { FromUtf8Error as FromUtf8ErrorObject, Utf8Error as Utf8ErrorObject } from "./utf8-error.ts";
import type { DecodeUtf16Error as DecodeUtf16ErrorObject } from "./utf16.ts";
import type { Utf8Chunk as Utf8ChunkObject } from "./lossy.ts";

export * as Str from "./namespaces/str.ts";
export * as Utf8Error from "./namespaces/utf8-error.ts";
export type Utf8ErrorType = Utf8ErrorObject;
export * as FromUtf8Error from "./namespaces/from-utf8-error.ts";
export type FromUtf8ErrorType = FromUtf8ErrorObject;
export * as DecodeUtf16Error from "./namespaces/decode-utf16-error.ts";
export type DecodeUtf16ErrorType = DecodeUtf16ErrorObject;
export * as Utf8Chunk from "./namespaces/utf8-chunk.ts";
export type Utf8ChunkType = Utf8ChunkObject;

export type { StrPattern } from "./str.ts";
export type { DecodeUtf16, EncodeUtf16 } from "./utf16.ts";
export type { Utf8Chunks } from "./lossy.ts";
export type { PlacedIndices, PlacedPieces } from "./placed-pieces.ts";
export { measureInUtf16 } from "./utf8.ts";
