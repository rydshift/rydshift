import { describe, expect, it, vi } from "vitest";
import type { Default, Hash, PartialEq } from "../src/lang/traits.ts";
import type { OptionType } from "../src/option/index.ts";
import { some } from "../src/option/option.ts";
import { panic, RustPanic } from "../src/lang/panic.ts";
import { Iter, isDoubleEnded } from "../src/iter/iter.ts";
import { fromRecord } from "../src/iter/sources.ts";
import { HashMap, type HashMapType } from "../src/index.ts";
import { capacity, drain, insert, iter, len, newHashMap, withHasher } from "../src/collections/hash-map/hash-map.ts";
import { extend } from "../src/collections/hash-map/extend.ts";
import {
  capacity as capacityHashSet,
  drain as drainHashSet,
  extend as extendHashSet,
  insert as insertHashSet,
  len as lenHashSet,
  newHashSet,
} from "../src/collections/hash-set/hash-set.ts";
import { WIDE } from "../src/collections/hash-map/raw/group.ts";
import { type BuildHasherDefault, BuildHasherBuildHasherDefault, newBuildHasherDefault } from "../src/hash/build.ts";
import { newDefaultHasher } from "../src/hash/sip.ts";
import { writeI32 as writeI32Hasher } from "../src/hash/hash.ts";

const NumberEq: PartialEq<number> = { eq: (left, right) => left === right };
const NumberHash: Hash<number> = {
  primitiveKey: true,
  hash: (value, state) => writeI32Hasher(state, value),
};

/** A key the map hashes, whose hash panics when its id is negative. */
type Key = { readonly id: number };
let hashes = 0;
const KeyHash: Hash<Key> = {
  hash: (key, state) => {
    hashes += 1;
    if (key.id < 0) panic(`hash of ${key.id}`);
    return writeI32Hasher(state, key.id);
  },
};
const KeyEq: PartialEq<Key> = { eq: (left, right) => left.id === right.id };

/** What drops a map's keys and values, writing each to `log`. */
function logging(log: string[]): { key: (key: Key) => void; value: (value: string) => void } {
  return { key: (key) => log.push(`key ${key.id}`), value: (value) => log.push(value) };
}

/** Runs `run` with the process's abort throwing in place of ending the test's process. */
function aborting(run: () => void): undefined {
  const aborted = vi.spyOn(process, "abort").mockImplementation(() => {
    throw new Error("the process aborted");
  });
  const errors = vi.spyOn(process.stderr, "write").mockImplementation(() => true);
  try {
    expect(run).toThrow("the process aborted");
    expect(aborted).toHaveBeenCalledTimes(1);
  } finally {
    aborted.mockRestore();
    errors.mockRestore();
  }
  return undefined;
}

/** A map whose hasher a program sees, which keeps its entries where Rust's table does. */
function probedMap(): HashMapType<number, string, BuildHasherDefault> {
  return withHasher<number, string, BuildHasherDefault>(newBuildHasherDefault(),NumberHash, NumberEq, BuildHasherBuildHasherDefault(newDefaultHasher), undefined, WIDE);
}

/** Drains `map` of four entries, the drop of the second panicking: the map is left no buckets. */
function forsakenBy<S>(map: HashMapType<number, string, S>): undefined {
  for (const key of [1, 2, 3, 4]) insert(map, key, String(key));
  const order = Array.from(iter(map), ([key]) => key);
  const dropped: number[] = [];
  const drained = drain(map, ([key]) => {
    dropped.push(key);
    if (key === order[1]) panic("entry's drop");
  });
  expect(drained.next()).toEqual([order[0], String(order[0])]);
  expect(() => drained.drop()).toThrow(new RustPanic("entry's drop"));
  expect(dropped).toEqual([order[1]]);
  expect(len(map)).toBe(0);
  expect(capacity(map)).toBe(0);
  insert(map, 5, "5");
  expect(Array.from(iter(map))).toEqual([[5, "5"]]);
  return undefined;
}

/** An iterator whose own `fold` says it ran, as an adapter that overrides it does. */
class Folding extends Iter<[number, string]> {
  constructor(readonly log: string[], readonly left: [number, string][]) {
    super();
  }
  next(): OptionType<[number, string]> {
    this.log.push("next");
    const entry = this.left.shift();
    return entry === undefined ? null : some(entry);
  }
  override sizeHint(): [number, OptionType<number>] {
    return [this.left.length, some(this.left.length)];
  }
  override fold<A>(initial: A, folder: (accumulated: A, value: [number, string]) => A): A {
    this.log.push("fold");
    let accumulated = initial;
    for (const entry of this.left.splice(0)) accumulated = folder(accumulated, entry);
    return accumulated;
  }
}

/** The keys of what `source` gives, folded through its fold, as `map` folds. */
class Keys extends Iter<number> {
  constructor(readonly source: Folding) {
    super();
  }
  next(): OptionType<number> {
    const entry = this.source.next();
    return entry === null ? null : some(entry[0]);
  }
  override sizeHint(): [number, OptionType<number>] {
    return this.source.sizeHint();
  }
  override fold<A>(initial: A, folder: (accumulated: A, value: number) => A): A {
    return this.source.fold(initial, (accumulated, [key]) => folder(accumulated, key));
  }
}

describe("a hash map's insert, as a panic unwinds its frame", () => {
  it("drops the value, then the key, when the key's hash panics", () => {
    const log: string[] = [];
    const map = newHashMap<Key, string>(KeyHash, KeyEq, undefined, WIDE);
    expect(() => insert(map, { id: -1 }, "value", logging(log))).toThrow(new RustPanic("hash of -1"));
    expect(log).toEqual(["value", "key -1"]);
    expect(len(map)).toBe(0);
  });

  it("aborts when the value's drop panics there, and never drops the key", () => {
    const log: string[] = [];
    const map = newHashMap<Key, string>(KeyHash, KeyEq, undefined, WIDE);
    const drops = {
      key: (key: Key) => log.push(`key ${key.id}`),
      value: (value: string) => {
        log.push(value);
        panic("value's drop");
      },
    };
    aborting(() => insert(map, { id: -1 }, "value", drops));
    expect(log).toEqual(["value"]);
  });
});

describe("a hash map's drain, as hashbrown's", () => {
  it("is exact in size, and neither TrustedLen nor double-ended", () => {
    const map = newHashMap<number, string>(NumberHash, NumberEq, undefined, WIDE);
    insert(map, 1, "one");
    insert(map, 2, "two");
    const drained = drain(map);
    expect(drained.trustedLen).toBe(false);
    expect(isDoubleEnded(drained)).toBe(false);
    expect(drained.sizeHint()).toEqual([2, 2]);
    expect(drained.len()).toBe(2);
    expect(drained.next()).toEqual([1, "one"]);
    expect(drained.len()).toBe(1);
  });

  it("drops what it still holds, and leaves the map its room", () => {
    const dropped: number[] = [];
    const map = newHashMap<number, string>(NumberHash, NumberEq, undefined, WIDE);
    for (const key of [1, 2, 3]) insert(map, key, String(key));
    const room = capacity(map);
    const drained = drain(map, ([key]) => dropped.push(key));
    expect(drained.next()).toEqual([1, "1"]);
    drained.drop();
    expect(dropped).toEqual([2, 3]);
    expect(len(map)).toBe(0);
    expect(capacity(map)).toBe(room);
  });

  it("stops at a drop that panics, and leaves the map no buckets", () => {
    forsakenBy(newHashMap<number, string>(NumberHash, NumberEq, undefined, WIDE));
    forsakenBy(probedMap());
  });

  it("does the same for a set", () => {
    const dropped: number[] = [];
    const set = newHashSet(NumberHash, NumberEq, undefined, WIDE);
    for (const value of [1, 2, 3]) insertHashSet(set, value);
    const drained = drainHashSet(set, (value) => {
      dropped.push(value);
      if (value === 2) panic("element's drop");
    });
    expect(drained.trustedLen).toBe(false);
    expect(() => drained.drop()).toThrow(new RustPanic("element's drop"));
    expect(dropped).toEqual([1, 2]);
    expect(lenHashSet(set)).toBe(0);
    expect(capacityHashSet(set)).toBe(0);
  });
});

describe("a vacant entry whose value panics as it is made", () => {
  it("is dropped, and its key with it", () => {
    const dropped: number[] = [];
    const dropKey = (key: number) => dropped.push(key);
    const map = newHashMap<number, string>(NumberHash, NumberEq, undefined, WIDE);
    expect(() => HashMap.orInsertWith(HashMap.entry(map, 1, { key: dropKey }), () => panic("producer")))
      .toThrow(new RustPanic("producer"));
    const asked: number[] = [];
    expect(() =>
      HashMap.orInsertWithKey(HashMap.entry(map, 2, { key: dropKey }), (key) => {
        asked.push(key);
        return panic("producer of the key");
      })
    ).toThrow(new RustPanic("producer of the key"));
    const failing: Default<string> = { default: () => panic("default") };
    expect(() => HashMap.orDefaultValue(HashMap.entry(map, 3, { key: dropKey }), failing))
      .toThrow(new RustPanic("default"));
    expect(asked).toEqual([2]);
    expect(dropped).toEqual([1, 2, 3]);
    expect(len(map)).toBe(0);
  });

  it("is never made of an occupied entry, whose producer never runs", () => {
    const dropped: number[] = [];
    const map = newHashMap<number, string>(NumberHash, NumberEq, undefined, WIDE);
    insert(map, 1, "one");
    expect(HashMap.orInsertWithValue(HashMap.entry(map, 1, { key: (key) => dropped.push(key) }), () => panic("producer")))
      .toBe("one");
    // The key the entry was asked with is dropped as it is found occupied.
    expect(dropped).toEqual([1]);
  });
});

describe("a hash map's extend, as hashbrown's", () => {
  it("folds the iterator it is handed, which its own fold may override", () => {
    const log: string[] = [];
    const map = newHashMap<number, string>(NumberHash, NumberEq, undefined, WIDE);
    extend(map, new Folding(log, [[1, "one"], [2, "two"]]));
    expect(log).toEqual(["fold"]);
    expect(Array.from(iter(map))).toEqual([[1, "one"], [2, "two"]]);
  });

  it("drops the iterator once it is done, and as an insert panics, after the pair", () => {
    const log: string[] = [];
    const map = newHashMap<Key, string>(KeyHash, KeyEq, undefined, WIDE);
    const done = fromRecord<{ left: number }, [Key, string]>(
      { left: 2 },
      { next: (state) => (state.left > 0 ? [{ id: state.left-- }, "kept"] : null) },
      () => log.push("dropped"),
    );
    extend(map, done, logging(log));
    expect(log).toEqual(["dropped"]);
    log.length = 0;
    const failing = fromRecord<{ left: number }, [Key, string]>(
      { left: 2 },
      { next: (state) => (state.left > 0 ? [{ id: -state.left-- }, "lost"] : null) },
      () => log.push("dropped"),
    );
    expect(() => extend(map, failing, logging(log))).toThrow(new RustPanic("hash of -2"));
    expect(log).toEqual(["lost", "key -2", "dropped"]);
    expect(len(map)).toBe(2);
  });

  it("drops what a collection handed over still holds as an insert panics", () => {
    const log: string[] = [];
    const map = newHashMap<Key, string>(KeyHash, KeyEq, undefined, WIDE);
    const entries: [Key, string][] = [[{ id: 1 }, "one"], [{ id: -2 }, "two"], [{ id: 3 }, "three"]];
    expect(() => extend(map, entries, logging(log))).toThrow(new RustPanic("hash of -2"));
    expect(log).toEqual(["two", "key -2", "key 3", "three"]);
    expect(len(map)).toBe(1);
  });

  it("reserves for all a map handed over holds when it is empty, hashing each key once", () => {
    const other = newHashMap<Key, string>(KeyHash, KeyEq, undefined, WIDE);
    for (let id = 0; id < 20; id++) insert(other, { id }, String(id));
    const map = newHashMap<Key, string>(KeyHash, KeyEq, undefined, WIDE);
    hashes = 0;
    extend(map, other);
    expect(hashes).toBe(20);
    expect(len(map)).toBe(20);
  });

  it("folds what a set's extend is handed too", () => {
    const log: string[] = [];
    const set = newHashSet(NumberHash, NumberEq, undefined, WIDE);
    extendHashSet(set, new Keys(new Folding(log, [[1, "one"], [2, "two"]])));
    expect(log).toEqual(["fold"]);
    expect(lenHashSet(set)).toBe(2);
  });
});
