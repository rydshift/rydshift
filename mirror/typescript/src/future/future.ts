import { LITERAL, panic } from "../lang/panic.ts";
import type { Location } from "../lang/location.ts";
import { stdAt } from "../lang/std-site.ts";
import { FUTURE_POLL_AFTER_END } from "../lang/std-locations.ts";
import { deref, type Ref } from "../lang/ref.ts";
import type { Clone, Debug } from "../lang/traits.ts";
import { address } from "../lang/address.ts";
import { debugStruct, fieldDebugStruct, finishDebugStruct } from "../fmt/builders.ts";
import { pointer } from "../fmt/pointer.ts";

/** `std::task::Poll<T>`, shaped like any other Rust enum with a payload. */
export type Poll<T> = { readonly tag: "Ready"; readonly 0: T } | { readonly tag: "Pending" };

/**
 * `std::task::Waker`: what tells the executor polling a task to poll it again. One made by
 * `Waker::noop`, or by a program that drives its futures itself, does nothing.
 */
export class Waker {
	readonly wakeup: (() => void) | undefined;
	/** What stands for the waker's vtable, whose address is the vtable's. */
	readonly vtable: object;
	/** How many wakers share the closure a program's waker calls, and what drops it with the last. */
	readonly shared: { count: number; readonly release: () => void } | undefined;

	constructor(
		wakeup?: () => void,
		vtable: object = wakeup === undefined ? NOOP_VTABLE : WAKING_VTABLE,
		release?: () => void,
	) {
		this.wakeup = wakeup;
		this.vtable = vtable;
		this.shared = release === undefined ? undefined : { count: 1, release };
	}
}

const NOOP_VTABLE = {};
const NOOP_CLONE_VTABLE = {};
const WAKING_VTABLE = {};

export function noop(): Waker {
	return NOOP_WAKER;
}

export function wake(waker: Waker): undefined {
	waker.wakeup?.();
}

/** `Waker::wake`, which takes the waker: it is dropped once it has woken its task, or panicked. */
export function wakeOwned(waker: Waker): undefined {
	try {
		waker.wakeup?.();
	} finally {
		dropWaker(waker);
	}
}

/** `waker_fn`: a waker that calls `wakeup`, which `dropWakeup` drops with the last of its clones. */
export function calling<F extends () => void>(wakeup: F, dropWakeup?: (wakeup: F) => void): Waker {
	return new Waker(wakeup, WAKING_VTABLE, dropWakeup === undefined ? undefined : () => dropWakeup(wakeup));
}

/** Drops the waker, and what it calls where no other shares it. */
export function dropWaker(waker: Waker): undefined {
	const { shared } = waker;
	if (shared === undefined) return;
	shared.count -= 1;
	if (shared.count === 0) shared.release();
}

const NOOP_WAKER = new Waker();
const NOOP_CLONE = new Waker(undefined, NOOP_CLONE_VTABLE);

/**
 * A clone shares the waker's data, as Rust's does: the waker itself, which nothing changes. The
 * no-op waker's clone function returns a waker whose vtable is the library's own promoted
 * constant, another allocation than the one `Waker::noop` gives a program built as cargo builds it.
 */
export const CloneWaker: Clone<Waker> = {
	clone: (value) => {
		if (value.shared !== undefined) value.shared.count += 1;
		return value.wakeup === undefined ? NOOP_CLONE : value;
	},
};

/** Rust's `Debug`, the addresses of its data and its vtable: no data for a waker that does nothing. */
export const DebugWaker: Debug<Waker> = {
	fmt: (waker, formatter) => {
		const data = waker.wakeup === undefined ? 0n : address(waker);
		let builder = fieldDebugStruct(debugStruct(formatter, "Waker"), "data", data, DebugPointer);
		builder = fieldDebugStruct(builder, "vtable", address(waker.vtable), DebugPointer);
		return finishDebugStruct(builder);
	},
};

const DebugPointer: Debug<bigint> = { fmt: (value, formatter) => pointer(formatter, value) };

/** `std::task::Context`. */
export class Context {
	readonly waker: Waker;

	constructor(waker: Waker) {
		this.waker = waker;
	}
}

/** Rust's `Debug`, of its waker. */
export const DebugContext: Debug<Context> = {
	fmt: (context, formatter) =>
		finishDebugStruct(fieldDebugStruct(debugStruct(formatter, "Context"), "waker", context.waker, DebugWaker)),
};

export function fromWaker(waker: Waker): Context {
	return new Context(waker);
}

/** The body of an async block: a generator resumed with the poll context. */
export type Coroutine<T> = (context: Context) => Generator<undefined, T, Context>;

/** What a suspended coroutine is resumed with when its future is dropped: it unwinds from there. */
const DROPPED: unique symbol = Symbol("rydshift.future.dropped");

/**
 * What Rust's async bodies, of an `async fn`, a block or a closure alike, panic with where they
 * are polled after they gave their output, and after they panicked.
 */
const RESUMED_AFTER_COMPLETION = "`async fn` resumed after completion";
const RESUMED_AFTER_PANICKING = "`async fn` resumed after panicking";

/**
 * Where a future is: not yet polled, suspended in its coroutine, ended, after which a poll panics
 * with the message it holds and its drop drops nothing, or dropped. Every stage has every field,
 * so a poll reads one shape of them.
 */
export type Stage<T> =
	| { readonly kind: "unstarted"; readonly running: undefined; readonly message: undefined }
	| { readonly kind: "suspended"; readonly running: Generator<undefined, T, Context>; readonly message: undefined }
	| { readonly kind: "ended"; readonly running: undefined; readonly message: string }
	| { readonly kind: "dropped"; readonly running: undefined; readonly message: undefined };

const UNSTARTED: Stage<never> = { kind: "unstarted", running: undefined, message: undefined };
const DROPPED_STAGE: Stage<never> = { kind: "dropped", running: undefined, message: undefined };

/** The stage a future ends in, after which a poll panics with `message`. */
function endedWith(message: string): Stage<never> {
	return { kind: "ended", running: undefined, message };
}

/** The stages every future ends in, but one whose poll after completion says something else. */
const ENDED_COMPLETED = endedWith(RESUMED_AFTER_COMPLETION);
const ENDED_PANICKING = endedWith(RESUMED_AFTER_PANICKING);

/** `Poll::Pending`, which holds nothing, so every poll that is pending gives the one value. */
const PENDING: Poll<never> = { tag: "Pending" };

/** A Rust future: lazy until polled, stepping its coroutine once per `poll`. */
export class Future<T> {
	body: Coroutine<T>;
	dropUnstarted: (() => void) | undefined;
	/** What a poll after the future was ready panics with. */
	readonly afterCompletion: string;
	stage: Stage<T> = UNSTARTED;

	constructor(body: Coroutine<T>, dropUnstarted: (() => void) | undefined, afterCompletion = RESUMED_AFTER_COMPLETION) {
		this.body = body;
		this.dropUnstarted = dropUnstarted;
		this.afterCompletion = afterCompletion;
	}
}

/**
 * A future that runs `body`. A body that took values by move drops them itself once it
 * runs; `dropUnstarted` drops them for a future that is dropped before its first poll.
 */
export function fromCoroutine<T>(body: Coroutine<T>, dropUnstarted?: () => void): Future<T> {
	return new Future(body, dropUnstarted);
}

/**
 * Gives `future` what `drop` drops, once its body ends, however it ends, or after what it took
 * where it is dropped before then. Says whether the future is not yet polled, as one that is
 * takes nothing more.
 */
export function holdUnpolled<T>(future: Future<T>, drop: () => void): boolean {
	if (future.stage.kind !== "unstarted") return false;
	const { body, dropUnstarted } = future;
	future.body = function* (context: Context): Generator<undefined, T, Context> {
		try {
			return yield* body(context);
		} finally {
			drop();
		}
	};
	future.dropUnstarted = () => {
		try {
			dropUnstarted?.();
		} finally {
			drop();
		}
	};
	return true;
}

/** `future::ready`: ready with `value` when first polled, which a later poll panics at. */
export function ready<T>(value: T, dropValue?: (value: T) => void): Future<T> {
	return new Future(
		(): Generator<undefined, T, Context> => {
			const immediate: Generator<undefined, T, Context> = {
				next: () => ({ done: true, value }),
				return: (returned) => ({ done: true, value: returned }),
				throw: (thrown) => {
					throw thrown;
				},
				[Symbol.iterator]: () => immediate,
			};
			return immediate;
		},
		dropValue === undefined ? undefined : () => dropValue(value),
		"`Ready` polled after completion",
	);
}

/** `Future::poll`, called at `at`, which a `#[track_caller]` body reports. */
export function poll<T>(future: Future<T>, context: Context, at?: Location): Poll<T> {
	return stepFuture(future, context, at);
}

/**
 * What a host makes of what a function returned: a future is polled with a waker that does
 * nothing until it is ready, as a program that blocks on it would; anything else is itself.
 */
export function drive(value: unknown): unknown {
	if (!(value instanceof Future)) return value;
	const context = new Context(NOOP_WAKER);
	while (true) {
		const polled = stepFuture(value, context);
		if (polled.tag === "Ready") return polled[0];
	}
}

/** The `Future` record, for generic code bounded by `F: Future`, which pins through a `Ref`. */
export const FutureFuture: {
	poll<T>(future: Future<T> | Ref<Future<T>>, context: Context, at?: Location): Poll<T>;
} = {
	poll<T>(future: Future<T> | Ref<Future<T>>, context: Context, at?: Location): Poll<T> {
		return poll(deref(future), context, at);
	},
};

/**
 * Drops the future. One that has ended holds nothing. One that never started drops what
 * it took. One that is suspended unwinds from where it stopped, which drops what was alive
 * there.
 */
export function drop<T>(self: Future<T>): undefined {
	const stage = self.stage;
	self.stage = DROPPED_STAGE;
	switch (stage.kind) {
		case "ended":
		case "dropped":
			return;
		case "unstarted":
			self.dropUnstarted?.();
			return;
		case "suspended":
			try {
				stage.running.throw(DROPPED);
			} catch (error) {
				if (error !== DROPPED) throw error;
			}
			return;
	}
}

/**
 * `Future::poll`: the coroutine stepped to where it next suspends, or to its end. A coroutine
 * that panicked has unwound and is poisoned, as Rust's is: a poll after it panics. Only an
 * async body's coroutine can panic, as `ready`'s gives its value.
 */
export function stepFuture<T>(self: Future<T>, context: Context, at?: Location): Poll<T> {
	const stage = self.stage;
	switch (stage.kind) {
		case "ended":
			return panic(stage.message, LITERAL, "report", stdAt(FUTURE_POLL_AFTER_END));
		case "dropped":
			return panic("internal error: a future polled after it was dropped");
		case "unstarted":
		case "suspended":
			break;
	}
	let step: IteratorResult<undefined, T>;
	const outer = resumedAt;
	resumedAt = at;
	try {
		step = stage.kind === "unstarted" ? start(self, context) : stage.running.next(context);
	} catch (error) {
		resumedAt = outer;
		// A body that panicked has unwound: nothing of it is left to drop.
		self.stage = ENDED_PANICKING;
		throw error;
	}
	resumedAt = outer;
	if (step.done === true) {
		self.stage = self.afterCompletion === RESUMED_AFTER_COMPLETION
			? ENDED_COMPLETED
			: endedWith(self.afterCompletion);
		return { tag: "Ready", 0: step.value };
	}
	return PENDING;
}

/** Where the poll that is resuming a body was called, which a `#[track_caller]` body reports. */
let resumedAt: Location | undefined;

/**
 * The caller's location of a `#[track_caller]` async body: where the poll resuming it was
 * called. The platform's executors stand for no Rust code and hand none.
 */
export function caller(): Location {
	if (resumedAt === undefined) {
		throw new Error("rydshift: a `#[track_caller]` async body was polled by the platform, which hands no caller location");
	}
	return resumedAt;
}

export function start<T>(self: Future<T>, context: Context): IteratorResult<undefined, T> {
	const running = self.body(context);
	self.stage = { kind: "suspended", running, message: undefined };
	return running.next(context);
}
