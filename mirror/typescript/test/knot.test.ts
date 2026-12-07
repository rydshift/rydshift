import { describe, expect, it } from "vitest";
import { knot } from "../src/lang/knot.ts";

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
});
