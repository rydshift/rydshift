import type {
	Context as ContextObject,
	Future as FutureObject,
	Poll as PollObject,
	Waker as WakerObject,
} from "./future.ts";

export * as Future from "./namespaces/future.ts";
export type FutureType<T> = FutureObject<T>;
export * as Waker from "./namespaces/waker.ts";
export type WakerType = WakerObject;
export * as Context from "./namespaces/context.ts";
export type ContextType = ContextObject;

export * as Poll from "./namespaces/poll.ts";
export type PollType<T> = PollObject<T>;

export type { Coroutine } from "./future.ts";
