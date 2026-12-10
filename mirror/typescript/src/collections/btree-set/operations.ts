// The lazy set operations of `BTreeSet` (`btree::set`, `btree::merge_iter`): each compares
// elements as Rust's iterator of the same name does, as it is advanced, and picks the strategy
// Rust picks for the sets' lengths and ends.

import type { Clone } from "../../lang/traits.ts";
import type { Option } from "../../option/option.ts";
import { some, unwrapSome } from "../../option/option.ts";
import { ArrayIter, Iter, isPresent } from "../../iter/iter.ts";
import { of } from "../../iter/sources.ts";
import { type BTreeSet, contains, first, iter, last, len } from "./btree-set.ts";

/** How much shorter one set must be than the other for a search to beat a walk through both. */
const ITER_PERFORMANCE_TIPPING_SIZE_DIFF = 16;

/** The elements an operation borrows from a set. */
type Elements<T> = ArrayIter<T>;

/** No elements, for an operation that walks no other iterator. */
function none<T>(): Elements<T> {
  return of<T>([]);
}

function cmp<T>(set: BTreeSet<T>, left: T, right: T) {
  return set.elementOrd.cmp(left, right);
}

/** The set's elements, from its first to its last. */
function ends<T>(set: BTreeSet<T>): [T, T] | null {
  const low = first(set);
  const high = last(set);
  return low === null || high === null ? null : [unwrapSome<T>(low), unwrapSome<T>(high)];
}

export class Difference<T> extends Iter<T> {
  peeked: Option<T> | undefined;
  constructor(
    readonly kind: "iterate" | "search" | "stitch",
    readonly own: Elements<T>,
    readonly other: BTreeSet<T>,
    readonly others: Elements<T>,
  ) {
    super();
  }

  /** The other set's next element, kept until it is passed. */
  private peekOther(): Option<T> {
    if (this.peeked === undefined) this.peeked = this.others.next();
    return this.peeked;
  }

  next(): Option<T> {
    switch (this.kind) {
      case "iterate":
        return this.own.next();
      case "search":
        for (;;) {
          const next = this.own.next();
          if (!isPresent(next) || !contains(this.other, unwrapSome<T>(next))) return next;
        }
      case "stitch": {
        let next = this.own.next();
        if (!isPresent(next)) return null;
        for (;;) {
          const other = this.peekOther();
          const ordering = isPresent(other) ? cmp(this.other, unwrapSome<T>(next), unwrapSome<T>(other)) : "Less";
          if (ordering === "Less") return next;
          if (ordering === "Equal") {
            next = this.own.next();
            if (!isPresent(next)) return null;
          }
          this.peeked = undefined;
        }
      }
    }
  }

  override sizeHint(): [number, Option<number>] {
    const own = this.own.len();
    const other = this.kind === "search"
      ? len(this.other)
      : this.kind === "stitch"
      ? this.others.len() + (this.peeked === undefined || this.peeked === null ? 0 : 1)
      : 0;
    return [Math.max(own - other, 0), some(own)];
  }
}

export function difference<T>(self: BTreeSet<T>, other: BTreeSet<T>): Difference<T> {
  const own = ends(self);
  const theirs = ends(other);
  if (own === null || theirs === null) return new Difference("iterate", iter(self), other, none<T>());
  const [selfMin, selfMax] = own;
  const [otherMin, otherMax] = theirs;
  const low = cmp(self, selfMin, otherMax);
  const high = cmp(self, selfMax, otherMin);
  if (low === "Greater" || high === "Less") return new Difference("iterate", iter(self), other, none<T>());
  if (low === "Equal") {
    const elements = iter(self);
    elements.next();
    return new Difference("iterate", elements, other, none<T>());
  }
  if (high === "Equal") {
    const elements = iter(self);
    elements.nextBack();
    return new Difference("iterate", elements, other, none<T>());
  }
  if (len(self) <= Math.floor(len(other) / ITER_PERFORMANCE_TIPPING_SIZE_DIFF)) {
    return new Difference("search", iter(self), other, none<T>());
  }
  return new Difference("stitch", iter(self), other, iter(other));
}

export class Intersection<T> extends Iter<T> {
  constructor(
    readonly kind: "answer" | "search" | "stitch",
    public answer: Option<T>,
    readonly small: Elements<T>,
    readonly large: BTreeSet<T>,
    readonly others: Elements<T>,
  ) {
    super();
  }

  next(): Option<T> {
    switch (this.kind) {
      case "answer": {
        const answer = this.answer;
        this.answer = null;
        return answer;
      }
      case "search":
        for (;;) {
          const next = this.small.next();
          if (!isPresent(next) || contains(this.large, unwrapSome<T>(next))) return next;
        }
      case "stitch": {
        let left = this.small.next();
        if (!isPresent(left)) return null;
        let right = this.others.next();
        if (!isPresent(right)) return null;
        for (;;) {
          const ordering = cmp(this.large, unwrapSome<T>(left), unwrapSome<T>(right));
          if (ordering === "Equal") return left;
          if (ordering === "Less") {
            left = this.small.next();
            if (!isPresent(left)) return null;
          } else {
            right = this.others.next();
            if (!isPresent(right)) return null;
          }
        }
      }
    }
  }

  override sizeHint(): [number, Option<number>] {
    switch (this.kind) {
      case "answer":
        return isPresent(this.answer) ? [1, some(1)] : [0, some(0)];
      case "search":
        return [0, some(this.small.len())];
      case "stitch":
        return [0, some(Math.min(this.small.len(), this.others.len()))];
    }
  }
}

export function intersection<T>(self: BTreeSet<T>, other: BTreeSet<T>): Intersection<T> {
  const own = ends(self);
  const theirs = ends(other);
  if (own === null || theirs === null) return new Intersection("answer", null, none<T>(), self, none<T>());
  const [selfMin, selfMax] = own;
  const [otherMin, otherMax] = theirs;
  const low = cmp(self, selfMin, otherMax);
  const high = cmp(self, selfMax, otherMin);
  if (low === "Greater" || high === "Less") return new Intersection("answer", null, none<T>(), self, none<T>());
  if (low === "Equal") return new Intersection("answer", some(selfMin), none<T>(), self, none<T>());
  if (high === "Equal") return new Intersection("answer", some(selfMax), none<T>(), self, none<T>());
  if (len(self) <= Math.floor(len(other) / ITER_PERFORMANCE_TIPPING_SIZE_DIFF)) {
    return new Intersection("search", null, iter(self), other, none<T>());
  }
  if (len(other) <= Math.floor(len(self) / ITER_PERFORMANCE_TIPPING_SIZE_DIFF)) {
    return new Intersection("search", null, iter(other), self, none<T>());
  }
  return new Intersection("stitch", null, iter(self), self, iter(other));
}

/** Two sorted iterators taken in step (`MergeIterInner`): the one behind is held back. */
export class Merge<T> {
  peeked: { side: "a" | "b"; value: T } | null = null;
  constructor(
    readonly set: BTreeSet<T>,
    readonly first: Elements<T>,
    readonly second: Elements<T>,
  ) {}

  nexts(): [Option<T>, Option<T>] {
    let aNext: Option<T>;
    let bNext: Option<T>;
    const peeked = this.peeked;
    this.peeked = null;
    if (peeked?.side === "a") {
      aNext = some(peeked.value);
      bNext = this.second.next();
    } else if (peeked?.side === "b") {
      bNext = some(peeked.value);
      aNext = this.first.next();
    } else {
      aNext = this.first.next();
      bNext = this.second.next();
    }
    if (isPresent(aNext) && isPresent(bNext)) {
      const ordering = cmp(this.set, unwrapSome<T>(aNext), unwrapSome<T>(bNext));
      if (ordering === "Less") {
        this.peeked = { side: "b", value: unwrapSome<T>(bNext) };
        bNext = null;
      } else if (ordering === "Greater") {
        this.peeked = { side: "a", value: unwrapSome<T>(aNext) };
        aNext = null;
      }
    }
    return [aNext, bNext];
  }

  lens(): [number, number] {
    const firstLen = this.first.len() + (this.peeked?.side === "a" ? 1 : 0);
    const secondLen = this.second.len() + (this.peeked?.side === "b" ? 1 : 0);
    return [firstLen, secondLen];
  }
}

export class Union<T> extends Iter<T> {
  constructor(readonly merge: Merge<T>) {
    super();
  }
  next(): Option<T> {
    const [first, second] = this.merge.nexts();
    return isPresent(first) ? first : second;
  }
  override sizeHint(): [number, Option<number>] {
    const [first, second] = this.merge.lens();
    return [Math.max(first, second), some(first + second)];
  }
}

export function union<T>(self: BTreeSet<T>, other: BTreeSet<T>): Union<T> {
  return new Union(new Merge(self, iter(self), iter(other)));
}

export class SymmetricDifference<T> extends Iter<T> {
  constructor(readonly merge: Merge<T>) {
    super();
  }
  next(): Option<T> {
    for (;;) {
      const [first, second] = this.merge.nexts();
      if (!isPresent(first) || !isPresent(second)) return isPresent(first) ? first : second;
    }
  }
  override sizeHint(): [number, Option<number>] {
    const [first, second] = this.merge.lens();
    return [0, some(first + second)];
  }
}

export function symmetricDifference<T>(self: BTreeSet<T>, other: BTreeSet<T>): SymmetricDifference<T> {
  return new SymmetricDifference(new Merge(self, iter(self), iter(other)));
}

export function isDisjoint<T>(self: BTreeSet<T>, other: BTreeSet<T>): boolean {
  return !isPresent(intersection(self, other).next());
}

export function isSubset<T>(self: BTreeSet<T>, other: BTreeSet<T>): boolean {
  if (len(self) > len(other)) return false;
  const own = ends(self);
  if (own === null) return true;
  const theirs = ends(other);
  if (theirs === null) return false;
  const [selfMin, selfMax] = own;
  const [otherMin, otherMax] = theirs;
  const elements = iter(self);
  const low = cmp(self, selfMin, otherMin);
  if (low === "Less") return false;
  if (low === "Equal") elements.next();
  const high = cmp(self, selfMax, otherMax);
  if (high === "Greater") return false;
  if (high === "Equal") elements.nextBack();
  if (elements.len() <= Math.floor(len(other) / ITER_PERFORMANCE_TIPPING_SIZE_DIFF)) {
    for (let next = elements.next(); isPresent(next); next = elements.next()) {
      if (!contains(other, unwrapSome<T>(next))) return false;
    }
    return true;
  }
  const others = iter(other);
  others.next();
  others.nextBack();
  for (let next = elements.next(); isPresent(next); next = elements.next()) {
    let found = false;
    for (let candidate = others.next(); isPresent(candidate); candidate = others.next()) {
      const ordering = cmp(self, unwrapSome<T>(candidate), unwrapSome<T>(next));
      if (ordering === "Less") continue;
      found = ordering === "Equal";
      break;
    }
    if (!found) return false;
  }
  return true;
}

export function isSuperset<T>(self: BTreeSet<T>, other: BTreeSet<T>): boolean {
  return isSubset(other, self);
}

/** What an operation borrows from a set, cloned where it is: the sets are shared. */
function cloneElements<T>(elements: Elements<T>): Elements<T> {
  return new ArrayIter(elements.values.slice(elements.front, elements.back).map((entry) => entry.value));
}

function cloneMerge<T>(merge: Merge<T>): Merge<T> {
  const made = new Merge(merge.set, cloneElements(merge.first), cloneElements(merge.second));
  made.peeked = merge.peeked;
  return made;
}

/** `btree_set::Difference`, which borrows: its `Clone` asks for nothing. */
export function cloneDifference<T>(): Clone<Difference<T>> {
  return {
    clone: (difference) => {
      const made = new Difference(difference.kind, cloneElements(difference.own), difference.other, cloneElements(difference.others));
      made.peeked = difference.peeked;
      return made;
    },
  };
}

/** `btree_set::Intersection`, which borrows. */
export function cloneIntersection<T>(): Clone<Intersection<T>> {
  return {
    clone: (intersection) =>
      new Intersection(intersection.kind, intersection.answer, cloneElements(intersection.small), intersection.large, cloneElements(intersection.others)),
  };
}

/** `btree_set::Union`, which borrows. */
export function cloneUnion<T>(): Clone<Union<T>> {
  return { clone: (union) => new Union(cloneMerge(union.merge)) };
}

/** `btree_set::SymmetricDifference`, which borrows. */
export function cloneSymmetricDifference<T>(): Clone<SymmetricDifference<T>> {
  return { clone: (difference) => new SymmetricDifference(cloneMerge(difference.merge)) };
}
