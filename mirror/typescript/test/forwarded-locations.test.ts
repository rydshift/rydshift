import { describe, expect, it } from "vitest";
import type { Clone, Ord, PartialEq, PartialOrd } from "../src/lang/traits.ts";
import type { Location } from "../src/lang/location.ts";
import { at } from "../src/lang/location.ts";
import { Clone as CloneTuple } from "../src/lang/tuple.ts";
import { Clone as CloneVec, PartialEq as PartialEqVec } from "../src/vec/records.ts";
import { PartialOrd as PartialOrdResult, err, ok } from "../src/result/result.ts";
import { getOrInsertWith, newBTreeSet } from "../src/collections/btree-set/btree-set.ts";
import {
  cloneOptionArray,
  cloneFilter,
  cloneFilterMap,
  cloneFromFn,
  cloneInspect,
  cloneMap,
  cloneMapWhile,
  cloneRecord,
  cloneRustArray,
  cloneScan,
  cloneSkipWhile,
  cloneSuccessors,
  cloneTakeWhile,
  cloneVecArray,
  cloneVecDequeArray,
} from "../src/iter/clone.ts";
import {
  ArrayIter,
  FilterIter,
  FilterMapIter,
  FromFnIter,
  InspectIter,
  type Iter,
  MapIter,
  MapWhileIter,
  RecordIter,
  ScanIter,
  SkipWhileIter,
  SuccessorsIter,
  TakeWhileIter,
} from "../src/iter/iter.ts";
import { TEST_LOCATION } from "./std-locations-table.ts";

function trackedClone<T>(received: Location[]): Clone<T> {
  return { clone: (value, location) => { if (location !== undefined) received.push(location); return value; } };
}

describe("standard-library forwarding locations", () => {
  it("hands Result partial comparison its selected variant's site", () => {
    const received: Location[] = [];
    const compared: PartialOrd<number> = {
      partialCmp: (_left, _right, location) => {
        if (location !== undefined) received.push(location);
        return "Equal";
      },
    };
    const record = PartialOrdResult(compared, compared);
    expect(record.partialCmp(ok(1), ok(1))).toBe("Equal");
    expect(record.partialCmp(err(1), err(1))).toBe("Equal");
    expect(received).toEqual([TEST_LOCATION, TEST_LOCATION]);
  });

  it("hands sequence equality and clone their element sites", () => {
    const received: Location[] = [];
    const equality: PartialEq<number> = {
      eq: (_left, _right, location) => {
        if (location !== undefined) received.push(location);
        return true;
      },
    };
    expect(PartialEqVec(equality).eq([1], [1])).toBe(true);
    expect(CloneVec(trackedClone(received)).clone([1])).toEqual([1]);
    expect(received).toEqual([TEST_LOCATION, TEST_LOCATION]);
  });

  it("hands BTreeSet's produced-value equality check its site", () => {
    let received: Location | undefined;
    const order: Ord<number> = { cmp: (left, right) => left < right ? "Less" : left > right ? "Greater" : "Equal" };
    const set = newBTreeSet(order);
    const value = getOrInsertWith(set, 1, () => 1, {
      eq: (_left, _right, location) => { received = location; return true; },
    });
    expect(value).toBe(1);
    expect(received).toBe(TEST_LOCATION);
  });

  it("hands every owning array iterator clone its source collection's site", () => {
    const received: Location[] = [];
    const element = trackedClone<number>(received);
    cloneVecArray(element).clone(new ArrayIter([1]));
    cloneRustArray(element).clone(new ArrayIter([1]));
    cloneOptionArray(element).clone(new ArrayIter([1]));
    cloneVecDequeArray(element).clone(new ArrayIter([1]));
    expect(received).toEqual([TEST_LOCATION, TEST_LOCATION, TEST_LOCATION, TEST_LOCATION]);
  });

  it("forwards an adapter's site through a record iterator", () => {
    const caller = at("adapter.rs", 7, 9);
    let received: Location | undefined;
    const record = cloneRecord<number, number>({
      clone: (value, location) => { received = location; return value; },
    });
    const iterator = new RecordIter<number, number>(1, { next: () => null });
    record.clone(iterator, caller);
    expect(received).toBe(caller);
  });

  it("hands derived adapter clones to their iterator and callable fields", () => {
    const received: Location[] = [];
    const source = new ArrayIter<number>([]);
    const sourceClone = trackedClone<Iter<number>>(received);
    const mapper = (value: number) => value;
    const predicate = (_value: number) => true;
    const optionalMapper = (value: number): number | null => value;
    cloneMap(sourceClone, trackedClone(received)).clone(new MapIter(source, mapper));
    cloneFilter(sourceClone, trackedClone(received)).clone(new FilterIter(source, predicate));
    cloneFilterMap<number, number>(sourceClone, trackedClone(received)).clone(new FilterMapIter(source, optionalMapper));
    cloneTakeWhile(sourceClone, trackedClone(received)).clone(new TakeWhileIter(source, predicate));
    cloneSkipWhile(sourceClone, trackedClone(received)).clone(new SkipWhileIter(source, predicate));
    cloneMapWhile<number, number>(sourceClone, trackedClone(received)).clone(new MapWhileIter(source, optionalMapper));
    cloneScan<number, number, number, number>(sourceClone, trackedClone(received), trackedClone(received)).clone(new ScanIter(source, 0, (_state, value) => value, (state) => state.v));
    cloneInspect(sourceClone, trackedClone(received)).clone(new InspectIter(source, () => undefined));
    cloneSuccessors<number>(trackedClone(received), trackedClone(received)).clone(new SuccessorsIter<number>(null, () => null));
    cloneFromFn<number>(trackedClone(received)).clone(new FromFnIter<number>(() => null));
    expect(received).toHaveLength(19);
    expect(received.every((location) => location === TEST_LOCATION)).toBe(true);
  });

  it("hands a remade closure capture the closure clone site", () => {
    let received: Location | undefined;
    const capture: Clone<number> = {
      clone: (value, location) => { received = location; return value; },
    };
    CloneTuple<[number]>([capture], [undefined], TEST_LOCATION).clone([1]);
    expect(received).toBe(TEST_LOCATION);
  });
});
