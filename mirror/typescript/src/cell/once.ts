// The cells written once and the lazy cells: `OnceCell` and `OnceLock`, set by a value or by a
// closure the first time one is asked of them, and `LazyCell` and `LazyLock`, which run the
// closure they are made with the first time their value is read. The runtime has one thread, so a
// `Lock` is its `Cell` but for what initializing it from within its own closure does: Rust's
// `Once` waits for the initialization it is inside of, which never ends.
import { type Formatter, writeStrFormatter } from "../fmt/fmt.ts";
import { debugTuple, fieldDebugTuple, finishDebugTuple } from "../fmt/builders.ts";
import { viewedOrigin } from "../lang/address.ts";
import type { Glue } from "../lang/closure.ts";
import { LITERAL, panic, unwinding } from "../lang/panic.ts";
import type { Ref } from "../lang/ref.ts";
import { stdAt } from "../lang/std-site.ts";
import { trackedOf } from "../lang/tracked.ts";
import { waitForever } from "../lang/wait-forever.ts";
import {
	FN_ONCE_CALL_ONCE,
	LAZY_CELL_FORCE_CALLED,
	LAZY_CELL_FORCE_MUT_CALLED,
	LAZY_CELL_POISONED,
	LAZY_LOCK_FORCE_CALLED,
	LAZY_LOCK_FORCE_MUT_CALLED,
	LAZY_LOCK_POISONED,
	ONCE_CELL_CLONE_VALUE,
	ONCE_CELL_REENTRANT_INIT,
	ONCE_LOCK_CLONE_VALUE,
	REF_EQ_VALUE,
} from "../lang/std-locations.ts";
import type { Clone, Debug, Default, PartialEq } from "../lang/traits.ts";
import type { Option } from "../option/option.ts";
import { some } from "../option/option.ts";
import type { Result } from "../result/result.ts";
import { err, ok } from "../result/result.ts";

/** What a once cell holds: nothing yet, or its value. */
type Slot<T> = { readonly full: false } | { readonly full: true; value: T };

const EMPTY: Slot<never> = { full: false };

/** Whether a cell is a `Cell`, of one thread, or a `Lock`, of any. */
export type Kind = "cell" | "lock";

/** A once cell whose value is in an island, which sets it only where it holds none. */
export interface OnceLink<T> {
  set(value: T): boolean;
}

/** `OnceCell<T>` and `OnceLock<T>`. */
export class OnceCell<T> {
  declare link?: OnceLink<T> | undefined;

  constructor(public slot: Slot<T>, readonly kind: Kind) {}
}

/** The place of a once cell's value, which it holds: what its `&mut` is. */
/** The cell's slot as it is now, which a call may have filled since it was last read. */
function slotOf<T>(cell: OnceCell<T>): Slot<T> {
  return cell.slot;
}

function slotRef<T>(cell: OnceCell<T>, slot: { full: true; value: T }): Ref<T> {
  return {
    get v(): T {
      return slot.value;
    },
    set v(value: T) {
      slot.value = value;
      cell.slot = slot;
    },
  };
}

/** Waits for the initialization it is inside of, as Rust's `Once` does: it never ends. */
/** The once cells whose closures are running. */
const initializing = new WeakSet<object>();

export function newOnce<T>(kind: Kind): OnceCell<T> {
  return new OnceCell<T>(EMPTY, kind);
}

/** `From<T>`: a cell that holds `value`. */
export function fromOnce<T>(value: T, kind: Kind): OnceCell<T> {
  return new OnceCell<T>({ full: true, value }, kind);
}

export function get<T>(cell: OnceCell<T>): Option<T> {
  return cell.slot.full ? some(cell.slot.value) : null;
}

/** `get_mut` of a value that is an object, which its `&mut` is. */
export function getMut<T>(cell: OnceCell<T>): Option<T> {
  return get(cell);
}

/** `get_mut` of a value held by a reference object: the place of the cell's value. */
export function getMutRef<T>(cell: OnceCell<T>): Option<Ref<T>> {
  const slot = cell.slot;
  return slot.full ? some(slotRef(cell, slot)) : null;
}

/** `set`: the value stored where the cell is empty, and given back where it is not. */
export function set<T>(cell: OnceCell<T>, value: T): Result<undefined, T> {
  if (cell.slot.full) return err(value);
  if (cell.link !== undefined) return cell.link.set(value) ? ok(undefined) : err(value);
  cell.slot = { full: true, value };
  return ok(undefined);
}

/**
 * The value, made by `make` where the cell is empty. A `OnceCell` initialized from within
 * `make` panics, dropping what `make` gave; a `OnceLock` waits for itself. Where the cell holds
 * a value, `make` is dropped uncalled.
 */
function initialized<T>(
  cell: OnceCell<T>,
  make: () => T,
  dropValue: Glue<T> | undefined,
  dropMake: Glue<() => T> | undefined,
): { full: true; value: T } {
  const held = cell.slot;
  if (held.full) {
    if (dropMake !== undefined) dropMake(make);
    return held;
  }
  // A `OnceLock` initialized from within its own closure waits for that closure to end.
  // A view of a cell, as generic code is handed, initializes the cell it views.
  const initialized = viewedOrigin(cell);
  if (cell.kind === "lock" && initializing.has(initialized)) waitForever();
  initializing.add(initialized);
  let value: T;
  try {
    value = make();
  } finally {
    initializing.delete(initialized);
  }
  if (cell.slot.full) {
    if (cell.kind === "lock") waitForever();
    try {
      panic("reentrant init", LITERAL, "report", stdAt(ONCE_CELL_REENTRANT_INIT));
    } catch (thrown) {
      unwinding(thrown, () => {
        if (dropValue !== undefined) dropValue(value);
      });
      throw thrown;
    }
  }
  const link = cell.link;
  if (link !== undefined) {
    // A thread of the island's may have set it since, whose value it holds then.
    if (!link.set(value) && dropValue !== undefined) dropValue(value);
    const held = slotOf(cell);
    if (held.full) return held;
  }
  const slot: { full: true; value: T } = { full: true, value };
  cell.slot = slot;
  return slot;
}

export function getOrInit<T>(
  cell: OnceCell<T>,
  make: () => T,
  dropValue?: Glue<T>,
  dropMake?: Glue<() => T>,
): T {
  return initialized(cell, make, dropValue, dropMake).value;
}

/** `get_mut_or_init` of a value held by a reference object: the place of the value. */
export function getMutOrInitRef<T>(
  cell: OnceCell<T>,
  make: () => T,
  dropValue?: Glue<T>,
  dropMake?: Glue<() => T>,
): Ref<T> {
  return slotRef(cell, initialized(cell, make, dropValue, dropMake));
}

export function take<T>(cell: OnceCell<T>): Option<T> {
  const held = cell.slot;
  cell.slot = EMPTY;
  return held.full ? some(held.value) : null;
}

export function intoInner<T>(cell: OnceCell<T>): Option<T> {
  return get(cell);
}

/** `impl<T: PartialEq>`: their `get`s compared, as options of the values. */
export function PartialEqOnce<T>(inner: PartialEq<T>): PartialEq<OnceCell<T>> {
  return {
    eq: (left, right) => {
      if (!left.slot.full || !right.slot.full) return left.slot.full === right.slot.full;
      return inner.eq(left.slot.value, right.slot.value, stdAt(REF_EQ_VALUE));
    },
  };
}

/** `Clone`: a cell that holds a clone of the value, where it holds one. */
export function CloneOnce<T>(inner: Clone<T>): Clone<OnceCell<T>> {
  return {
    clone: (cell) => {
      if (!cell.slot.full) return newOnce(cell.kind);
      const site = cell.kind === "cell"
        ? stdAt(ONCE_CELL_CLONE_VALUE)
        : stdAt(ONCE_LOCK_CLONE_VALUE);
      return fromOnce(inner.clone(cell.slot.value, site), cell.kind);
    },
  };
}

export function DefaultOnceCell<T>(): Default<OnceCell<T>> {
  return { default: () => newOnce("cell") };
}

export function DefaultOnceLock<T>(): Default<OnceCell<T>> {
  return { default: () => newOnce("lock") };
}

export function newOnceCell<T>(): OnceCell<T> {
  return newOnce("cell");
}

export function newOnceLock<T>(): OnceCell<T> {
  return newOnce("lock");
}

export function fromOnceCell<T>(value: T): OnceCell<T> {
  return fromOnce(value, "cell");
}

export function fromOnceLock<T>(value: T): OnceCell<T> {
  return fromOnce(value, "lock");
}

/** `OnceCell(value)`, or `OnceCell(<uninit>)` where it holds none; a lock's says `OnceLock`. */
export function DebugOnce<T>(inner: Debug<T>): Debug<OnceCell<T>> {
  return {
    fmt: (cell, formatter: Formatter) =>
      unfilled(formatter, cell.kind === "cell" ? "OnceCell" : "OnceLock", cell.slot, inner),
  };
}

/** A cell's tuple, of its value or of `<uninit>`, which is written as it is. */
function unfilled<T>(formatter: Formatter, name: string, slot: Slot<T>, inner: Debug<T>) {
  const tuple = debugTuple(formatter, name);
  if (slot.full) fieldDebugTuple(tuple, slot.value, inner);
  else fieldDebugTuple(tuple, undefined, UNINIT);
  return finishDebugTuple(tuple);
}

const UNINIT: Debug<undefined> = {
  fmt: (_value, formatter) => writeStrFormatter(formatter, "<uninit>"),
};

/** What a lazy cell holds: the closure it has not run, its value, or neither, once the
 * closure it ran panicked, or while it runs. */
type State<T> =
  | { readonly tag: "uninit"; readonly make: () => T }
  | { readonly tag: "init"; value: T }
  | { readonly tag: "poisoned" };

const POISONED: State<never> = { tag: "poisoned" };

/** `LazyCell<T, F>` and `LazyLock<T, F>`. */
export class LazyCell<T> {
  constructor(public state: State<T>, readonly kind: Kind) {}
}

export function lazyNew<T>(make: () => T, kind: Kind): LazyCell<T> {
  return new LazyCell<T>({ tag: "uninit", make }, kind);
}

function poisoned(kind: Kind): never {
  if (kind === "cell") {
    panic(
      "LazyCell instance has previously been poisoned",
      LITERAL,
      "report",
      stdAt(LAZY_CELL_POISONED),
    );
  }
  panic(
    "LazyLock instance has previously been poisoned",
    LITERAL,
    "report",
    stdAt(LAZY_LOCK_POISONED),
  );
}

/** The state of a forced cell: its value, made where it was not, which poisons it while the
 * closure runs and where the closure panics. A closure that tracks its caller is handed the line
 * of the force, by a shared borrow or by a `mutable` one, that calls it. */
function forced<T>(lazy: LazyCell<T>, mutable: boolean): { tag: "init"; value: T } {
  const state = lazy.state;
  if (state.tag === "init") return state;
  if (state.tag === "poisoned") {
    // A `LazyLock` forced from within its own closure waits for itself.
    if (lazy.kind === "lock" && running.has(viewedOrigin(lazy))) waitForever();
    poisoned(lazy.kind);
  }
  lazy.state = POISONED;
  // A view of a cell, as generic code is handed, forces the cell it views.
  const forcing = viewedOrigin(lazy);
  running.add(forcing);
  let value: T;
  try {
    const tracked = trackedOf(state.make);
    value = tracked === undefined ? state.make() : tracked(stdAt(forceSite(lazy.kind, mutable)), stdAt(FN_ONCE_CALL_ONCE));
  } finally {
    running.delete(forcing);
  }
  const made: { tag: "init"; value: T } = { tag: "init", value };
  lazy.state = made;
  return made;
}

function forceSite(kind: Kind, mutable: boolean) {
  if (kind === "cell") return mutable ? LAZY_CELL_FORCE_MUT_CALLED : LAZY_CELL_FORCE_CALLED;
  return mutable ? LAZY_LOCK_FORCE_MUT_CALLED : LAZY_LOCK_FORCE_CALLED;
}

/** The lazy cells whose closures are running. */
const running = new WeakSet<object>();

/** `force` and `Deref`. */
export function force<T>(lazy: LazyCell<T>): T {
  return forced(lazy, false).value;
}

/** `force_mut` and `DerefMut` of a value the runtime holds as an object. */
export function forceMut<T>(lazy: LazyCell<T>): T {
  return forced(lazy, true).value;
}

/** `force_mut` and `DerefMut` of a value held by a reference object: the place of the value. */
export function forceMutRef<T>(lazy: LazyCell<T>): Ref<T> {
  const state = forced(lazy, true);
  return {
    get v(): T {
      return state.value;
    },
    set v(value: T) {
      state.value = value;
    },
  };
}

export function lazyGet<T>(lazy: LazyCell<T>): Option<T> {
  return lazy.state.tag === "init" ? some(lazy.state.value) : null;
}

/** `LazyCell::get_mut` of a value held by a reference object. */
export function lazyGetMutRef<T>(lazy: LazyCell<T>): Option<Ref<T>> {
  const state = lazy.state;
  if (state.tag !== "init") return null;
  return some({
    get v(): T {
      return state.value;
    },
    set v(value: T) {
      state.value = value;
    },
  });
}

/** `into_inner`: the value, or the closure it has not run; a poisoned cell panics. */
export function lazyIntoInner<T>(lazy: LazyCell<T>): Result<T, () => T> {
  const state = lazy.state;
  if (state.tag === "init") return ok(state.value);
  if (state.tag === "uninit") return err(state.make);
  return poisoned(lazy.kind);
}

/** `LazyCell(value)`, or `LazyCell(<uninit>)` where it holds none. */
export function DebugLazy<T>(inner: Debug<T>): Debug<LazyCell<T>> {
  return {
    fmt: (lazy, formatter: Formatter) => {
      const slot: Slot<T> = lazy.state.tag === "init" ? { full: true, value: lazy.state.value } : EMPTY;
      return unfilled(formatter, lazy.kind === "cell" ? "LazyCell" : "LazyLock", slot, inner);
    },
  };
}

/** `impl<T: Default> Default for LazyCell<T>`: made by `T::default`. */
export function DefaultLazyCell<T>(inner: Default<T>): Default<LazyCell<T>> {
  return { default: () => lazyNew(() => inner.default(), "cell") };
}

export function DefaultLazyLock<T>(inner: Default<T>): Default<LazyCell<T>> {
  return { default: () => lazyNew(() => inner.default(), "lock") };
}

export function lazyNewCell<T>(make: () => T): LazyCell<T> {
  return lazyNew(make, "cell");
}

export function lazyNewLock<T>(make: () => T): LazyCell<T> {
  return lazyNew(make, "lock");
}

/** The drop of a lazy cell: its value, or the closure it has not run. */
export function dropLazy<T>(lazy: LazyCell<T>, dropValue?: Glue<T>, dropMake?: Glue<() => T>): undefined {
  const state = lazy.state;
  if (state.tag === "init" && dropValue !== undefined) dropValue(state.value);
  if (state.tag === "uninit" && dropMake !== undefined) dropMake(state.make);
  return undefined;
}

/** The drop of a once cell: its value, where it holds one. */
export function dropOnce<T>(cell: OnceCell<T>, dropValue: Glue<T>): undefined {
  if (cell.slot.full) dropValue(cell.slot.value);
  return undefined;
}

