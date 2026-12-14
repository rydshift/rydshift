import type { Formatter } from "../fmt/fmt.ts";
import type { Hasher } from "../hash/hash.ts";
import type { Option } from "../option/option.ts";
import { some } from "../option/option.ts";
import type { Ref } from "../lang/ref.ts";
import { err, ok } from "../result/result.ts";
import type { Result } from "../result/result.ts";
import type {
  Clone,
  Debug,
  Default,
  Display,
  Hash,
  Ord,
  PartialEq,
  PartialOrd,
} from "../lang/traits.ts";
import { writeStrFormatter } from "../fmt/fmt.ts";
import { forwardPartialOrd, notEqual } from "../cmp/cmp.ts";
import { stdAt } from "../lang/std-site.ts";
import { RC_EQ_IDENTITY_VALUE, RC_EQ_VALUE, RC_MAKE_MUT_CLONE_VALUE } from "../lang/std-locations.ts";

/**
 * An allocation's value and the references the program holds of it. One shared with an island
 * is linked to the island's copy, which holds as many for the program and counts its own.
 */
export type Allocation<T> = {
  value: T;
  strong: number;
  weak: number;
  link?: Link<T> | undefined;
};

/** A reference the program made or let go of, as the island's support numbers it. */
export const RETAIN_STRONG = 0;
export const RELEASE_STRONG = 1;
export const RETAIN_WEAK = 2;
export const RELEASE_WEAK = 3;
/** One lent to the island is the island's from then on. */
export const HAND_STRONG = 4;
export const HAND_WEAK = 5;
export type Change =
  | typeof RETAIN_STRONG
  | typeof RELEASE_STRONG
  | typeof RETAIN_WEAK
  | typeof RELEASE_WEAK
  | typeof HAND_STRONG
  | typeof HAND_WEAK;

/** The other side of an allocation the program shares with an island (`island/shared.ts`). */
export interface Link<T> {
  /**
   * Tells the island of a reference made or let go of: true where no strong one is left. The
   * value's parts that were in the island's copy are the program's again then.
   */
  changed(allocation: Allocation<T>, change: Change): boolean;
  /** The allocation's strong and weak counts on both sides. */
  counts(): { strong: number; weak: number };
  /**
   * A strong reference made of one the island holds: false where none is left. The program's
   * copy, where it has one, is the value as it is, as no side changes a value a weak reference is
   * left to.
   */
  upgrade(allocation: Allocation<T>): boolean;
  /** Makes an allocation the program holds the one reference of its own alone, to be changed. */
  sever(allocation: Allocation<T>): undefined;
}

/**
 * The allocation of an `Rc` unsized: its value is the object `make` makes of `origin`'s, once it
 * is read, as the value of one a `Weak` was made of may not be there yet. The counts are `origin`'s.
 */
class UnsizedAllocation<S, T> {
  private made: { value: T } | undefined = undefined;

  constructor(readonly origin: Allocation<S>, private readonly make: (held: { value: S }) => T) {}

  get value(): T {
    this.made ??= { value: this.make(this.origin) };
    return this.made.value;
  }

  set value(value: T) {
    this.made = { value };
  }

  get strong(): number {
    return this.origin.strong;
  }

  set strong(count: number) {
    this.origin.strong = count;
  }

  get weak(): number {
    return this.origin.weak;
  }

  set weak(count: number) {
    this.origin.weak = count;
  }

  get link(): Link<unknown> | undefined {
    return this.origin.link;
  }
}

/** The allocation that `source` is, its value the object `make` makes of what it holds. */
export function unsizedAllocation<S, T>(source: Allocation<S>, make: (held: { value: S }) => T): Allocation<T> {
  return new UnsizedAllocation(source, make);
}

/** The allocation `allocation` is, as it was made: the one whose counts it shares, where it was unsized. */
export function originOf<T>(allocation: Allocation<unknown>): Allocation<T> {
  let origin = allocation;
  while (origin instanceof UnsizedAllocation) origin = origin.origin;
  const made: { allocation: Allocation<T> } = Object.assign(Object.create(null), { allocation: origin });
  return made.allocation;
}

/** Tells the link of `allocation`, if any, of `change`: true where no strong reference is left. */
function told<T>(allocation: Allocation<T>, change: Change): boolean {
  const link = allocation.link;
  if (link === undefined) return allocation.strong === 0;
  return link.changed(originOf(allocation), change);
}

/** The allocation's strong count, on both sides where it is shared. */
function strongOf<T>(allocation: Allocation<T>): number {
  return allocation.link === undefined ? allocation.strong : allocation.link.counts().strong;
}

/** The allocation's weak count, on both sides where it is shared. */
function weakOf<T>(allocation: Allocation<T>): number {
  return allocation.link === undefined ? allocation.weak : allocation.link.counts().weak;
}

/** Whether this is the allocation's one reference, strong or weak, and the value can change. */
function unique<T>(allocation: Allocation<T>): boolean {
  const link = allocation.link;
  if (link === undefined) return allocation.strong === 1 && allocation.weak === 0;
  const counts = link.counts();
  if (counts.strong !== 1 || counts.weak !== 0) return false;
  link.sever(originOf(allocation));
  return true;
}

export class Rc<T> {
  active = true;

  constructor(public allocation: Allocation<T>) {}

  get value(): T {
    return this.allocation.value;
  }
}

export function newRc<T>(value: T): Rc<T> {
  return new Rc({ value, strong: 1, weak: 0 });
}

export function fromUpgraded<T>(allocation: Allocation<T>): Rc<T> {
  return new Rc(allocation);
}

export function clone<T>(source: Rc<T>): Rc<T> {
  source.allocation.strong += 1;
  told(source.allocation, RETAIN_STRONG);
  return new Rc(source.allocation);
}

export function strongCountRc<T>(source: Rc<T>): number {
  return strongOf(source.allocation);
}

export function weakCountRc<T>(source: Rc<T>): number {
  return weakOf(source.allocation);
}

export function ptrEq<T>(left: Rc<T>, right: Rc<T>): boolean {
  return left.allocation === right.allocation || originOf(left.allocation) === originOf(right.allocation);
}

export function downgrade<T>(source: Rc<T>): Weak<T> {
  source.allocation.weak += 1;
  told(source.allocation, RETAIN_WEAK);
  return fromAllocation(source.allocation);
}

export function tryUnwrap<T>(source: Rc<T>): Result<T, Rc<T>> {
  if (strongOf(source.allocation) !== 1) return err(source);
  consume(source);
  return ok(source.allocation.value);
}

export function intoInner<T>(source: Rc<T>): Option<T> {
  if (strongOf(source.allocation) === 1) {
    consume(source);
    return some(source.allocation.value);
  }
  dropRc(source);
  return null;
}

export function intoInnerBoxed<T>(source: Rc<T>): Option<T> {
  if (strongOf(source.allocation) === 1) {
    consume(source);
    return some(source.allocation.value);
  }
  dropRc(source);
  return null;
}

export function getMut<T>(source: Rc<T>): Option<T> {
  return isUnique(source) ? some(source.allocation.value) : null;
}

export function getMutRef<T>(source: Rc<T>): Option<Ref<T>> {
  if (!isUnique(source)) return null;
  return some({
    get v(): T {
      return source.allocation.value;
    },
    set v(value: T) {
      source.allocation.value = value;
    },
  });
}

export function makeMut<T extends object>(source: Rc<T>, inner: Clone<T>): T {
  makeUnique(source, inner);
  return source.allocation.value;
}

export function makeMutRef<T>(source: Rc<T>, inner: Clone<T>): Ref<T> {
  makeUnique(source, inner);
  return {
    get v(): T {
      return source.allocation.value;
    },
    set v(value: T) {
      source.allocation.value = value;
    },
  };
}

/** `==` of what two `Rc`s hold, by its own `eq` and `ne`. */
export function PartialEqRc<T>(inner: PartialEq<T>): PartialEq<Rc<T>> {
  return {
    eq: (left, right) => inner.eq(left.value, right.value, stdAt(RC_EQ_VALUE)),
    ne: (left, right) => notEqual(inner, left.value, right.value),
  };
}

/**
 * For what is `Eq`, Rust specializes `Rc`'s `==`: one allocation is equal to itself without
 * what it holds being asked.
 */
export function PartialEqRcIdentity<T>(inner: PartialEq<T>): PartialEq<Rc<T>> {
  return {
    eq: (left, right) =>
      left.allocation === right.allocation || inner.eq(left.value, right.value, stdAt(RC_EQ_IDENTITY_VALUE)),
    ne: (left, right) =>
      left.allocation !== right.allocation && notEqual(inner, left.value, right.value),
  };
}

/** `Rc` equality chosen from the `Eq` fact generic evidence carries. */
export function PartialEqRcAdaptive<T>(inner: PartialEq<T>): PartialEq<Rc<T>> {
  return inner.isEq === true ? PartialEqRcIdentity(inner) : PartialEqRc(inner);
}

export function PartialOrdRc<T>(inner: PartialOrd<T>): PartialOrd<Rc<T>> {
  return forwardPartialOrd(inner, (left, right, compare) => compare(left.value, right.value), "rc");
}

export function OrdRc<T>(inner: Ord<T>): Ord<Rc<T>> {
  return { cmp: (left, right) => inner.cmp(left.value, right.value) };
}

export function HashRc<T>(inner: Hash<T>): Hash<Rc<T>> {
  return { hash: (source, state: Hasher) => inner.hash(source.value, state) };
}

/** `Rc::clone` shares the allocation, so it needs nothing from `T`. */
export function CloneRc<T>(): Clone<Rc<T>> {
  return { clone: clone };
}

export function DebugRc<T>(inner: Debug<T>): Debug<Rc<T>> {
  return {
    fmt: (source, formatter: Formatter) => inner.fmt(source.value, formatter),
  };
}

export function DisplayRc<T>(inner: Display<T>): Display<Rc<T>> {
  return {
    fmt: (source, formatter: Formatter) => inner.fmt(source.value, formatter),
  };
}

export function DefaultRc<T>(inner: Default<T>): Default<Rc<T>> {
  return { default: () => newRc(inner.default()) };
}

/** Releases this strong reference; true when it was the last, so the value is dropped. */
export function dropRc<T>(self: Rc<T>): boolean {
  return consume(self);
}

export function isUnique<T>(self: Rc<T>): boolean {
  return unique(self.allocation);
}

export function makeUnique<T>(self: Rc<T>, inner: Clone<T>): undefined {
  const previous = self.allocation;
  if (unique(previous)) return;
  // The value moves out of an allocation only weak references are left to.
  if (strongOf(previous) === 1) {
    previous.strong = 0;
    told(previous, RELEASE_STRONG);
    self.allocation = { value: previous.value, strong: 1, weak: 0 };
    return;
  }
  const value = inner.clone(previous.value, stdAt(RC_MAKE_MUT_CLONE_VALUE));
  previous.strong -= 1;
  told(previous, RELEASE_STRONG);
  self.allocation = { value, strong: 1, weak: 0 };
}

/** Releases this strong reference; true when it was the allocation's last. */
export function consume<T>(self: Rc<T>): boolean {
  if (!self.active) return false;
  self.active = false;
  if (self.allocation.strong > 0) self.allocation.strong -= 1;
  return told(self.allocation, RELEASE_STRONG);
}

/** Gives this strong reference to an island, which takes it as one the program held. */
export function handedOver<T>(self: Rc<T>): undefined {
  if (!self.active) throw new Error("an Rc was handed to an island after it was dropped");
  self.active = false;
  self.allocation.strong -= 1;
}

export class Weak<T> {

  active = true;

  constructor(public readonly allocation: Allocation<T> | null) {}
}

/** std prints every `Weak` as `(Weak)`, whatever it points to. */
export const DebugWeak: Debug<Weak<unknown>> = {
  fmt: (_value, formatter: Formatter) => writeStrFormatter(formatter, "(Weak)"),
};

export function newWeak<T>(): Weak<T> {
  return new Weak<T>(null);
}

export function DefaultWeak<T>(): Default<Weak<T>> {
  return { default: newWeak };
}

export function fromAllocation<T>(allocation: Allocation<T>): Weak<T> {
  return new Weak(allocation);
}

export function strongCountWeak<T>(source: Weak<T>): number {
  return source.allocation === null ? 0 : strongOf(source.allocation);
}

export function weakCountWeak<T>(source: Weak<T>): number {
  const allocation = source.allocation;
  if (allocation === null) return 0;
  if (allocation.link === undefined) return allocation.strong === 0 ? 0 : allocation.weak;
  const counts = allocation.link.counts();
  return counts.strong === 0 ? 0 : counts.weak;
}

export function upgrade<T>(self: Weak<T>): Option<Rc<T>> {
  const allocation = self.allocation;
  if (allocation === null) return null;
  if (allocation.strong > 0) {
    allocation.strong += 1;
    told(allocation, RETAIN_STRONG);
    return some(fromUpgraded(allocation));
  }
  // Where the program holds no strong reference, the island may.
  if (allocation.link?.upgrade(originOf(allocation)) !== true) return null;
  allocation.strong += 1;
  return some(fromUpgraded(allocation));
}

export function dropWeak<T>(self: Weak<T>): undefined {
  if (!self.active) return;
  self.active = false;
  const allocation = self.allocation;
  if (allocation !== null && allocation.weak > 0) {
    allocation.weak -= 1;
    told(allocation, RELEASE_WEAK);
  }
}

/** Gives this weak reference to an island, as `handedOver` a strong one. */
export function weakHandedOver<T>(self: Weak<T>, allocation: Allocation<T>): undefined {
  if (!self.active) throw new Error("a Weak was handed to an island after it was dropped");
  self.active = false;
  allocation.weak -= 1;
}
