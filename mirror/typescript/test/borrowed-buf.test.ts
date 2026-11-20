import { describe, expect, it } from "vitest";
import {
  cursorAppend,
  cursorWithUnfilledBuf,
  cursorWritten,
  capacity,
  fromInit,
  unfilled,
} from "../src/io/borrowed-buf.ts";
import { assignInPlace } from "../src/lang/ref.ts";
import { RustPanic } from "../src/lang/panic.ts";

describe("a cursor's unfilled buffer, as Rust's lends it", () => {
  it("fills the cursor's buffer with what the buffer it lends takes", () => {
    const storage = [0, 0, 0];
    const cursor = unfilled(fromInit(storage));
    cursorAppend(cursor, [5]);
    const room = cursorWithUnfilledBuf(cursor, (inner) => {
      const before = capacity(inner);
      cursorAppend(unfilled(inner), [6]);
      return before;
    });
    expect(room).toBe(2);
    expect(cursorWritten(cursor)).toBe(2);
    expect(storage).toEqual([5, 6, 0]);
  });

  it("panics where a buffer of other elements was put in the place of the one it lent", () => {
    const cursor = unfilled(fromInit([0, 0]));
    const replace = () =>
      cursorWithUnfilledBuf(cursor, (inner) => {
        assignInPlace(inner, fromInit([0]));
      });
    expect(replace).toThrow(RustPanic);
    expect(replace).toThrow("assertion failed: core::ptr::eq(prev_ptr, buf.buf)");
    expect(cursorWritten(cursor)).toBe(0);
  });
});
