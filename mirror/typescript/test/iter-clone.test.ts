import { describe, expect, it } from "vitest";
import { chain, cycle, filter, flatten, map, peekable, take } from "../src/iter/adapters.ts";
import {
  cloneArray,
  cloneChain,
  cloneFilter,
  cloneFlatten,
  cloneFuse,
  cloneMap,
  clonePeekable,
  cloneRecord,
  cloneRepeatN,
  cloneSuccessors,
  cloneUncounted,
} from "../src/iter/clone.ts";
import { collectVec } from "../src/iter/collect.ts";
import { FuseIter } from "../src/iter/iter.ts";
import { fromRecord, of, repeatN, successors, uncounted } from "../src/iter/sources.ts";
import { cloneRemade, cloneShared, remade, type Remade } from "../src/lang/closure.ts";
import type { OptionType } from "../src/option/index.ts";
import { some } from "../src/option/option.ts";

type Point = { x: number };
const NumberClone = { clone: (value: number) => value };
const PointClone = { clone: (point: Point) => ({ x: point.x }) };

describe("clones of iterators and closures, as Rust's", () => {
  it("runs a clone of the iterator again on each round of a cycle, its closure included", () => {
    const seen: number[] = [];
    const double = (value: number) => {
      seen.push(value);
      return value * 2;
    };
    const doubled = map(of([1, 2]), double);
    const record = cloneMap(cloneArray<number>(), cloneShared<(value: number) => number>());
    const cycled = collectVec(take(cycle(doubled, record), 5));
    expect(cycled).toEqual([2, 4, 2, 4, 2]);
    expect(seen).toEqual([1, 2, 1, 2, 1]);
  });

  it("clones what an owning iterator holds and shares what a borrowing one does", () => {
    const owned = of([{ x: 1 }, { x: 2 }]);
    owned.next();
    const copy = cloneArray(PointClone).clone(owned);
    const original = collectVec(owned);
    const cloned = collectVec(copy);
    expect(cloned).toEqual(original);
    expect(cloned[0]).not.toBe(original[0]);
    const borrowed = of([{ x: 3 }]);
    expect(collectVec(cloneArray<Point>().clone(borrowed))[0]).toBe(collectVec(borrowed)[0]);
  });

  it("makes a closure with a state of its own again with a copy of that state", () => {
    let made = 0;
    const make = (count: number): Remade<() => number> =>
      remade(() => {
        count += 1;
        return count;
      }, () => {
        made += 1;
        return make(NumberClone.clone(count));
      });
    const counter = make(0);
    counter();
    const copy = cloneRemade<() => number>().clone(counter);
    expect([counter(), copy(), copy()]).toEqual([2, 2, 3]);
    expect(made).toBe(1);
    const plain = () => 1;
    expect(cloneShared<() => number>().clone(plain)).toBe(plain);
  });

  it("clones a filter's state and its closure, and goes on from where the original is", () => {
    let made = 0;
    const make = (seen: number): Remade<(value: number) => boolean> =>
      remade((value: number) => {
        seen += 1;
        return value % 2 === 0 || seen > 3;
      }, () => {
        made += 1;
        return make(seen);
      });
    const filtered = filter(of([1, 2, 3, 4, 5]), make(0));
    filtered.next();
    const copy = cloneFilter(cloneArray<number>(), cloneRemade<(value: number) => boolean>()).clone(filtered);
    expect(made).toBe(1);
    expect([collectVec(filtered), collectVec(copy)]).toEqual([[4, 5], [4, 5]]);
  });

  it("drops the half of a chain that ended, in the clone too", () => {
    const chained = chain(of([1]), [2, 3]);
    chained.next();
    chained.next();
    expect(chained.first).toBeNull();
    const copy = cloneChain(cloneArray<number>(), cloneArray<number>()).clone(chained);
    expect(copy.first).toBeNull();
    expect([collectVec(chained), collectVec(copy)]).toEqual([[3], [3]]);
  });

  it("clones a peeked item by the item's record, and a fused iterator that ended as ended", () => {
    const peeked = peekable(of([{ x: 1 }, { x: 2 }]));
    peeked.peek();
    const copy = clonePeekable(cloneArray(PointClone), PointClone).clone(peeked);
    const original = collectVec(peeked);
    const cloned = collectVec(copy);
    expect(cloned).toEqual(original);
    expect(cloned[0]).not.toBe(original[0]);
    const ended = new FuseIter<number>(null, "drops");
    expect(cloneFuse(cloneArray<number>()).clone(ended).source).toBeNull();
  });

  it("clones an iterator of the program's by its own record", () => {
    const state = { left: 3 };
    const counting = fromRecord(state, { next: (value) => (value.left === 0 ? null : value.left--) });
    counting.next();
    const copy = cloneRecord<{ left: number }, number>({ clone: (value) => ({ left: value.left }) }).clone(counting);
    expect([collectVec(counting), collectVec(copy)]).toEqual([[2, 1], [2, 1]]);
  });

  it("clones the inner iterators of a flatten, and the values sources hold", () => {
    const flat = flatten<number[], number>(of([[1, 2], [3]]), "keeps");
    flat.next();
    const copy = cloneFlatten(cloneArray<number[]>(), cloneArray<number>()).clone(flat);
    expect([collectVec(flat), collectVec(copy)]).toEqual([[2, 3], [2, 3]]);
    const repeated = repeatN({ x: 7 }, 2, PointClone);
    const repeatedCopy = cloneRepeatN(PointClone).clone(repeated);
    const values = collectVec(repeatedCopy);
    expect(values).toEqual([{ x: 7 }, { x: 7 }]);
    const growing = successors(some(1), (value: number) => (value < 4 ? some(value * 2) : null));
    growing.next();
    const grown = cloneSuccessors(NumberClone, cloneShared<(value: number) => OptionType<number>>()).clone(growing);
    expect([collectVec(growing), collectVec(grown)]).toEqual([[2, 4], [2, 4]]);
    const pieces = uncounted(["a", "b"]);
    pieces.next();
    expect(collectVec(cloneUncounted<string>().clone(pieces))).toEqual(["b"]);
  });
});
