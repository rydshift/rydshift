import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { at as locationAt, type Location } from "../src/lang/location.ts";
import { setStdPlacement, type StdSite } from "../src/lang/std-site.ts";
import {
  ARRAY_FOLD_CALLED,
  BINARY_SEARCH_BY_END_CALLED,
  BINARY_SEARCH_BY_LOOP_CALLED,
  CHAIN_FOLD_FIRST_CALLED,
  DEDUP_BY_FIRST_CALLED,
  DEDUP_BY_REST_CALLED,
  DEQUE_RETAIN_MUT_BACK_CALLED,
  DEQUE_RETAIN_MUT_FRONT_CALLED,
  FILTER_COUNT_CALLED,
  FILTER_FOLD_CALLED,
  FILTER_NEXT_BACK_CALLED,
  FILTER_NEXT_CALLED,
  FILTER_TRY_FOLD_CALLED,
  FN_CALL,
  FN_MUT_CALL_MUT,
  FN_MUT_REF_CALL_MUT,
  FN_MUT_REF_CALL_ONCE,
  FN_ONCE_CALL_ONCE,
  FN_REF_CALL,
  FN_REF_CALL_MUT,
  FN_REF_CALL_ONCE,
  MAP_CLOSURE_CALL,
  MAP_ITEM_CLOSURE_CALL,
  MAP_WHILE_TRY_FOLD_CALLED,
  REPEAT_WITH_NEXT_CALLED,
  SCAN_TRY_FOLD_CALLED,
  SKIP_WHILE_NEXT_CALLED,
  TAKE_WHILE_TRY_FOLD_CALLED,
} from "../src/lang/std-locations.ts";
import { at, forwarded, located, tracked, tracking } from "../src/lang/tracked.ts";
import { ArrayIter, ChainIter, FilterIter, MapIter, MapWhileIter, ScanIter, SkipWhileIter, TakeWhileIter } from "../src/iter/iter.ts";
import { RepeatWith } from "../src/iter/with.ts";
import { binarySearchBy } from "../src/vec/algorithms.ts";
import { collectVec } from "../src/iter/collect.ts";
import { Vec } from "../src/index.ts";
import { UNREAD_IDENTITY } from "./layouts.ts";
import { dedupBy } from "../src/vec/basics.ts";
import { from as dequeFrom } from "../src/collections/vec-deque/vec-deque.ts";
import { retainMut } from "../src/collections/vec-deque/moves.ts";
import type { Ordering } from "../src/cmp/cmp.ts";
import type { Ref } from "../src/lang/ref.ts";
import { TEST_LOCATION } from "./std-locations-table.ts";

/** Each site placed at its own line, so a call's site says which it was. */
function placed(site: StdSite): Location {
  return locationAt(site.file, site.line, site.column);
}

/** A closure that tracks its caller, which keeps where each call came from. */
function recording<R>(calls: Location[], body: () => R): (caller: Location, traitCaller: Location) => R {
  return (caller) => {
    calls.push(caller);
    return body();
  };
}

function recordingOne<A, R>(calls: Location[], body: (argument: A) => R): (argument: A, caller: Location, traitCaller: Location) => R {
  return (argument, caller) => {
    calls.push(caller);
    return body(argument);
  };
}

function recordingTwo<A, B, R>(
  calls: Location[],
  body: (first: A, second: B) => R,
): (first: A, second: B, caller: Location, traitCaller: Location) => R {
  return (first, second, caller) => {
    calls.push(caller);
    return body(first, second);
  };
}

function ordering(value: number): Ordering {
  if (value < 2) return "Less";
  return value > 2 ? "Greater" : "Equal";
}

describe("a tracked closure the library calls from several of its lines", () => {
  beforeEach(() => { setStdPlacement(placed); });
  afterEach(() => { setStdPlacement(() => TEST_LOCATION); });

  it("hands a plain closure on unchanged", () => {
    const plain = (value: number): boolean => value > 1;
    expect(at(plain, FILTER_NEXT_CALLED)).toBe(plain);
  });

  it("hands each method of filter its own line", () => {
    const calls: Location[] = [];
    const even = tracking(recordingOne(calls, (value: number) => value % 2 === 0));
    const filtered = new FilterIter(new ArrayIter([1, 2, 3, 4]), even);
    filtered.next();
    filtered.nextBack();
    expect(calls).toEqual([placed(FILTER_NEXT_CALLED), placed(FILTER_NEXT_CALLED), placed(FILTER_NEXT_BACK_CALLED)]);
    calls.length = 0;
    new FilterIter(new ArrayIter([1, 2]), even).fold(0, (sum, value) => sum + value);
    expect(calls).toEqual([placed(FILTER_FOLD_CALLED), placed(FILTER_FOLD_CALLED)]);
    calls.length = 0;
    expect(new FilterIter(new ArrayIter([1, 2]), even).count()).toBe(1);
    expect(calls).toEqual([placed(FILTER_COUNT_CALLED), placed(FILTER_COUNT_CALLED)]);
  });

  it("hands a filter collected in place the line of its try_fold", () => {
    const calls: Location[] = [];
    const even = tracking(recordingOne(calls, (value: number) => value % 2 === 0));
    const layout = { size: 1, align: 1, copy: true, freeze: true, dropFree: true, name: "u8", identity: UNREAD_IDENTITY };
    const values: number[] = Vec.withCapacity(2, layout);
    Vec.extend(values, [1, 2]);
    expect(collectVec(new FilterIter(Vec.intoIter(values), even), undefined, layout)).toEqual([2]);
    expect(calls).toEqual([placed(FILTER_TRY_FOLD_CALLED), placed(FILTER_TRY_FOLD_CALLED)]);
  });

  it("hands a map of a vector of copies collected in place the line of its read by position", () => {
    const calls: Location[] = [];
    const doubled = tracking(recordingOne(calls, (value: number) => value * 2));
    const layout = { size: 1, align: 1, copy: true, freeze: true, dropFree: true, name: "u8", identity: UNREAD_IDENTITY };
    const values: number[] = Vec.withCapacity(2, layout);
    Vec.extend(values, [1, 2]);
    expect(collectVec(new MapIter(Vec.intoIter(values, undefined, "positional"), doubled), undefined, layout)).toEqual([2, 4]);
    expect(calls).toEqual([placed(MAP_ITEM_CLOSURE_CALL), placed(MAP_ITEM_CLOSURE_CALL)]);
  });

  it("hands one called plainly the line of map's call", () => {
    const calls: Location[] = [];
    const even = tracking(recordingOne(calls, (value: number) => value % 2 === 0));
    expect(even(2)).toBe(true);
    expect(calls).toEqual([placed(MAP_CLOSURE_CALL)]);
  });

  it("hands skip_while and repeat_with their lines", () => {
    const calls: Location[] = [];
    const small = tracking(recordingOne(calls, (value: number) => value < 2));
    new SkipWhileIter(new ArrayIter([1, 2]), small).next();
    expect(calls).toEqual([placed(SKIP_WHILE_NEXT_CALLED), placed(SKIP_WHILE_NEXT_CALLED)]);
    calls.length = 0;
    new RepeatWith(tracking(recording(calls, () => 1))).next();
    expect(calls).toEqual([placed(REPEAT_WITH_NEXT_CALLED)]);
  });

  it("folds and counts take_while, map_while and scan through their try_fold", () => {
    const calls: Location[] = [];
    const small = tracking(recordingOne(calls, (value: number) => value < 2));
    expect(new TakeWhileIter(new ArrayIter([1, 2, 3]), small).fold(0, (sum, value) => sum + value)).toBe(1);
    expect(calls).toEqual([placed(TAKE_WHILE_TRY_FOLD_CALLED), placed(TAKE_WHILE_TRY_FOLD_CALLED)]);
    calls.length = 0;
    expect(new TakeWhileIter(new ArrayIter([1, 2, 3]), small).count()).toBe(1);
    expect(calls).toEqual([placed(TAKE_WHILE_TRY_FOLD_CALLED), placed(TAKE_WHILE_TRY_FOLD_CALLED)]);
    calls.length = 0;
    const halved = tracking(recordingOne(calls, (value: number) => (value < 3 ? value : null)));
    expect(new MapWhileIter(new ArrayIter([1, 2, 3]), halved).count()).toBe(2);
    expect(calls).toEqual([
      placed(MAP_WHILE_TRY_FOLD_CALLED),
      placed(MAP_WHILE_TRY_FOLD_CALLED),
      placed(MAP_WHILE_TRY_FOLD_CALLED),
    ]);
    calls.length = 0;
    const kept = tracking(recordingTwo(calls, (_state: number, value: number) => (value < 2 ? value : null)));
    expect(new ScanIter(new ArrayIter([1, 2]), 0, kept, (state) => state.v).fold(0, (sum, value) => sum + value)).toBe(1);
    expect(calls).toEqual([placed(SCAN_TRY_FOLD_CALLED), placed(SCAN_TRY_FOLD_CALLED)]);
  });

  it("hands a chain's first part and an array's fold their lines", () => {
    const calls: Location[] = [];
    const add = tracking(recordingTwo(calls, (sum: number, value: number) => sum + value));
    expect(new ChainIter(new ArrayIter([1]), new ArrayIter([2])).fold(0, add)).toBe(3);
    expect(calls).toEqual([placed(CHAIN_FOLD_FIRST_CALLED), placed(ARRAY_FOLD_CALLED)]);
  });

  it("hands the binary search's loop and end their lines", () => {
    const calls: Location[] = [];
    const compare = tracking(recordingOne(calls, ordering));
    expect(binarySearchBy([1, 2, 3], compare)).toEqual({ ok: true, value: 1 });
    expect(calls).toEqual([
      placed(BINARY_SEARCH_BY_LOOP_CALLED),
      placed(BINARY_SEARCH_BY_LOOP_CALLED),
      placed(BINARY_SEARCH_BY_END_CALLED),
    ]);
  });

  it("hands dedup_by its first loop's line until a duplicate, then the second's", () => {
    const calls: Location[] = [];
    const values = [1, 2, 2, 3];
    dedupBy(values, tracking(recordingTwo(calls, (left: Ref<number>, right: Ref<number>) => left.v === right.v)));
    expect(values).toEqual([1, 2, 3]);
    expect(calls).toEqual([placed(DEDUP_BY_FIRST_CALLED), placed(DEDUP_BY_FIRST_CALLED), placed(DEDUP_BY_REST_CALLED)]);
  });

  it("hands a deque's retain_mut its front loop's line, then its back loop's", () => {
    const calls: Location[] = [];
    const deque = dequeFrom([1, 2, 3]);
    retainMut(deque, tracking(recordingOne(calls, (value: Ref<number>) => value.v !== 2)));
    expect(calls).toEqual([placed(DEQUE_RETAIN_MUT_FRONT_CALLED), placed(DEQUE_RETAIN_MUT_FRONT_CALLED), placed(DEQUE_RETAIN_MUT_BACK_CALLED)]);
  });

  it("hands every call the line of the FnMut method it goes through", () => {
    const traits: Location[] = [];
    const tracked = tracking((value: number, _caller: Location, traitCaller: Location): boolean => {
      traits.push(traitCaller);
      return value > 0;
    });
    new FilterIter(new ArrayIter([1]), tracked).next();
    expect(traits).toEqual([placed(FN_MUT_CALL_MUT)]);
  });
});

describe("a tracked closure another crate's generic code is handed", () => {
  beforeEach(() => { setStdPlacement(placed); });
  afterEach(() => { setStdPlacement(() => TEST_LOCATION); });

  /** A tracked closure as generic code holds it, whose locations are trailing and optional. */
  function held<A, R>(calls: Location[], body: (argument: A) => R): (argument: A, caller?: Location, traitCaller?: Location) => R {
    return (argument, caller) => {
      if (caller !== undefined) calls.push(caller);
      return body(argument);
    };
  }

  it("is handed the one line the library calls it from, which a closure that tracks nothing is not", () => {
    const calls: Location[] = [];
    const marked = tracked(held(calls, (value: number) => value + 1));
    const line = placed(MAP_CLOSURE_CALL);
    expect(located(marked, line, placed(FN_ONCE_CALL_ONCE))(1)).toBe(2);
    expect(calls).toEqual([line]);
    const plain = (value: number): number => value * 2;
    expect(located(plain, line, placed(FN_ONCE_CALL_ONCE))).toBe(plain);
  });

  it("is sited by the library's own calls once it is marked", () => {
    const calls: Location[] = [];
    const marked = tracked(held(calls, (value: number) => value > 1));
    new FilterIter(new ArrayIter([1, 2]), marked).next();
    expect(calls).toEqual([placed(FILTER_NEXT_CALLED), placed(FILTER_NEXT_CALLED)]);
  });

  it("reports, behind a borrow, the line of the borrow's impl of the trait it is called through", () => {
    expect(forwarded(placed(FN_CALL), true)).toEqual(placed(FN_REF_CALL));
    expect(forwarded(placed(FN_MUT_CALL_MUT), true)).toEqual(placed(FN_REF_CALL_MUT));
    expect(forwarded(placed(FN_ONCE_CALL_ONCE), true)).toEqual(placed(FN_REF_CALL_ONCE));
    expect(forwarded(placed(FN_MUT_CALL_MUT), false)).toEqual(placed(FN_MUT_REF_CALL_MUT));
    expect(forwarded(placed(FN_ONCE_CALL_ONCE), false)).toEqual(placed(FN_MUT_REF_CALL_ONCE));
    expect(() => forwarded(placed(MAP_CLOSURE_CALL), true)).toThrow("called through no function trait");
  });
});
