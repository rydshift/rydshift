// The runtime's sorts, selection and binary heap against Rust's own: every case the native
// oracle (`src/bin/sort_oracle/`) ran is run again here, and each must compare the same elements
// in the same order, end the same way, and leave every element where Rust left it.
// The standard library's panic locations are set, as a program's root module sets them.
import "../../../mirror/typescript/test/setup.ts";
import { BinaryHeap, Vec } from "../../../mirror/typescript/src/index.ts";
import { RustPanic } from "../../../mirror/typescript/src/lang/panic.ts";
import type { BinaryHeap as Heap } from "../../../mirror/typescript/src/collections/binary-heap/binary-heap.ts";
import { compare, finish } from "./compare.ts";
import { Comparisons, FNV_OFFSET, FNV_PRIME, KEY_CALL, KEY_DROP, type Element } from "./comparisons.ts";

function joined(values: readonly number[]): string {
  return values.join(",");
}

function summary(values: readonly number[]): string {
  if (values.length <= 300) return joined(values);
  let hash = FNV_OFFSET;
  for (const value of values) hash = Math.imul(hash ^ value, FNV_PRIME) >>> 0;
  return `#${hash}`;
}

function ended(run: () => string): string {
  try {
    return run();
  } catch (error) {
    if (error instanceof RustPanic) return `panic:${error.message}`;
    throw error;
  }
}

function numbers(text: string): number[] {
  return text === "" ? [] : text.split(",").map(Number);
}

function sortCase(fields: readonly string[], sets: readonly number[][]): string {
  const [, set, , size, copy, freeze, operation = "", mode = ""] = fields;
  const keys = sets[Number(set)] ?? [];
  const layout = { size: Number(size), copy: copy === "true", freeze: freeze === "true" };
  const values: Element[] = keys.map((key, id) => ({ key, id }));
  const comparisons = new Comparisons(mode);
  const [name, argument, second] = operation.split(":");
  const outcome = ended(() => {
    switch (name) {
      case "stable":
        Vec.sort(values, comparisons.record, layout);
        return "ok";
      case "unstable":
        Vec.sortUnstable(values, comparisons.record, layout);
        return "ok";
      case "select":
        Vec.selectNthUnstableObjects(values, Number(argument), comparisons.record, layout);
        return "ok";
      case "is_sorted":
        return String(Vec.isSorted(values, comparisons.record));
      case "cached":
        Vec.sortByCachedKey(
          values,
          (value: Element) => {
            comparisons.log(KEY_CALL);
            comparisons.log(value.id);
            return { key: value.key, id: value.id };
          },
          comparisons.record,
          { size: Number(argument), copy: false, freeze: true },
          { size: Number(second), copy: false, freeze: true },
          (key: Element) => {
            comparisons.log(KEY_DROP);
            comparisons.log(key.id);
          },
        );
        return "ok";
      default:
        throw new Error(`no operation ${operation}`);
    }
  });
  return `${outcome}\t${comparisons.calls}\t${comparisons.hash}\t${summary(values.map((value) => value.id))}`;
}

function heapCase(fields: readonly string[]): string {
  const [, mode = "", start = "", script = ""] = fields;
  const comparisons = new Comparisons(mode);
  let nextId = 0;
  const made = (key: number): Element => ({ key, id: nextId++ });
  const initial = numbers(start.slice("from:".length)).map(made);
  let heap: Heap<Element> = BinaryHeap.new(comparisons.record);
  const layout = (): string => joined(heap.values.map((value) => value.id));
  const trace: string[] = [];
  const given = (value: Element | null): string => value === null ? "none" : String(value.id);
  let outcome = "ok";
  try {
    heap = BinaryHeap.from(initial, comparisons.record);
    trace.push(layout());
    for (const step of script === "" ? [] : script.split(" ")) {
      const [name, argument = ""] = step.split(":");
      let result = "";
      if (name === "push") BinaryHeap.push(heap, made(Number(argument)));
      else if (name === "pop") result = given(BinaryHeap.pop(heap));
      else if (name === "peek") result = given(BinaryHeap.peek(heap));
      else if (name === "retain") BinaryHeap.retain(heap, (value: Element) => value.key % 3 !== Number(argument));
      else if (name === "extend") BinaryHeap.extend(heap, numbers(argument).map(made));
      else if (name === "append") {
        const other = BinaryHeap.from(numbers(argument).map(made), comparisons.record);
        BinaryHeap.append(heap, other);
      } else if (name === "sorted") {
        const taken = heap;
        heap = BinaryHeap.new(comparisons.record);
        result = joined(BinaryHeap.intoSortedVec(taken).map((value) => value.id));
      } else throw new Error(`no step ${step}`);
      trace.push(`${result}|${layout()}`);
    }
  } catch (error) {
    if (!(error instanceof RustPanic)) throw error;
    outcome = `panic:${error.message}|${layout()}`;
  }
  return `${outcome}\t${comparisons.calls}\t${comparisons.hash}\t${trace.join(";")}`;
}

const oracle = new URL("../../../target/release/sort_oracle", import.meta.url);
const output = await new Deno.Command(oracle, { stdout: "piped", stderr: "inherit" }).output();
if (!output.success) throw new Error(`the sort oracle failed with ${output.code}`);
const sets: number[][] = [];
let cases = 0;
for (const line of new TextDecoder().decode(output.stdout).split("\n")) {
  if (line === "") continue;
  const fields = line.split("\t");
  const kind = fields[0];
  if (kind === "keys") {
    sets.push(numbers(fields[1] ?? ""));
    continue;
  }
  cases += 1;
  if (kind === "sort") {
    compare(`${fields[2]} ${fields[6]} ${fields[7]} keys#${fields[1]}`, fields.slice(8).join("\t"), sortCase(fields, sets));
  } else if (kind === "heap") {
    compare(`heap ${fields.slice(1, 4).join(" ")}`, fields.slice(4).join("\t"), heapCase(fields));
  } else throw new Error(`the oracle wrote a line of no kind: ${line.slice(0, 80)}`);
}
console.log(`${cases} cases`);
finish("sort and heap");
