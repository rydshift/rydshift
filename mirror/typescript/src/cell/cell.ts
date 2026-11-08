import { type Formatter, placeholder, pad } from "../fmt/fmt.ts";
import { debugStruct as debugStructFormatter, fieldDebugStruct, finishDebugStruct } from "../fmt/builders.ts";
import { forwardPartialOrd } from "../cmp/cmp.ts";
import { err, ok } from "../result/result.ts";
import type { Result } from "../result/index.ts";
import type { Ordering } from "../cmp/index.ts";
import { ref, REF_BRAND, type Ref } from "../lang/ref.ts";
import { LITERAL, panic } from "../lang/panic.ts";
import type { Location } from "../lang/location.ts";
import { stdLocations } from "../lang/std-locations.ts";
import type { Glue } from "../lang/closure.ts";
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
}

export function newCell<T>(value: T): Cell<T> {
  return new Cell(value);
}

export function get<T>(source: Cell<T>): T {
  return source.value;
}

export function set<T>(source: Cell<T>, value: T, drop?: Glue<T>): undefined {
  const previous = source.value;
  source.value = value;
  if (drop !== undefined) drop(previous);
}

export function replaceCell<T>(source: Cell<T>, value: T): T {
  const previous = source.value;
  source.value = value;
  return previous;
}

export function takeCell<T>(source: Cell<T>, defaultRecord: Default<T>): T {
  return replaceCell(source, defaultRecord.default());
}

/** `Cell::get_mut` of a value that is an object, which its `&mut` is. */
export function getMutCell<T>(source: Cell<T>): T {
  return source.value;
}

/** `Cell::get_mut` of a value held by a reference object: the place of the cell's value. */
export function getMutRefCell<T>(source: Cell<T>): Ref<T> {
  return {
    get v(): T {
      return source.value;
    },
    set v(value: T) {
      source.value = value;
    },
  };
}

export function intoInnerCell<T>(source: Cell<T>): T {
  return source.value;
}

export function swapCell<T>(left: Cell<T>, right: Cell<T>): undefined {
  if (left === right) return;
  const value = left.value;
  left.value = right.value;
  right.value = value;
}

/** `impl<T: PartialEq + Copy>`, which compares by the value's own: `Copy` needs no record. */
export function PartialEqCell<T>(inner: PartialEq<T>): PartialEq<Cell<T>> {
  return { eq: (left, right) => inner.eq(left.value, right.value, stdLocations().library.cellEqValue) };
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

/** What a guard changes of the cell it borrows from. */
interface BorrowOwner {
  sharedBorrows: number;
  mutableBorrowed: boolean;
}

type SharedBorrow<T> = {
  owner: BorrowOwner;
  read: () => T;
};

/**
 * A method, so a guard of a value is one of the trait object it is unsized to, whose value is
 * of a type the guard does not name.
 */
type MutableBorrow<T> = SharedBorrow<T> & {
  write(value: T): void;
};

export class BorrowRef<T> {

  active = true;

  constructor(public readonly borrow: SharedBorrow<T>) {}

  get v(): T {
    return this.borrow.read();
  }
}

/** A shared guard formats, compares and hashes as the value it guards. */
export function DebugBorrowRef<T>(inner: Debug<T>): Debug<BorrowRef<T>> {
  return { fmt: (guard, formatter) => inner.fmt(guard.v, formatter) };
}

export function DisplayBorrowRef<T>(inner: Display<T>): Display<BorrowRef<T>> {
  return { fmt: (guard, formatter) => inner.fmt(guard.v, formatter) };
}

export function rootBorrowRef<T>(owner: RefCell<T>): BorrowRef<T> {
  return new BorrowRef({
    owner,
    read: () => read(owner),
  });
}

export function clone<T>(source: BorrowRef<T>): BorrowRef<T> {
  retainShared(source.borrow.owner);
  return new BorrowRef(source.borrow);
}

export function map<T, U>(source: BorrowRef<T>, operation: (value: T) => U): BorrowRef<U> {
  const mapped = operation(source.v);
  const borrow: SharedBorrow<U> = {
    owner: source.borrow.owner,
    read: () => mapped,
  };
  transferBorrowRef(source);
  return new BorrowRef(borrow);
}

export function dropBorrowRef<T>(self: BorrowRef<T>): undefined {
  if (!self.active) return;
  self.active = false;
  releaseShared(self.borrow.owner);
}

export function transferBorrowRef<T>(self: BorrowRef<T>): undefined {
  self.active = false;
}

export class BorrowRefMut<T> implements Ref<T> {
  /** A mutable guard is a `Ref` place to the value it guards. */
  readonly [REF_BRAND] = true;

  active = true;

  constructor(public readonly borrow: MutableBorrow<T>) {}

  get v(): T {
    return this.borrow.read();
  }

  set v(value: T) {
    this.borrow.write(value);
  }
}

/** The mutable target of `RefMut<T>`, whether generic code lends the guard directly or by place. */
export function derefMutBorrowRefMut<T>(value: BorrowRefMut<T> | Ref<BorrowRefMut<T>>): BorrowRefMut<T> {
  return value instanceof BorrowRefMut ? value : value.v;
}

export function DebugBorrowRefMut<T>(inner: Debug<T>): Debug<BorrowRefMut<T>> {
  return { fmt: (guard, formatter) => inner.fmt(guard.v, formatter) };
}

export function DisplayBorrowRefMut<T>(inner: Display<T>): Display<BorrowRefMut<T>> {
  return { fmt: (guard, formatter) => inner.fmt(guard.v, formatter) };
}

export function rootBorrowRefMut<T>(owner: RefCell<T>): BorrowRefMut<T> {
  return new BorrowRefMut({
    owner,
    read: () => read(owner),
    write: (value: T) => writeValue(owner, value),
  });
}

export function mapRef<T, U>(source: BorrowRefMut<T>, operation: (value: Ref<T>) => Ref<U>): BorrowRefMut<U> {
  const mapped = operation(source);
  const borrow: MutableBorrow<U> = {
    owner: source.borrow.owner,
    read: () => mapped.v,
    write: (value: U) => {
      mapped.v = value;
    },
  };
  transferBorrowRefMut(source);
  return new BorrowRefMut(borrow);
}

export function mapObject<T, U>(source: BorrowRefMut<T>, operation: (value: T) => U): BorrowRefMut<U> {
  const mapped = operation(source.v);
  const borrow: MutableBorrow<U> = {
    owner: source.borrow.owner,
    read: () => mapped,
    write: () => panic("rydshift: cannot replace an object-like RefMut projection"),
  };
  transferBorrowRefMut(source);
  return new BorrowRefMut(borrow);
}

/** A value-like part of an object: the closure takes the object and borrows the part. */
export function mapObjectToRef<T, U>(source: BorrowRefMut<T>, operation: (value: T) => Ref<U>): BorrowRefMut<U> {
  const mapped = operation(source.v);
  const borrow: MutableBorrow<U> = {
    owner: source.borrow.owner,
    read: () => mapped.v,
    write: (value: U) => {
      mapped.v = value;
    },
  };
  transferBorrowRefMut(source);
  return new BorrowRefMut(borrow);
}

/** An object reached through a value-like one: the closure takes the place and gives the object. */
export function mapRefToObject<T, U>(source: BorrowRefMut<T>, operation: (value: Ref<T>) => U): BorrowRefMut<U> {
  const mapped = operation(source);
  const borrow: MutableBorrow<U> = {
    owner: source.borrow.owner,
    read: () => mapped,
    write: () => panic("rydshift: cannot replace an object-like RefMut projection"),
  };
  transferBorrowRefMut(source);
  return new BorrowRefMut(borrow);
}

export function dropBorrowRefMut<T>(self: BorrowRefMut<T>): undefined {
  if (!self.active) return;
  self.active = false;
  releaseMutable(self.borrow.owner);
}

export function transferBorrowRefMut<T>(self: BorrowRefMut<T>): undefined {
  self.active = false;
}

export class RefCell<T> {
  sharedBorrows = 0;
  mutableBorrowed = false;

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
  return replaceRefCell(source, defaultRecord.default(), stdLocations().library.refCellTake);
}

export function swapRefCell<T>(left: RefCell<T>, right: RefCell<T>): undefined {
  const leftGuard = borrowMut(left, stdLocations().library.refCellSwapSelf);
  try {
    const rightGuard = borrowMut(right, stdLocations().library.refCellSwapOther);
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
          target.value = inner.clone(guard.v, at);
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
  if (self.mutableBorrowed) return err(new BorrowError());
  self.sharedBorrows += 1;
  return ok(rootBorrowRef(self));
}

export function tryBorrowMut<T>(self: RefCell<T>): Result<BorrowRefMut<T>, BorrowMutError> {
  if (self.mutableBorrowed || self.sharedBorrows !== 0) return err(new BorrowMutError());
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
  self.sharedBorrows += 1;
}

export function releaseShared(self: BorrowOwner): undefined {
  if (self.sharedBorrows > 0) self.sharedBorrows -= 1;
}

export function releaseMutable(self: BorrowOwner): undefined {
  self.mutableBorrowed = false;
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
