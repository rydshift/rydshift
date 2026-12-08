import { describe, expect, it } from "vitest";
import { fill, knot, unfilled } from "../src/lang/knot.ts";

interface Super { name(): string; sub: Sub }
interface Sub { kind: number; superRecord: Super }

describe("knot", () => {
  it("makes a record a record it holds refers back to", () => {
    const record = knot<Super>((itself) => ({ name: () => "blanket", sub: { kind: 3, superRecord: itself } }));
    expect(record.sub.superRecord).toBe(record);
    expect(record.sub.superRecord.name()).toBe("blanket");
    expect(record.sub.superRecord.sub.kind).toBe(3);
  });

  it("keeps what a getter reads, read where it is asked", () => {
    let reads = 0;
    const record = knot<{ readonly value: number; again: () => number }>((itself) => ({
      get value() {
        reads += 1;
        return 7;
      },
      again: () => itself.value,
    }));
    expect(reads).toBe(0);
    expect(record.again()).toBe(7);
    expect(record.value).toBe(7);
    expect(reads).toBe(2);
  });

  it("makes records that refer to one another before either is filled", () => {
    const sub = unfilled<Sub>();
    const record = unfilled<Super>();
    fill(sub, { kind: 5, superRecord: record });
    fill(record, { name: () => "pair", sub });
    expect(record.sub.superRecord).toBe(record);
    expect(sub.superRecord.name()).toBe("pair");
    expect(record.sub.kind).toBe(5);
  });
});
