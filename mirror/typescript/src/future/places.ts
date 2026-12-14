// The record of `Future` for code generic over the future, which lends the place it holds it in.
import type { Location } from "../lang/location.ts";
import { type Ref, reborrowed } from "../lang/ref.ts";
import type { Poll } from "./future.ts";
import type { Context } from "./waker.ts";

/** The record of `Future` as generic code takes it: `poll`, and the glue of the output where it has one. */
export interface FutureRecord<F, T> {
	readonly poll: (future: F, context: Context, at?: Location) => Poll<T>;
	readonly Output_drop?: ((value: T) => void) | undefined;
}

/** The record of a `&mut F`, made of the record of `F`, whose `poll` takes a `&mut F` itself. */
export const future = <B, T>(inner: FutureRecord<B, T>): FutureRecord<B | Ref<B>, T> => ({
	...inner,
	poll: (borrow, context, at) => inner.poll(reborrowed(borrow), context, at),
});

/**
 * The record of a pin of a pointer `P` the program writes, made of the record of the future it
 * leads to: each poll reaches the future through the pointer's `DerefMut`.
 */
export const pinnedFuture = <P, F, T>(
	inner: FutureRecord<F, T>,
	pointer: { derefMut(value: P | Ref<P>): F },
): FutureRecord<P | Ref<P>, T> => ({
	...inner,
	poll: (pin, context, at) => inner.poll(pointer.derefMut(pin), context, at),
});
