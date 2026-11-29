// The runtime's `BTreeMap` and `BTreeSet` against Rust's own: every case the native oracle
// (`src/bin/btree_oracle/`) ran is run again here, and each must give the same results, compare
// the same keys in the same order, drop the same values in the same order, end the same way and
// hold the same keys. Which keys a search compares follows the shape of the tree, so a tree that
// compares as Rust's does has Rust's shape.
// The standard library's panic locations are set, as a program's root module sets them.
import "../../../mirror/typescript/test/setup.ts";
import { BTreeMap, BTreeSet } from "../../../mirror/typescript/src/index.ts";
import type { BTreeMap as Map } from "../../../mirror/typescript/src/collections/btree-map/btree-map.ts";
import type { BTreeSet as Set } from "../../../mirror/typescript/src/collections/btree-set/btree-set.ts";
import type { Ord, PartialEq, PartialOrd } from "../../../mirror/typescript/src/lang/traits.ts";
import type { RangeBounds } from "../../../mirror/typescript/src/ops/range.ts";
import type { EntryDrops } from "../../../mirror/typescript/src/collections/entry-drops.ts";
import { RustPanic, unwinding, withCleanup } from "../../../mirror/typescript/src/lang/panic.ts";
import { dropEach } from "../../../mirror/typescript/src/vec/element.ts";
import { compare, finish } from "./compare.ts";
import { Comparisons, FNV_OFFSET, FNV_PRIME, KEY_CALL, KEY_DROP, type Element } from "./comparisons.ts";

/** What a value's drop adds to its id, as `keys.rs` has it. */
const VALUE = 500_000;
/** The id of a key a case searches with. */
const SEARCH = 1_000_000;

interface Value {
  readonly id: number;
}

function summary(values: readonly number[]): string {
  if (values.length <= 300) return values.join(",");
  let hash = FNV_OFFSET;
  for (const value of values) hash = Math.imul(hash ^ value, FNV_PRIME) >>> 0;
  return `#${hash}`;
}

/** The records a case's keys compare by, and the drops it logs. */
class Records {
  readonly ord: Ord<Element>;
  readonly order: PartialOrd<Element>;
  readonly eq: PartialEq<Element>;
  readonly drops: EntryDrops<Element, Value>;
  readonly dropKey: (key: Element) => void;
  readonly dropValue: (value: Value) => void;

  constructor(readonly comparisons: Comparisons) {
    const ordering = (left: Element, right: Element) => {
      const answer = comparisons.compare(left, right);
      if (answer === null) throw new Error("a case's comparison gave no ordering");
      return answer;
    };
    this.ord = { cmp: ordering };
    this.order = { partialCmp: ordering };
    this.eq = { eq: (left, right) => ordering(left, right) === "Equal" };
    this.dropKey = (key) => {
      comparisons.log(KEY_DROP);
      comparisons.log(key.id);
    };
    this.dropValue = (value) => {
      comparisons.log(KEY_DROP);
      comparisons.log(value.id + VALUE);
    };
    this.drops = { key: this.dropKey, value: this.dropValue };
  }
}

function search(key: number): Element {
  return { key, id: SEARCH };
}

function pairsOf(text: string): [number, number][] {
  if (text === "") return [];
  return text.split(";").map((pair): [number, number] => {
    const [key, id] = pair.split(":").map(Number);
    return [key ?? 0, id ?? 0];
  });
}

function rangeOf(text: string): RangeBounds<Element> {
  const [start = "", end = ""] = text.split(":");
  const inclusive = end.startsWith("=");
  const last = inclusive ? end.slice(1) : end;
  return {
    start: start === "" ? null : search(Number(start)),
    end: last === "" ? null : search(Number(last)),
    inclusive,
    exhausted: false,
  };
}

const LAYOUT: Record<string, { size: number; copy: boolean; freeze: boolean }> = {};

/** Runs one operation of a map case, as `maps.rs` runs it, and says what it gave. */
function mapOperation(state: { map: Map<Element, Value> }, label: string, records: Records): string {
  const code = label.charAt(0);
  const rest = label.slice(1);
  const [first = "", second = ""] = rest.split(":");
  const found = (value: Value | null) => {
    if (value === null) return "-";
    records.dropValue(value);
    return String(value.id);
  };
  const map = state.map;
  switch (code) {
    case "i":
      return found(BTreeMap.insert(map, { key: Number(first), id: Number(second) }, { id: Number(second) }, records.drops));
    case "r":
      return found(BTreeMap.remove(map, search(Number(first)), records.drops));
    case "g": {
      const value = BTreeMap.get(map, search(Number(first)));
      return value === null ? "-" : String(value.id);
    }
    case "c":
      return String(BTreeMap.containsKey(map, search(Number(first))));
    case "e": {
      const id = Number(second);
      const entry = BTreeMap.entry(map, { key: Number(first), id }, records.dropKey);
      return String(BTreeMap.orInsertWithValue(entry, () => ({ id })).id);
    }
    case "R":
      return summary(Array.from(BTreeMap.range(map, rangeOf(rest), records.order)).map(([key]) => key.id));
    case "s": {
      const split = BTreeMap.splitOff(map, search(Number(first)));
      const ids = Array.from(split).map(([key]) => key.id);
      BTreeMap.clear(split, records.drops);
      return summary(ids);
    }
    case "a": {
      const other = BTreeMap.new<Element, Value>(records.ord);
      const built = pairsOf(rest).map(([key, id]): [Element, Value] => [{ key, id }, { id }]);
      try {
        built.forEach(([key, value], index) => {
          try {
            const old = BTreeMap.insert(other, key, value, records.drops);
            if (old !== null) records.dropValue(old);
          } catch (error) {
            unwinding(error, () => dropEach(built.slice(index + 1), dropPair(records)));
            throw error;
          }
        });
      } catch (error) {
        unwinding(error, () => BTreeMap.clear(other, records.drops));
        throw error;
      }
      BTreeMap.append(map, other, records.drops);
      return String(BTreeMap.len(map));
    }
    case "k": {
      const modulus = Number(first);
      BTreeMap.retainValue(map, (key) => {
        records.comparisons.log(KEY_CALL);
        records.comparisons.log(key.id);
        return key.id % modulus !== 0;
      }, records.drops);
      return String(BTreeMap.len(map));
    }
    case "p":
    case "q": {
      const popped = code === "p" ? BTreeMap.popFirst(map) : BTreeMap.popLast(map);
      if (popped === null) return "-";
      const [key, value] = popped;
      records.dropKey(key);
      records.dropValue(value);
      return String(key.id);
    }
    case "f": {
      const built = pairsOf(rest).map(([key, id]): [Element, Value] => [{ key, id }, { id }]);
      const layout = LAYOUT["map"];
      if (layout === undefined) throw new Error("the oracle wrote no layout");
      const made = BTreeMap.from(built, records.ord, records.eq, layout, records.drops);
      BTreeMap.clear(map, records.drops);
      state.map = made;
      return String(BTreeMap.len(made));
    }
    case "l": {
      const cloned = BTreeMap.Clone<Element, Value>({ clone: (key) => ({ ...key }) }, { clone: (value) => ({ ...value }) }).clone(map);
      BTreeMap.clear(map, records.drops);
      state.map = cloned;
      return String(BTreeMap.len(cloned));
    }
    case "x":
      BTreeMap.clear(map, records.drops);
      return "0";
    default:
      throw new Error(`no map operation ${label}`);
  }
}

function dropPair(records: Records): (pair: [Element, Value]) => void {
  return ([key, value]) => withCleanup(() => records.dropKey(key), () => records.dropValue(value));
}

/** A set of `elements`, gathered as `FromIterator` gathers them. */
function gathered(text: string, records: Records): Set<Element> {
  const layout = LAYOUT["set"];
  if (layout === undefined) throw new Error("the oracle wrote no layout");
  const elements = pairsOf(text).map(([key, id]): Element => ({ key, id }));
  return BTreeSet.from(elements, records.ord, records.order, records.eq, layout, records.dropKey);
}

function setOperation(state: { set: Set<Element> }, label: string, records: Records): string {
  const code = label.charAt(0);
  const rest = label.slice(1);
  const [first = "", second = ""] = rest.split(":");
  const set = state.set;
  const ids = (elements: Iterable<Element>) => summary(Array.from(elements).map((element) => element.id));
  switch (code) {
    case "i":
      return String(BTreeSet.insert(set, { key: Number(first), id: Number(second) }, records.dropKey));
    case "r":
      return String(BTreeSet.remove(set, search(Number(first)), records.dropKey));
    case "c":
      return String(BTreeSet.contains(set, search(Number(first))));
    case "u":
    case "n":
    case "d":
    case "y":
    case "b":
    case "p":
    case "j":
    case "=": {
      const other = gathered(rest, records);
      const answer = withCleanup(() => {
        switch (code) {
          case "u":
            return ids(BTreeSet.union(set, other));
          case "n":
            return ids(BTreeSet.intersection(set, other));
          case "d":
            return ids(BTreeSet.difference(set, other));
          case "y":
            return ids(BTreeSet.symmetricDifference(set, other));
          case "b":
            return String(BTreeSet.isSubset(set, other));
          case "p":
            return String(BTreeSet.isSuperset(set, other));
          case "j":
            return String(BTreeSet.isDisjoint(set, other));
          default:
            return String(BTreeSet.PartialEq(records.eq).eq(set, other));
        }
      }, () => BTreeSet.clear(other, records.dropKey));
      return answer;
    }
    case "R":
      return ids(BTreeSet.range(set, rangeOf(`${first}:=${second}`), records.order));
    case "s": {
      const split = BTreeSet.splitOff(set, search(Number(first)));
      const answer = ids(split);
      BTreeSet.clear(split, records.dropKey);
      return answer;
    }
    case "a": {
      const other = gathered(rest, records);
      withCleanup(() => BTreeSet.append(set, other, records.dropKey), () => BTreeSet.clear(other, records.dropKey));
      return String(BTreeSet.len(set));
    }
    case "k": {
      const modulus = Number(first);
      BTreeSet.retain(set, (element) => {
        records.comparisons.log(KEY_CALL);
        records.comparisons.log(element.id);
        return element.id % modulus !== 0;
      }, records.dropKey);
      return String(BTreeSet.len(set));
    }
    case "P": {
      const popped = BTreeSet.popFirst(set);
      if (popped === null) return "-";
      records.dropKey(popped);
      return String(popped.id);
    }
    case "f": {
      const made = gathered(rest, records);
      BTreeSet.clear(set, records.dropKey);
      state.set = made;
      return String(BTreeSet.len(made));
    }
    default:
      throw new Error(`no set operation ${label}`);
  }
}

/** Runs a case's operations until one panics, then drops what is held, as `run` does. */
function runCase(kind: string, mode: string, labels: readonly string[]): string {
  const comparisons = new Comparisons(mode);
  const records = new Records(comparisons);
  const given: string[] = [];
  let outcome = "ok";
  let held: number[];
  if (kind === "map") {
    const state = { map: BTreeMap.new<Element, Value>(records.ord) };
    for (const label of labels) {
      try {
        given.push(mapOperation(state, label, records));
      } catch (error) {
        if (!(error instanceof RustPanic)) throw error;
        outcome = `panic:${error.message}`;
        break;
      }
    }
    held = Array.from(state.map).map(([key]) => key.id);
    BTreeMap.clear(state.map, records.drops);
  } else {
    const state = { set: BTreeSet.new<Element>(records.ord) };
    for (const label of labels) {
      try {
        given.push(setOperation(state, label, records));
      } catch (error) {
        if (!(error instanceof RustPanic)) throw error;
        outcome = `panic:${error.message}`;
        break;
      }
    }
    held = Array.from(state.set).map((element) => element.id);
    BTreeSet.clear(state.set, records.dropKey);
  }
  return `${given.join(",")}|${comparisons.calls}|${comparisons.hash}|${held.join(",")}|${outcome}`;
}

const oracle = new URL("../../../target/release/btree_oracle", import.meta.url);
const output = await new Deno.Command(oracle, { stdout: "piped", stderr: "inherit" }).output();
if (!output.success) throw new Error(`the B-tree oracle failed with ${output.code}`);
let cases = 0;
for (const line of new TextDecoder().decode(output.stdout).split("\n")) {
  if (line === "") continue;
  const fields = line.split("|");
  const [kind = "", mode = "", operations = ""] = fields;
  if (kind === "layout") {
    LAYOUT["map"] = { size: Number(mode), copy: false, freeze: true };
    LAYOUT["set"] = { size: Number(operations), copy: false, freeze: true };
    continue;
  }
  cases += 1;
  const labels = operations === "" ? [] : operations.split(",");
  compare(`${kind} ${mode} case#${cases}`, fields.slice(3).join("|"), runCase(kind, mode, labels));
}
console.log(`${cases} cases`);
finish("B-tree");
