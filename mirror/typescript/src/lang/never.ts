// `!`, the type of what has no value, `Infallible` among them. Its records are never called.
import type { Clone, Debug, Display, Hash, Ord, PartialEq, PartialOrd } from "./traits.ts";

export const DebugNever: Debug<never> = { fmt: (value) => value };
export const DisplayNever: Display<never> = { fmt: (value) => value };
export const CloneNever: Clone<never> = { clone: (value) => value };
export const PartialEqNever: PartialEq<never> = { eq: (value) => value };
export const PartialOrdNever: PartialOrd<never> = { partialCmp: (value) => value };
export const OrdNever: Ord<never> = { cmp: (value) => value };
export const HashNever: Hash<never> = { hash: (value) => value };

/**
 * What stands for a value of `!` where code would take one: what made it diverged, so nothing reaches here. Typed
 * `never`, it fits whatever takes the value.
 */
export function unreachable(): never {
  throw new Error("rydshift: a value of `!` was reached");
}
