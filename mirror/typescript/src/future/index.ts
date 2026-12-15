import type { ContextBuilder as ContextBuilderObject } from "./context-builder.ts";
import type { Future as FutureObject, Poll as PollObject } from "./future.ts";
import type {
	Context as ContextObject,
	RawWaker as RawWakerObject,
	RawWakerVTable as RawWakerVTableObject,
	Wake as WakeObject,
	Waker as WakerObject,
} from "./waker.ts";

export * as Future from "./namespaces/future.ts";
export type FutureType<T> = FutureObject<T>;
export * as Waker from "./namespaces/waker.ts";
export type WakerType = WakerObject;
export type Wake<T> = WakeObject<T>;
export * as RawWaker from "./namespaces/raw-waker.ts";
export type RawWakerType = RawWakerObject;
export * as RawWakerVTable from "./namespaces/raw-waker-vtable.ts";
export type RawWakerVTableType = RawWakerVTableObject;
export * as Context from "./namespaces/context.ts";
export type ContextType = ContextObject;
export * as ContextBuilder from "./namespaces/context-builder.ts";
export type ContextBuilderType = ContextBuilderObject;
export * as LocalWaker from "./namespaces/local-waker.ts";

export * as Poll from "./namespaces/poll.ts";
export type PollType<T> = PollObject<T>;

export type { Coroutine } from "./future.ts";
