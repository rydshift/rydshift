import type {
	Context as ContextObject,
	Future as FutureObject,
	Poll as PollObject,
	Waker as WakerObject,
} from "./future.ts";

export * as Future from "./namespaces/future.ts";
export type Future<T> = FutureObject<T>;
export * as Waker from "./namespaces/waker.ts";
export type Waker = WakerObject;
export * as Context from "./namespaces/context.ts";
export type Context = ContextObject;

export * as Poll from "./namespaces/poll.ts";
export type Poll<T> = PollObject<T>;

export type { Coroutine } from "./future.ts";
