/** What each closure that owns captured values drops when it is dropped. */
const owned = new WeakMap<object, () => void>();

/**
 * A closure that owns the values it captured by move. The owner of the closure drops them
 * through it, once.
 */
/** `call`, which owns what `drop` drops. */
export function owning<F extends object>(call: F, drop: () => void): F {
    owned.set(call, drop);
    return call;
  }

/** Drops what a callable owns. A function, or a closure that owns nothing, has nothing. */
export function drop(call: unknown): undefined {
    if (typeof call !== "function") return undefined;
    const drop = owned.get(call);
    if (drop === undefined) return undefined;
    owned.delete(call);
    drop();
    return undefined;
  }
