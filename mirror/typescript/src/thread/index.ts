import type { LocalKey as LocalKeyObject } from "./local.ts";

export * as Thread from "./namespaces/thread.ts";
export * as LocalKey from "./namespaces/local-key.ts";
export type LocalKey<T> = LocalKeyObject<T>;
