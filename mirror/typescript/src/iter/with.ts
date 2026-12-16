// `iter::once_with` and `iter::repeat_with`: what a closure makes, once or every time, as Rust's
// `OnceWith` and `RepeatWith` call it, each dropping the closure it holds as it is dropped.
import { debugStruct, finishNonExhaustiveDebugStruct } from "../fmt/builders.ts";
import { writeStrFormatter } from "../fmt/fmt.ts";
import { drop as dropClosure } from "../lang/closure.ts";
import { withCleanup } from "../lang/panic.ts";
import { stdAt } from "../lang/std-site.ts";
import {
  FN_ONCE_CALL_ONCE,
  ONCE_WITH_NEXT_CALLED,
  OPTION_CLONE_VALUE,
  REPEAT_WITH_CLONE,
  REPEAT_WITH_NEXT_CALLED,
  REPEAT_WITH_TRY_FOLD_CALLED,
} from "../lang/std-locations.ts";
import { at, calledAt, trackedOf } from "../lang/tracked.ts";
import type { Clone, Debug } from "../lang/traits.ts";
import type { Option } from "../option/option.ts";
import { some } from "../option/option.ts";
import { Iter, USIZE_MAX, type ControlFlow } from "./iter.ts";

/** `OnceWith`: what its closure makes, once, the closure let go of as it is called. */
export class OnceWith<T> extends Iter<T> {
  constructor(public make: (() => T) | null) {
    super();
  }

  next(): Option<T> {
    const make = this.make;
    if (make === null) return null;
    this.make = null;
    // The call consumes the closure: what its body leaves of what it owns drops as it ends. One
    // that tracks its caller is handed the line `next` calls it from, through `FnOnce`.
    const tracked = trackedOf(make);
    const call = tracked === undefined ? make : () => tracked(stdAt(ONCE_WITH_NEXT_CALLED), stdAt(FN_ONCE_CALL_ONCE));
    return some(withCleanup(call, () => dropClosure(make)));
  }

  override nextBack(): Option<T> {
    return this.next();
  }

  override sizeHint(): [number, Option<number>] {
    const left = this.make === null ? 0 : 1;
    return [left, some(left)];
  }

  override len(): number {
    return this.make === null ? 0 : 1;
  }

  override get trustedLen(): boolean {
    return true;
  }

  override drop(): undefined {
    const make = this.make;
    this.make = null;
    return dropClosure(make);
  }
}

export function onceWith<T>(make: () => T): OnceWith<T> {
  return new OnceWith(make);
}

/** `#[derive(Clone)]`: a clone of the closure it still holds, by its `Option`'s clone. */
export function cloneOnceWith<T>(make: Clone<() => T>): Clone<OnceWith<T>> {
  return {
    clone: (iterator) =>
      new OnceWith(iterator.make === null ? null : make.clone(iterator.make, stdAt(OPTION_CLONE_VALUE))),
  };
}

/** `OnceWith(Some(_))` while it holds its closure, `OnceWith(None)` once called. */
export const debugOnceWith: Debug<OnceWith<unknown>> = {
  fmt: (iterator, formatter) => writeStrFormatter(formatter, iterator.make === null ? "OnceWith(None)" : "OnceWith(Some(_))"),
};

/** `RepeatWith`: what its closure makes, each time it is asked. */
export class RepeatWith<T> extends Iter<T> {
  constructor(readonly make: () => T) {
    super();
  }

  next(): Option<T> {
    return some(calledAt(this.make, REPEAT_WITH_NEXT_CALLED));
  }

  /** As Rust's: the closure's items folded until the fold stops, which only it can. */
  override tryFold<A, B>(initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> {
    const make = at(this.make, REPEAT_WITH_TRY_FOLD_CALLED);
    let accumulated = initial;
    for (;;) {
      const flow = folder(accumulated, make());
      if (flow.tag === "Break") return flow;
      accumulated = flow[0];
    }
  }

  override sizeHint(): [number, Option<number>] {
    return [USIZE_MAX, null];
  }

  override get trustedLen(): boolean {
    return true;
  }

  override drop(): undefined {
    return dropClosure(this.make);
  }
}

export function repeatWith<T>(make: () => T): RepeatWith<T> {
  return new RepeatWith(make);
}

/** `#[derive(Clone)]`: a clone of its closure. */
export function cloneRepeatWith<T>(make: Clone<() => T>): Clone<RepeatWith<T>> {
  return { clone: (iterator) => new RepeatWith(make.clone(iterator.make, stdAt(REPEAT_WITH_CLONE))) };
}

/** `RepeatWith { .. }`. */
export const debugRepeatWith: Debug<RepeatWith<unknown>> = {
  fmt: (_iterator, formatter) => finishNonExhaustiveDebugStruct(debugStruct(formatter, "RepeatWith")),
};
