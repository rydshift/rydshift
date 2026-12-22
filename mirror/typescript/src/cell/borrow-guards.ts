// A `RefCell`'s guards, `Ref` and `RefMut`, and their projections: each reads, and a mutable one
// writes, the value it lends through its borrow.
import { type PlaceAddress, placePart } from "../lang/address.ts";
import { PlacedRef, placeOfRef, REF_BRAND, type Ref } from "../lang/ref.ts";
import { panic } from "../lang/panic.ts";
import type { Debug, Display } from "../lang/traits.ts";
import { valuePlace } from "./cell-places.ts";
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
  /**
   * Where the part of the cell's value a mapped guard lends lies: none of an object, which was
   * placed as the closure borrowed it. A guard with none lends the cell's value.
   */
  lying?: () => PlaceAddress | undefined;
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
  const held = { value: operation(guardedObject(source)) };
  const borrow: SharedBorrow<U> = {
    owner: source.borrow.owner,
    read: () => held.value,
    turn: (mapping) => Reflect.set(held, "value", mapping(held.value)),
    lying: () => undefined,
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

/** A guard of a lock, which lends the lock's value. */
interface LockGuard<T> {
  readonly owner: object;
  readonly v: T;
}

/** The guard of a heap's greatest, which keeps where that lies itself. */
interface HeapGuard<T> {
  readonly heap: object;
  readonly v: T;
}

/** A guard that lends a value where what holds it was laid out: a cell's, a lock's or a heap's. */
export type Lender<T> = BorrowRef<T> | BorrowRefMut<T> | LockGuard<T> | HeapGuard<T>;

/** Where what `guard` lends lies, where the program reads that. */
export function lendsAt<T>(guard: Lender<T>): PlaceAddress | undefined {
  if ("heap" in guard) return valuePlace(guard);
  if ("owner" in guard) return valuePlace(guard.owner);
  const { lying, owner } = guard.borrow;
  return lying === undefined ? valuePlace(owner) : lying();
}

/** The place `source` lends, as the closure of a `map` takes it: at where it lies. */
function lentPlace<T>(source: BorrowRefMut<T>): Ref<T> {
  const lying = lendsAt(source);
  return lying === undefined ? source : new PlacedRef(source, lying);
}

/** What `guard` lends, an object, which lies where the guard's place does. */
export function guardedObject<T>(guard: Lender<T>): T {
  const value = guard.v;
  const lying = lendsAt(guard);
  if (lying !== undefined && typeof value === "object" && value !== null) placePart(value, lying);
  return value;
}

export function mapRef<T, U>(source: BorrowRefMut<T>, operation: (value: Ref<T>) => Ref<U>): BorrowRefMut<U> {
  const mapped = operation(lentPlace(source));
  const borrow: MutableBorrow<U> = {
    owner: source.borrow.owner,
    read: () => mapped.v,
    write: (value: U) => {
      mapped.v = value;
    },
    turn: (mapping) => Reflect.set(mapped, "v", mapping(mapped.v)),
    lying: () => placeOfRef(mapped),
  };
  transferBorrowRefMut(source);
  return new BorrowRefMut(borrow);
}

export function mapObject<T, U>(source: BorrowRefMut<T>, operation: (value: T) => U): BorrowRefMut<U> {
  const held = { value: operation(guardedObject(source)) };
  const borrow: MutableBorrow<U> = {
    owner: source.borrow.owner,
    read: () => held.value,
    write: () => panic("rydshift: cannot replace an object-like RefMut projection"),
    turn: (mapping) => Reflect.set(held, "value", mapping(held.value)),
    lying: () => undefined,
  };
  transferBorrowRefMut(source);
  return new BorrowRefMut(borrow);
}

/** A value-like part of an object: the closure takes the object and borrows the part. */
export function mapObjectToRef<T, U>(source: BorrowRefMut<T>, operation: (value: T) => Ref<U>): BorrowRefMut<U> {
  const mapped = operation(guardedObject(source));
  const borrow: MutableBorrow<U> = {
    owner: source.borrow.owner,
    read: () => mapped.v,
    write: (value: U) => {
      mapped.v = value;
    },
    turn: (mapping) => Reflect.set(mapped, "v", mapping(mapped.v)),
    lying: () => placeOfRef(mapped),
  };
  transferBorrowRefMut(source);
  return new BorrowRefMut(borrow);
}

/** An object reached through a value-like one: the closure takes the place and gives the object. */
export function mapRefToObject<T, U>(source: BorrowRefMut<T>, operation: (value: Ref<T>) => U): BorrowRefMut<U> {
  const held = { value: operation(lentPlace(source)) };
  const borrow: MutableBorrow<U> = {
    owner: source.borrow.owner,
    read: () => held.value,
    write: () => panic("rydshift: cannot replace an object-like RefMut projection"),
    turn: (mapping) => Reflect.set(held, "value", mapping(held.value)),
    lying: () => undefined,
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

