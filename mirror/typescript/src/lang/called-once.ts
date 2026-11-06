// A closure a method takes by value and calls once, as a `FnOnce`: what it owns is dropped as the
// call ends, however it ends.
import { drop, owns } from "./closure.ts";
import { withCleanup } from "./panic.ts";

/** `call` called once, what it owns dropped as the call ends, as the closure's body drops what it took. */
export function calledOnce<A extends unknown[], R>(call: (...args: A) => R, ...args: A): R {
  if (!owns(call)) return call(...args);
  return withCleanup(() => call(...args), () => drop(call));
}
