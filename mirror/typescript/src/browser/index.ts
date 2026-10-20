// What a program that calls into the platform reaches: `Browser`, the platform's global object
// as `host`, and the platform's types as `Host`. Not a family of `std`.
import type { PromiseFuture as PromiseFutureObject } from "./promise.ts";

export * as Browser from "./namespaces/browser.ts";
export { host } from "./host.js";
export type * as Host from "./globals.ts";
export type { HostFunction } from "./globals.ts";
export type PromiseFuture<T> = PromiseFutureObject<T>;
export type { SpawnedWorker, WorkerScope } from "./worker.ts";
