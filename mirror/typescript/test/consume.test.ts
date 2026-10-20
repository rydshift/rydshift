import { describe, expect, it } from "vitest";
import { consume } from "../src/iter/consume.ts";
import { fromRecord } from "../src/iter/sources.ts";

describe("consume, as an extend takes what it is handed", () => {
  it("drops an iterator once it has given every value", () => {
    const log: string[] = [];
    const counting = fromRecord({ left: 2 }, { next: (state) => (state.left > 0 ? state.left-- : null) }, () => log.push("dropped"));
    const seen: number[] = [];
    consume(counting, (value) => seen.push(value));
    expect(seen).toEqual([2, 1]);
    expect(log).toEqual(["dropped"]);
  });

  it("drops an iterator as a panic unwinds out of it", () => {
    const log: string[] = [];
    const failing = fromRecord({}, { next: () => { throw new Error("no value"); } }, () => log.push("dropped"));
    expect(() => consume(failing, () => undefined)).toThrow("no value");
    expect(log).toEqual(["dropped"]);
  });

  it("iterates an array as it is", () => {
    const seen: number[] = [];
    consume([3, 4], (value) => seen.push(value));
    expect(seen).toEqual([3, 4]);
  });
});
