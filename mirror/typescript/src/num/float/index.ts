import type { ParseFloatError as ParseFloatErrorObject } from "./parse.ts";

export * as F32 from "./namespaces/f32.ts";
export * as F64 from "./namespaces/f64.ts";
export * as ParseFloatError from "./namespaces/parse-float-error.ts";
export type ParseFloatErrorType = ParseFloatErrorObject;

export type { FloatNamespace } from "./types.ts";
