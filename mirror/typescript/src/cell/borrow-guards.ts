// A `RefCell`'s guards, `Ref` and `RefMut`, and their projections: each reads, and a mutable one
// writes, the value it lends through its borrow.
import { REF_BRAND, type Ref } from "../lang/ref.ts";
import { panic } from "../lang/panic.ts";
import type { Debug, Display } from "../lang/traits.ts";
import { type CellLink, type RefCell, read, releaseMutable, releaseShared, retainShared, writeValue } from "./cell.ts";

/** What a guard changes of the cell it borrows from. */
export interface BorrowOwner {
  sharedBorrows: number;
  mutableBorrowed: boolean;
  link?: CellLink | undefined;
}

type SharedBorrow<T> = {
  owner: BorrowOwner;
  read: () => T;
  /** Replaces what it lends by another form of the same value, where the guard lends it. */
  turn: (mapping: (value: T) => unknown) => void;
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
    turn: (mapping) => Reflect.set(owner, "value", mapping(read(owner))),
  });
}

export function clone<T>(source: BorrowRef<T>): BorrowRef<T> {
  retainShared(source.borrow.owner);
  return new BorrowRef(source.borrow);
}

export function map<T, U>(source: BorrowRef<T>, operation: (value: T) => U): BorrowRef<U> {
  const held = { value: operation(source.v) };
  const borrow: SharedBorrow<U> = {
    owner: source.borrow.owner,
    read: () => held.value,
    turn: (mapping) => Reflect.set(held, "value", mapping(held.value)),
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
    turn: (mapping) => Reflect.set(owner, "value", mapping(read(owner))),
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
    turn: (mapping) => Reflect.set(mapped, "v", mapping(mapped.v)),
  };
  transferBorrowRefMut(source);
  return new BorrowRefMut(borrow);
}

export function mapObject<T, U>(source: BorrowRefMut<T>, operation: (value: T) => U): BorrowRefMut<U> {
  const held = { value: operation(source.v) };
  const borrow: MutableBorrow<U> = {
    owner: source.borrow.owner,
    read: () => held.value,
    write: () => panic("rydshift: cannot replace an object-like RefMut projection"),
    turn: (mapping) => Reflect.set(held, "value", mapping(held.value)),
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
    turn: (mapping) => Reflect.set(mapped, "v", mapping(mapped.v)),
  };
  transferBorrowRefMut(source);
  return new BorrowRefMut(borrow);
}

/** An object reached through a value-like one: the closure takes the place and gives the object. */
export function mapRefToObject<T, U>(source: BorrowRefMut<T>, operation: (value: Ref<T>) => U): BorrowRefMut<U> {
  const held = { value: operation(source) };
  const borrow: MutableBorrow<U> = {
    owner: source.borrow.owner,
    read: () => held.value,
    write: () => panic("rydshift: cannot replace an object-like RefMut projection"),
    turn: (mapping) => Reflect.set(held, "value", mapping(held.value)),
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

