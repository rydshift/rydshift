// What the replays of the native oracles share: the comparisons every element of a case answers
// with, as `src/oracle/comparisons.rs` makes them, and what the case saw of them.
import type { Ordering } from "../../../mirror/typescript/src/cmp/index.ts";
import type { PartialOrd } from "../../../mirror/typescript/src/lang/traits.ts";
import { panic } from "../../../mirror/typescript/src/lang/panic.ts";

export const FNV_OFFSET = 0x811c9dc5;
export const FNV_PRIME = 0x01000193;
export const KEY_CALL = 0xffffffff;
export const KEY_DROP = 0xfffffffe;

export interface Element {
  readonly key: number;
  readonly id: number;
}

/** What a case's comparisons saw, as `comparisons.rs` keeps it. */
export class Comparisons {
  calls = 0;
  hash = FNV_OFFSET;
  private state = 1;
  private readonly answer: (left: Element, right: Element) => Ordering | null;

  constructor(mode: string) {
    const [kind, value] = mode.split(":");
    const number = Number(value);
    const keys = (left: Element, right: Element): Ordering =>
      left.key < right.key ? "Less" : left.key > right.key ? "Greater" : "Equal";
    if (kind === "random") {
      this.state = number;
      const answers: readonly Ordering[] = ["Less", "Equal", "Greater"];
      this.answer = () => answers[this.random() % 3] ?? "Equal";
    } else if (kind === "panic") {
      this.answer = (left, right) => {
        if (this.calls === number) panic("comparator panic");
        return keys(left, right);
      };
    } else this.answer = keys;
  }

  log(value: number): void {
    this.hash = Math.imul(this.hash ^ value, FNV_PRIME) >>> 0;
  }

  private random(): number {
    let state = this.state;
    state = (state ^ (state << 13)) >>> 0;
    state = (state ^ (state >>> 17)) >>> 0;
    state = (state ^ (state << 5)) >>> 0;
    this.state = state;
    return state;
  }

  /** One comparison of `left` with `right`, counted and logged, as the mode answers it. */
  compare(left: Element, right: Element): Ordering | null {
    this.calls += 1;
    this.log(left.id);
    this.log(right.id);
    return this.answer(left, right);
  }

  readonly record: PartialOrd<Element> = {
    partialCmp: (left, right) => this.compare(left, right),
  };
}
