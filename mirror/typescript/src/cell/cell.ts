import { type Formatter, placeholder, pad } from "../fmt/fmt.ts";
import { debugStruct as debugStructFormatter, fieldDebugStruct, finishDebugStruct } from "../fmt/builders.ts";
import { forwardPartialOrd } from "../cmp/cmp.ts";
import { err, ok } from "../result/result.ts";
import type { Result } from "../result/result.ts";
import type { Ordering } from "../cmp/cmp.ts";
import { assignThrough, deref, ref, REF_BRAND, type Ref } from "../lang/ref.ts";
import { LITERAL, panic } from "../lang/panic.ts";
import type { Location } from "../lang/location.ts";
import { stdAt } from "../lang/std-site.ts";
import {
  CELL_EQ_VALUE,
  CLONE_FROM_CLONE,
  REF_CELL_SWAP_OTHER,
  REF_CELL_SWAP_SELF,
  REF_CELL_TAKE,
} from "../lang/std-locations.ts";
import type { Glue } from "../lang/closure.ts";
import type { SliceMut } from "../vec/slice-mut.ts";
import { replaceThrough } from "../mem/mem.ts";
import {
  type BorrowOwner,
  BorrowRef,
  BorrowRefMut,
  dropBorrowRef,
  dropBorrowRefMut,
  rootBorrowRef,
  rootBorrowRefMut,
} from "./borrow-guards.ts";
import type {
  Clone,
  Debug,
  Default,
  Display,
  Ord,
  PartialEq,
  PartialOrd,
} from "../lang/traits.ts";

export class Cell<T> {
  constructor(public value: T) {}

  /** Puts `value` in the cell and gives what it held, as a value of its own. */
  replaced(value: T): T {
    const previous = this.value;
    this.value = value;
    return previous;
  }
}

export function newCell<T>(value: T): Cell<T> {
  return new Cell(value);
}

export function get<T>(source: Cell<T>): T {
  return source.value;
}

export function set<T>(source: Cell<T>, value: T, drop?: Glue<T>): undefined {
  const previous = source.replaced(value);
  if (drop !== undefined) drop(previous);
}

export function replaceCell<T>(source: Cell<T>, value: T): T {
  return source.replaced(value);
}

export function takeCell<T>(source: Cell<T>, defaultRecord: Default<T>): T {
  return replaceCell(source, defaultRecord.default());
}

/** `Cell::get_mut` of a value that is an object, which its `&mut` is. */
/** `Cell::get_mut`, of the cell or of the place that holds it, which a `&mut` of one is. */
export function getMutCell<T>(place: Cell<T> | Ref<Cell<T>>): T {
  return deref(place).value;
}

/** `Cell::get_mut` of a value held by a reference object: the place of the cell's value. */
export function getMutRefCell<T>(place: Cell<T> | Ref<Cell<T>>): Ref<T> {
  const source = deref(place);
  return {
    get v(): T {
      return source.value;
    },
    set v(value: T) {
      source.value = value;
    },
  };
}

/**
 * `Cell::from_mut`: a cell whose value is what the `&mut` reaches, its place or the object it is.
 * A cell of a slice holds the run the `&mut` lends, which every reader of a slice takes.
 */
export function fromMutCell<T>(place: SliceMut<T>): Cell<T[]>;
export function fromMutCell<T>(place: T | Ref<T>): Cell<T>;
export function fromMutCell<T>(place: T | Ref<T>): Cell<T> {
  // An object its owner goes on naming is replaced by moving what it held to an object of its own.
  return {
    get value(): T {
      return deref(place);
    },
    set value(value: T) {
      assignThrough(place, value);
    },
    replaced: (value: T): T => replaceThrough(place, value),
  };
}

export function intoInnerCell<T>(source: Cell<T>): T {
  return source.value;
}

export function swapCell<T>(left: Cell<T>, right: Cell<T>): undefined {
  if (left === right) return;
  right.replaced(left.replaced(right.value));
}

/** `impl<T: PartialEq + Copy>`, which compares by the value's own: `Copy` needs no record. */
export function PartialEqCell<T>(inner: PartialEq<T>): PartialEq<Cell<T>> {
  return { eq: (left, right) => inner.eq(left.value, right.value, stdAt(CELL_EQ_VALUE)) };
}

export function PartialOrdCell<T>(inner: PartialOrd<T>): PartialOrd<Cell<T>> {
  return forwardPartialOrd(inner, (left, right, compare) => compare(left.value, right.value), "cell");
}

export function OrdCell<T>(inner: Ord<T>): Ord<Cell<T>> {
  return { cmp: (left, right) => inner.cmp(left.value, right.value) };
}

export function CloneCell<T>(inner: Clone<T>): Clone<Cell<T>> {
  return { clone: (source) => newCell(inner.clone(source.value)) };
}

export function DebugCell<T>(inner: Debug<T>): Debug<Cell<T>> {
  return {
    fmt: (source, formatter: Formatter) =>
      finishDebugStruct(fieldDebugStruct(debugStructFormatter(formatter, "Cell"), "value", source.value, inner)),
  };
}

export function DefaultCell<T>(inner: Default<T>): Default<Cell<T>> {
  return { default: () => newCell(inner.default()) };
}

/** `cell::BorrowError`: what `RefCell::try_borrow` gives while the cell is borrowed mutably. */
export class BorrowError {}
/** `cell::BorrowMutError`: what `RefCell::try_borrow_mut` gives while the cell is borrowed. */
export class BorrowMutError {}

export const DebugBorrowError: Debug<BorrowError> = {
  fmt: (_value, formatter) => finishDebugStruct(debugStructFormatter(formatter, "BorrowError")),
};

export const DisplayBorrowError: Display<BorrowError> = {
  fmt: (_value, formatter) => pad(formatter, "RefCell already mutably borrowed"),
};

export const DebugBorrowMutError: Debug<BorrowMutError> = {
  fmt: (_value, formatter) => finishDebugStruct(debugStructFormatter(formatter, "BorrowMutError")),
};

export const DisplayBorrowMutError: Display<BorrowMutError> = {
  fmt: (_value, formatter) => pad(formatter, "RefCell already borrowed"),
};

/** A `RefCell` whose value is in an island, which every borrow of it asks (`island/cells.ts`). */
export interface CellLink {
  /** Begins a shared borrow, with the value the island has: false where one it made prevents it. */
  borrowed(): boolean;
  /** Begins the mutable borrow, the value taken from the island until `put`. */
  taken(): boolean;
  released(): undefined;
  put(): undefined;
}

export class RefCell<T> {
  sharedBorrows = 0;
  mutableBorrowed = false;
  declare link?: CellLink | undefined;

  constructor(public value: T) {}
}

export function newRefCell<T>(value: T): RefCell<T> {
  return new RefCell(value);
}

export function intoInnerRefCell<T>(source: RefCell<T>): T {
  return source.value;
}

export function replaceRefCell<T>(source: RefCell<T>, value: T, at?: Location): T {
  const guard = borrowMut(source, at);
  try {
    const previous = guard.v;
    guard.v = value;
    return previous;
  } finally {
    dropBorrowRefMut(guard);
  }
}

export function replaceWith<T>(source: RefCell<T>, operation: (value: T) => T, at?: Location): T {
  const guard = borrowMut(source, at);
  try {
    const replacement = operation(guard.v);
    const previous = guard.v;
    guard.v = replacement;
    return previous;
  } finally {
    dropBorrowRefMut(guard);
  }
}

export function replaceWithRef<T>(source: RefCell<T>, operation: (value: Ref<T>) => T, at?: Location): T {
  const guard = borrowMut(source, at);
  try {
    const replacement = operation(guard);
    const previous = guard.v;
    guard.v = replacement;
    return previous;
  } finally {
    dropBorrowRefMut(guard);
  }
}

export function takeRefCell<T>(source: RefCell<T>, defaultRecord: Default<T>): T {
  return replaceRefCell(source, defaultRecord.default(), stdAt(REF_CELL_TAKE));
}

export function swapRefCell<T>(left: RefCell<T>, right: RefCell<T>): undefined {
  const leftGuard = borrowMut(left, stdAt(REF_CELL_SWAP_SELF));
  try {
    const rightGuard = borrowMut(right, stdAt(REF_CELL_SWAP_OTHER));
    try {
      const value = leftGuard.v;
      leftGuard.v = rightGuard.v;
      rightGuard.v = value;
    } finally {
      dropBorrowRefMut(rightGuard);
    }
  } finally {
    dropBorrowRefMut(leftGuard);
  }
}

export function PartialEqRefCell<T>(inner: PartialEq<T>): PartialEq<RefCell<T>> {
  return {
    eq: (left, right) => {
      const leftGuard = borrowRefCell(left);
      try {
        const rightGuard = borrowRefCell(right);
        try {
          return inner.eq(leftGuard.v, rightGuard.v);
        } finally {
          dropBorrowRef(rightGuard);
        }
      } finally {
        dropBorrowRef(leftGuard);
      }
    },
  };
}

export function PartialOrdRefCell<T>(inner: PartialOrd<T>): PartialOrd<RefCell<T>> {
  return forwardPartialOrd(inner, (left, right, operation) => compare(left, right, operation));
}

export function OrdRefCell<T>(inner: Ord<T>): Ord<RefCell<T>> {
  return {
    cmp: (left, right) => compare(left, right, inner.cmp),
  };
}

export function CloneRefCell<T>(inner: Clone<T>): Clone<RefCell<T>> {
  return {
    clone: (source, at) => {
      const guard = borrowRefCell(source, at);
      try {
        return newRefCell(inner.clone(guard.v));
      } finally {
        dropBorrowRef(guard);
      }
    },
    /** Rust's: the value cloned from the source's, borrowed, in place. */
    cloneFrom: (target: RefCell<T>, source: RefCell<T>, at?: Location) => {
      const guard = borrowRefCell(source, at);
      try {
        const cloneFrom = inner.cloneFrom;
        if (cloneFrom !== undefined) {
          cloneFrom(ref(() => target.value, (value: T) => { target.value = value; }), guard.v, at);
        } else {
          target.value = inner.clone(guard.v, stdAt(CLONE_FROM_CLONE));
        }
      } finally {
        dropBorrowRef(guard);
      }
      return undefined;
    },
  };
}

export function DebugRefCell<T>(inner: Debug<T>): Debug<RefCell<T>> {
  return {
    fmt: (source, formatter: Formatter) => {
      const attempt = tryBorrow(source);
      if (!attempt.ok) {
        finishDebugStruct(fieldDebugStruct(debugStructFormatter(formatter, "RefCell"), "value", undefined, placeholder("<borrowed>")));
        return;
      }
      try {
        finishDebugStruct(fieldDebugStruct(debugStructFormatter(formatter, "RefCell"), "value", attempt.value.v, inner));
      } finally {
        dropBorrowRef(attempt.value);
      }
    },
  };
}

export function DefaultRefCell<T>(inner: Default<T>): Default<RefCell<T>> {
  return { default: () => newRefCell(inner.default()) };
}

export function borrowRefCell<T>(self: RefCell<T>, at?: Location): BorrowRef<T> {
  const attempt = tryBorrow(self);
  return attempt.ok ? attempt.value : panic("RefCell already mutably borrowed", LITERAL, "report", at);
}

export function borrowMut<T>(self: RefCell<T>, at?: Location): BorrowRefMut<T> {
  const attempt = tryBorrowMut(self);
  return attempt.ok ? attempt.value : panic("RefCell already borrowed", LITERAL, "report", at);
}

export function tryBorrow<T>(self: RefCell<T>): Result<BorrowRef<T>, BorrowError> {
  if (self.mutableBorrowed || self.link?.borrowed() === false) return err(new BorrowError());
  self.sharedBorrows += 1;
  return ok(rootBorrowRef(self));
}

export function tryBorrowMut<T>(self: RefCell<T>): Result<BorrowRefMut<T>, BorrowMutError> {
  if (self.mutableBorrowed || self.sharedBorrows !== 0 || self.link?.taken() === false) {
    return err(new BorrowMutError());
  }
  self.mutableBorrowed = true;
  return ok(rootBorrowRefMut(self));
}

export function read<T>(self: RefCell<T>): T {
  return self.value;
}

export function writeValue<T>(self: RefCell<T>, value: T): undefined {
  self.value = value;
}

export function retainShared(self: BorrowOwner): undefined {
  self.link?.borrowed();
  self.sharedBorrows += 1;
}

export function releaseShared(self: BorrowOwner): undefined {
  if (self.sharedBorrows === 0) return;
  self.sharedBorrows -= 1;
  self.link?.released();
}

export function releaseMutable(self: BorrowOwner): undefined {
  self.mutableBorrowed = false;
  self.link?.put();
}

export function compare<T, R>(left: RefCell<T>, right: RefCell<T>, operation: (leftValue: T, rightValue: T) => R): R {
  const leftGuard = borrowRefCell(left);
  try {
    const rightGuard = borrowRefCell(right);
    try {
      return operation(leftGuard.v, rightGuard.v);
    } finally {
      dropBorrowRef(rightGuard);
    }
  } finally {
    dropBorrowRef(leftGuard);
  }
}
