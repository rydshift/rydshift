import type { AccessError as AccessErrorObject, LocalKey as LocalKeyObject } from "./local.ts";

export * as Thread from "./namespaces/thread.ts";
export * as LocalKey from "./namespaces/local-key.ts";
export type LocalKeyType<T> = LocalKeyObject<T>;
export * as AccessError from "./namespaces/access-error.ts";
export type AccessErrorType = AccessErrorObject;
