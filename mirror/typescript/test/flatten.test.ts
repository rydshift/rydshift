import { describe, expect, it } from "vitest";
import { flatten } from "../src/iter/adapters.ts";
import { collectVec } from "../src/iter/collect.ts";
import { fromRecord, of } from "../src/iter/sources.ts";

describe("flatten and flat_map, as Rust's FlattenCompat", () => {
  /** An inner iterator of the program's that says when it is dropped. */
  const counted = (name: string, values: number[], log: string[]) =>
    fromRecord({ values }, { next: (state) => state.values.shift() ?? null }, () => log.push(`drop ${name}`));

  it("drops each inner iterator once it ends, before taking the next", () => {
    const log: string[] = [];
    const flat = flatten(of([counted("a", [1], log), counted("b", [2], log)]), "keeps");
    expect(flat.next()).toBe(1);
    expect(log).toEqual([]);
    expect(flat.next()).toBe(2);
    expect(log).toEqual(["drop a"]);
    expect(flat.next()).toBeNull();
    expect(log).toEqual(["drop a", "drop b"]);
  });

  it("takes from the back iterator's front once the source ends", () => {
    const flat = flatten(of([[1, 2], [3, 4]]), "keeps");
    expect(flat.nextBack()).toBe(4);
    expect(collectVec(flat)).toEqual([1, 2, 3]);
  });

  it("drops a source that is not fused once it ends, and keeps one that is", () => {
    const log: string[] = [];
    const source = () => fromRecord({ left: 1 }, { next: (state) => (state.left-- > 0 ? [7] : null) }, () => log.push("drop source"));
    const dropping = flatten(source(), "drops");
    expect(collectVec(dropping)).toEqual([7]);
    expect(log).toEqual(["drop source"]);
    expect(dropping.source).toBeNull();
    const keeping = flatten(source(), "keeps");
    expect(collectVec(keeping)).toEqual([7]);
    expect(keeping.source).not.toBeNull();
  });
});
