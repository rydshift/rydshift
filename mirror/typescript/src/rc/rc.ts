import type { Formatter } from "../fmt/fmt.ts";
import type { Hasher } from "../hash/hash.ts";
import type { Option } from "../option/index.ts";
import { some } from "../option/option.ts";
import type { Ref } from "../lang/ref.ts";
import { err, ok } from "../result/result.ts";
import type { Result } from "../result/index.ts";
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
import type { Dyn } from "../lang/index.ts";

type Allocation<T> = {
  value: T;
  strong: number;
  weak: number;
};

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
  return new Rc(source.allocation);
}

export function strongCountRc<T>(source: Rc<T> | Dyn<unknown, Rc<unknown>>): number {
  return (source instanceof Rc ? source : source.data).allocation.strong;
}

export function weakCountRc<T>(source: Rc<T>): number {
  return source.allocation.weak;
}

export function ptrEq<T>(left: Rc<T>, right: Rc<T>): boolean {
  return left.allocation === right.allocation;
}

export function downgrade<T>(source: Rc<T>): Weak<T> {
  source.allocation.weak += 1;
  return fromAllocation(source.allocation);
}

export function tryUnwrap<T>(source: Rc<T>): Result<T, Rc<T>> {
  if (source.allocation.strong !== 1) return err(source);
  const value = source.allocation.value;
  consume(source);
  return ok(value);
}

export function intoInner<T>(source: Rc<T>): Option<T> {
  if (source.allocation.strong === 1) {
    const value = source.allocation.value;
    consume(source);
    return some(value);
  }
  dropRc(source);
  return null;
}

export function intoInnerBoxed<T>(source: Rc<T>): Option<T> {
  if (source.allocation.strong === 1) {
    const value = source.allocation.value;
    consume(source);
    return some(value);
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
  const wasActive = self.active;
  consume(self);
  return wasActive && self.allocation.strong === 0;
}

export function isUnique<T>(self: Rc<T>): boolean {
  return self.allocation.strong === 1 && self.allocation.weak === 0;
}

export function makeUnique<T>(self: Rc<T>, inner: Clone<T>): undefined {
  if (self.allocation.strong === 1 && self.allocation.weak === 0) return;
  const previous = self.allocation;
  if (previous.strong === 1) {
    previous.strong = 0;
    self.allocation = { value: previous.value, strong: 1, weak: 0 };
    return;
  }
  previous.strong -= 1;
  self.allocation = { value: inner.clone(previous.value, stdAt(RC_MAKE_MUT_CLONE_VALUE)), strong: 1, weak: 0 };
}

export function consume<T>(self: Rc<T>): undefined {
  if (!self.active) return;
  self.active = false;
  if (self.allocation.strong > 0) self.allocation.strong -= 1;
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
  return source.allocation?.strong ?? 0;
}

export function weakCountWeak<T>(source: Weak<T>): number {
  const allocation = source.allocation;
  return allocation === null || allocation.strong === 0 ? 0 : allocation.weak;
}

export function upgrade<T>(self: Weak<T>): Option<Rc<T>> {
  const allocation = self.allocation;
  if (allocation === null || allocation.strong === 0) return null;
  allocation.strong += 1;
  return some(fromUpgraded(allocation));
}

export function dropWeak<T>(self: Weak<T>): undefined {
  if (!self.active) return;
  self.active = false;
  const allocation = self.allocation;
  if (allocation !== null && allocation.weak > 0) allocation.weak -= 1;
}
