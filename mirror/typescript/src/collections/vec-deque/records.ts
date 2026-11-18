// The records of a deque: its comparisons, hash and `Debug` of its elements front to back, its
// `Clone` into a deque with room for them alone, and its `Default`.
import type { Clone, Debug, Default, Hash, Ord, PartialEq, PartialOrd } from "../../lang/traits.ts";
import type { Formatter } from "../../fmt/fmt.ts";
import { stdAt } from "../../lang/std-site.ts";
import { CLONED_ITERATOR_ELEMENT, VEC_DEQUE_EQ_SLICE } from "../../lang/std-locations.ts";
import { cloneEach } from "../../vec/element.ts";
import { Ord as ordVec, PartialOrd as partialOrdVec } from "../../vec/records.ts";
import { writeLengthPrefix as writeLengthPrefixHasher } from "../../hash/hash.ts";
import { debugList as debugListFormatter, entriesDebugList, finishDebugList } from "../../fmt/builders.ts";
import type { SortLayout } from "../../slice/sort/layout.ts";
import { element, elements, newVecDeque, pushBack, reserve, ringOf, type VecDeque } from "./vec-deque.ts";
import { clear } from "./moves.ts";

export function PartialEqVecDeque<T>(compared: PartialEq<T>): PartialEq<VecDeque<T>> {
  return {
    eq: (left, right) => {
      if (left.len !== right.len) return false;
      for (let index = 0; index < left.len; index += 1) {
        if (!compared.eq(element(left, index), element(right, index), stdAt(VEC_DEQUE_EQ_SLICE))) {
          return false;
        }
      }
      return true;
    },
  };
}

export function PartialOrdVecDeque<T>(compared: PartialOrd<T>): PartialOrd<VecDeque<T>> {
  return {
    partialCmp: (left, right) => partialOrdVec(compared).partialCmp(elements(left), elements(right)),
  };
}

export function OrdVecDeque<T>(compared: Ord<T>): Ord<VecDeque<T>> {
  return {
    cmp: (left, right) => ordVec(compared).cmp(elements(left), elements(right)),
  };
}

/** Its length, then each element by itself: a deque's halves can split equal deques differently,
 * so it hashes no slice at once. */
export function HashVecDeque<T>(hashed: Hash<T>): Hash<VecDeque<T>> {
  return {
    hash: (deque, state) => {
      writeLengthPrefixHasher(state, deque.len);
      for (const value of deque) hashed.hash(value, state);
      return undefined;
    },
  };
}

/** Each element cloned in order into a deque with room for them alone; a clone that panics drops
 * the clones already made. `clone_from` clears the deque, reserves room for the source's elements
 * at once, then pushes each clone, as `extend` of a `TrustedLen` iterator does. */
export function CloneVecDeque<T>(cloned: Clone<T>, dropElement?: (value: T) => void): Clone<VecDeque<T>> {
  const each = (value: T) => cloned.clone(value, stdAt(CLONED_ITERATOR_ELEMENT));
  return {
    clone: (source) =>
      ringOf(
        cloneEach(elements(source), each, dropElement),
        0,
        source.buffer === undefined ? undefined : { layout: source.buffer.layout, cap: source.len },
      ),
    cloneFrom: (target: VecDeque<T>, source: VecDeque<T>) => {
      clear(target, dropElement);
      reserve(target, source.len, undefined);
      for (const value of source) pushBack(target, each(value));
      return undefined;
    },
  };
}

export function DebugVecDeque<T>(shown: Debug<T>): Debug<VecDeque<T>> {
  return {
    fmt: (deque, formatter: Formatter) => {
      const builder = debugListFormatter(formatter);
      entriesDebugList(builder, deque, shown);
      finishDebugList(builder);
    },
  };
}

export function DefaultVecDeque<T>(layout?: SortLayout): Default<VecDeque<T>> {
  return { default: () => newVecDeque(layout) };
}
