import { panic } from "../lang/panic.ts";

export class SliceMut<T> implements Iterable<T> {
  constructor(
    readonly array: T[],
    readonly start: number,
    readonly end: number,
  ) {
    if (end > array.length) {
      panic(
        `range end index ${end} out of range for slice of length ${array.length}`,
      );
    }
    if (start > end) panic(`slice index starts at ${start} but ends at ${end}`);
  }

  get length(): number {
    return this.end - this.start;
  }
  [Symbol.iterator](): Iterator<T> {
    return this.array.slice(this.start, this.end)[Symbol.iterator]();
  }
}
