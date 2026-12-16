// The searchers of Rust's `Pattern` impls, as `core::str::pattern` writes them: each steps the
// UTF-8 bytes of its haystack as Rust's does, at byte offsets, and keeps what Rust's keeps, which
// its `Debug` writes.
import { DebugChar } from "../char/char.ts";
import { debugStruct, debugTuple, fieldDebugStruct, fieldDebugTuple, finishDebugStruct, finishDebugTuple } from "../fmt/builders.ts";
import type { FmtResult, Formatter } from "../fmt/fmt.ts";
import { charIndices as charIndicesDebug, listOf } from "../iter/debug.ts";
import type { TextIter } from "../iter/iter.ts";
import { cloned, drop as dropClosure } from "../lang/closure.ts";
import type { Debug } from "../lang/traits.ts";
import { STR_PATTERN_PREDICATE_CALLED } from "../lang/std-locations.ts";
import { calledAt } from "../lang/tracked.ts";
import { Debug as DebugU64 } from "../num/integer/namespaces/u64.ts";
import { Debug as DebugU8 } from "../num/integer/namespaces/u8.ts";
import { Debug as DebugUsize } from "../num/integer/namespaces/usize.ts";
import { charIndices } from "./iterators.ts";
import { DebugStr } from "./records.ts";

const encoder = new TextEncoder();
const decoder = new TextDecoder("utf-8", { ignoreBOM: true });

/** The UTF-8 of `text`. */
export function utf8(text: string): Uint8Array {
  return encoder.encode(text);
}

/** `usize::MAX`, which a two-way search of a long period keeps as its memory. */
const USIZE_MAX = (1n << 64n) - 1n;

/** What a step of a search found: a match or a reject between two byte offsets, or nothing. */
export type SearchStep = { readonly kind: "match" | "reject"; readonly start: number; readonly end: number } | null;

/** The bytes from `start` to `end` of a searcher's haystack, as text. */
export function between(bytes: Uint8Array, start: number, end: number): string {
  return decoder.decode(bytes.subarray(start, end));
}

/** How many bytes the UTF-8 of a `char` is, by its first. */
export function width(lead: number): number {
  return lead < 0x80 ? 1 : lead < 0xe0 ? 2 : lead < 0xf0 ? 3 : 4;
}

/** Whether `offset` is where a `char` starts, or the end. */
export function isBoundary(bytes: Uint8Array, offset: number): boolean {
  const byte = bytes[offset];
  return offset >= bytes.length || byte === undefined || (byte & 0xc0) !== 0x80;
}

/**
 * `Searcher` and `ReverseSearcher`: steps from either end, where the other's steps left it. The
 * defaults of finding the next match or reject step one at a time, as Rust's do.
 */
export abstract class Searcher {
  constructor(readonly haystack: string, readonly bytes: Uint8Array) {}

  abstract next(): SearchStep;
  abstract nextBack(): SearchStep;
  abstract clone(): Searcher;
  abstract debug(formatter: Formatter): FmtResult;

  /** Drops the closure it owns, where it owns one. */
  dropPattern(): undefined {
    return undefined;
  }

  private findStep(back: boolean, kind: "match" | "reject"): [number, number] | null {
    for (;;) {
      const step = back ? this.nextBack() : this.next();
      if (step === null) return null;
      if (step.kind === kind) return [step.start, step.end];
    }
  }

  nextMatch(): [number, number] | null {
    return this.findStep(false, "match");
  }

  nextReject(): [number, number] | null {
    return this.findStep(false, "reject");
  }

  nextMatchBack(): [number, number] | null {
    return this.findStep(true, "match");
  }

  nextRejectBack(): [number, number] | null {
    return this.findStep(true, "reject");
  }
}

/** `CharSearcher`: a `char`, found by the last byte of its UTF-8, as `memchr` finds it. */
export class CharSearcher extends Searcher {
  finger = 0;
  fingerBack: number;
  readonly encoded: Uint8Array;

  constructor(haystack: string, bytes: Uint8Array, readonly needle: string) {
    super(haystack, bytes);
    this.fingerBack = bytes.length;
    this.encoded = utf8(needle);
  }

  clone(): CharSearcher {
    const copy = new CharSearcher(this.haystack, this.bytes, this.needle);
    copy.finger = this.finger;
    copy.fingerBack = this.fingerBack;
    return copy;
  }

  private encodedAt(start: number): boolean {
    if (start < 0 || start + this.encoded.length > this.bytes.length) return false;
    return this.encoded.every((byte, offset) => this.bytes[start + offset] === byte);
  }

  next(): SearchStep {
    const old = this.finger;
    const lead = this.bytes[old];
    if (old >= this.fingerBack || lead === undefined) return null;
    this.finger += width(lead);
    const character = between(this.bytes, old, this.finger);
    return { kind: character === this.needle ? "match" : "reject", start: old, end: this.finger };
  }

  nextBack(): SearchStep {
    const old = this.fingerBack;
    if (this.finger >= old) return null;
    let start = old - 1;
    while (!isBoundary(this.bytes, start)) start -= 1;
    this.fingerBack = start;
    const character = between(this.bytes, start, old);
    return { kind: character === this.needle ? "match" : "reject", start, end: old };
  }

  override nextMatch(): [number, number] | null {
    const last = this.encoded[this.encoded.length - 1];
    for (;;) {
      if (this.finger > this.fingerBack) return null;
      const index = last === undefined ? -1 : this.bytes.subarray(this.finger, this.fingerBack).indexOf(last);
      if (index < 0) {
        this.finger = this.fingerBack;
        return null;
      }
      this.finger += index + 1;
      if (this.finger >= this.encoded.length) {
        const found = this.finger - this.encoded.length;
        if (this.encodedAt(found)) return [found, this.finger];
      }
    }
  }

  override nextMatchBack(): [number, number] | null {
    const last = this.encoded[this.encoded.length - 1];
    for (;;) {
      if (this.finger > this.fingerBack) return null;
      const offset = last === undefined ? -1 : this.bytes.subarray(this.finger, this.fingerBack).lastIndexOf(last);
      if (offset < 0) {
        this.fingerBack = this.finger;
        return null;
      }
      const index = this.finger + offset;
      const shift = this.encoded.length - 1;
      if (index >= shift) {
        const found = index - shift;
        if (this.encodedAt(found)) {
          this.fingerBack = found;
          return [found, found + this.encoded.length];
        }
      }
      this.fingerBack = index;
    }
  }

  debug(formatter: Formatter): FmtResult {
    const utf8Encoded = [0, 1, 2, 3].map((index) => this.encoded[index] ?? 0);
    let builder = debugStruct(formatter, "CharSearcher");
    builder = fieldDebugStruct(builder, "haystack", this.haystack, DebugStr);
    builder = fieldDebugStruct(builder, "finger", this.finger, DebugUsize);
    builder = fieldDebugStruct(builder, "finger_back", this.fingerBack, DebugUsize);
    builder = fieldDebugStruct(builder, "needle", this.needle, DebugChar);
    builder = fieldDebugStruct(builder, "utf8_size", this.encoded.length, DebugU8);
    return finishDebugStruct(fieldDebugStruct(builder, "utf8_encoded", utf8Encoded, listOf(DebugU8)));
  }
}

/** Which of Rust's types searches by several `char`s, which their `Debug` names. */
export type ManyChars = "array" | "arrayRef" | "slice" | "predicate";

/**
 * `MultiCharEqSearcher`, through `CharArraySearcher`, `CharArrayRefSearcher`, `CharSliceSearcher`
 * and `CharPredicateSearcher`: one `char` a step from either end of what neither has passed,
 * each handed to `matches` once, as the step reaches it.
 */
export class MultiCharEqSearcher extends Searcher {
  constructor(
    haystack: string,
    bytes: Uint8Array,
    readonly matches: (character: string) => boolean,
    readonly kind: ManyChars,
    readonly needles: readonly string[],
    readonly indices: TextIter<[number, string]> = charIndices(haystack),
  ) {
    super(haystack, bytes);
  }

  clone(): MultiCharEqSearcher {
    const indices = charIndices(this.haystack);
    indices.front = this.indices.front;
    indices.back = this.indices.back;
    indices.bytesLeft = this.indices.bytesLeft;
    return new MultiCharEqSearcher(this.haystack, this.bytes, cloned(this.matches), this.kind, this.needles, indices);
  }

  override dropPattern(): undefined {
    return dropClosure(this.matches);
  }

  private step(entry: [number, string] | undefined): SearchStep {
    if (entry === undefined) return null;
    const [start, character] = entry;
    const end = start + utf8(character).length;
    // A closure that tracks its caller is handed the line of `MultiCharEq::matches`, which calls it.
    const matched = calledAt(this.matches, STR_PATTERN_PREDICATE_CALLED, character);
    return { kind: matched ? "match" : "reject", start, end };
  }

  next(): SearchStep {
    const entry = this.indices.next();
    return this.step(entry === null ? undefined : entry);
  }

  nextBack(): SearchStep {
    const entry = this.indices.nextBack();
    return this.step(entry === null ? undefined : entry);
  }

  debug(formatter: Formatter): FmtResult {
    const fields = (builder: ReturnType<typeof debugStruct>) =>
      fieldDebugStruct(fieldDebugStruct(builder, "haystack", this.haystack, DebugStr), "char_indices", this.indices, charIndicesDebug);
    if (this.kind === "predicate") return finishDebugStruct(fields(debugStruct(formatter, "CharPredicateSearcher")));
    const name = this.kind === "array" ? "CharArraySearcher" : this.kind === "arrayRef" ? "CharArrayRefSearcher" : "CharSliceSearcher";
    const inner: Debug<MultiCharEqSearcher> = {
      fmt: (searcher, written) =>
        finishDebugStruct(fields(fieldDebugStruct(debugStruct(written, "MultiCharEqSearcher"), "char_eq", searcher.needles, listOf(DebugChar)))),
    };
    return finishDebugTuple(fieldDebugTuple(debugTuple(formatter, name), this, inner));
  }
}

/** What a step of the two-way search gives: a match, a reject an early-rejecting step returns, or
 * neither where it found nothing. */
type TwoWayStep = { readonly kind: "match" | "reject"; readonly start: number; readonly end: number } | null;

/** `TwoWaySearcher`, as Rust's computes a critical factorization of the needle and steps it. */
export class TwoWaySearcher {
  critPos: number;
  critPosBack: number;
  period: number;
  byteset: bigint;
  position = 0;
  /** How much of the needle a short period knows matches; `null` for a long period, whose memory
   * is `usize::MAX`. */
  memory: number | null;
  memoryBack: number | null;

  constructor(needle: Uint8Array, public end: number) {
    const [critFalse, periodFalse] = maximalSuffix(needle, false);
    const [critTrue, periodTrue] = maximalSuffix(needle, true);
    const [critPos, period] = critFalse > critTrue ? [critFalse, periodFalse] : [critTrue, periodTrue];
    if (period + critPos > needle.length) throw new Error("rydshift: a critical factorization past the needle's end");
    this.critPos = critPos;
    const head = needle.subarray(0, critPos);
    const repeated = needle.subarray(period, period + critPos);
    if (head.every((byte, index) => repeated[index] === byte)) {
      const back = Math.max(reverseMaximalSuffix(needle, period, false), reverseMaximalSuffix(needle, period, true));
      this.critPosBack = needle.length - back;
      this.period = period;
      this.byteset = bytesetCreate(needle.subarray(0, period));
      this.memory = 0;
      this.memoryBack = needle.length;
    } else {
      this.critPosBack = critPos;
      this.period = Math.max(critPos, needle.length - critPos) + 1;
      this.byteset = bytesetCreate(needle);
      this.memory = null;
      this.memoryBack = null;
    }
  }

  /** A clone's, of the same needle: where this one is. */
  copy(needle: Uint8Array): TwoWaySearcher {
    const copy = new TwoWaySearcher(needle, this.end);
    copy.position = this.position;
    copy.memory = this.memory;
    copy.memoryBack = this.memoryBack;
    return copy;
  }

  bytesetContains(byte: number): boolean {
    return ((this.byteset >> BigInt(byte & 0x3f)) & 1n) !== 0n;
  }

  /** The next match from the front; with `earlyReject`, what it passed over once it passed any. */
  next(hay: Uint8Array, needle: Uint8Array, earlyReject: boolean): TwoWayStep {
    const old = this.position;
    const last = needle.length - 1;
    search: for (;;) {
      const tail = hay[this.position + last];
      if (tail === undefined) {
        this.position = hay.length;
        return earlyReject ? { kind: "reject", start: old, end: this.position } : null;
      }
      if (earlyReject && old !== this.position) return { kind: "reject", start: old, end: this.position };
      if (!this.bytesetContains(tail)) {
        this.position += needle.length;
        if (this.memory !== null) this.memory = 0;
        continue search;
      }
      const start = this.memory === null ? this.critPos : Math.max(this.critPos, this.memory);
      for (let index = start; index < needle.length; index += 1) {
        if (needle[index] !== hay[this.position + index]) {
          this.position += index - this.critPos + 1;
          if (this.memory !== null) this.memory = 0;
          continue search;
        }
      }
      const low = this.memory === null ? 0 : this.memory;
      for (let index = this.critPos - 1; index >= low; index -= 1) {
        if (needle[index] !== hay[this.position + index]) {
          this.position += this.period;
          if (this.memory !== null) this.memory = needle.length - this.period;
          continue search;
        }
      }
      const found = this.position;
      this.position += needle.length;
      if (this.memory !== null) this.memory = 0;
      return { kind: "match", start: found, end: found + needle.length };
    }
  }

  /** The next match from the back; with `earlyReject`, what it passed over once it passed any. */
  nextBack(hay: Uint8Array, needle: Uint8Array, earlyReject: boolean): TwoWayStep {
    const old = this.end;
    search: for (;;) {
      if (this.end < needle.length) {
        this.end = 0;
        return earlyReject ? { kind: "reject", start: 0, end: old } : null;
      }
      if (earlyReject && old !== this.end) return { kind: "reject", start: this.end, end: old };
      const front = hay[this.end - needle.length] ?? 0;
      if (!this.bytesetContains(front)) {
        this.end -= needle.length;
        if (this.memoryBack !== null) this.memoryBack = needle.length;
        continue search;
      }
      const crit = this.memoryBack === null ? this.critPosBack : Math.min(this.critPosBack, this.memoryBack);
      for (let index = crit - 1; index >= 0; index -= 1) {
        if (needle[index] !== hay[this.end - needle.length + index]) {
          this.end -= this.critPosBack - index;
          if (this.memoryBack !== null) this.memoryBack = needle.length;
          continue search;
        }
      }
      const needleEnd = this.memoryBack === null ? needle.length : this.memoryBack;
      for (let index = this.critPosBack; index < needleEnd; index += 1) {
        if (needle[index] !== hay[this.end - needle.length + index]) {
          this.end -= this.period;
          if (this.memoryBack !== null) this.memoryBack = this.period;
          continue search;
        }
      }
      const found = this.end - needle.length;
      this.end -= needle.length;
      if (this.memoryBack !== null) this.memoryBack = needle.length;
      return { kind: "match", start: found, end: found + needle.length };
    }
  }

  debug(formatter: Formatter): FmtResult {
    const memory = (value: number | null) => (value === null ? USIZE_MAX : BigInt(value));
    let builder = debugStruct(formatter, "TwoWaySearcher");
    builder = fieldDebugStruct(builder, "crit_pos", this.critPos, DebugUsize);
    builder = fieldDebugStruct(builder, "crit_pos_back", this.critPosBack, DebugUsize);
    builder = fieldDebugStruct(builder, "period", this.period, DebugUsize);
    builder = fieldDebugStruct(builder, "byteset", this.byteset, DebugU64);
    builder = fieldDebugStruct(builder, "position", this.position, DebugUsize);
    builder = fieldDebugStruct(builder, "end", this.end, DebugUsize);
    builder = fieldDebugStruct(builder, "memory", memory(this.memory), DebugU64);
    return finishDebugStruct(fieldDebugStruct(builder, "memory_back", memory(this.memoryBack), DebugU64));
  }
}

function bytesetCreate(bytes: Uint8Array): bigint {
  return bytes.reduce((set, byte) => (1n << BigInt(byte & 0x3f)) | set, 0n);
}

function maximalSuffix(bytes: Uint8Array, orderGreater: boolean): [number, number] {
  let left = 0;
  let right = 1;
  let offset = 0;
  let period = 1;
  for (;;) {
    const candidate = bytes[right + offset];
    const held = bytes[left + offset];
    if (candidate === undefined || held === undefined) break;
    if ((candidate < held && !orderGreater) || (candidate > held && orderGreater)) {
      right += offset + 1;
      offset = 0;
      period = right - left;
    } else if (candidate === held) {
      if (offset + 1 === period) {
        right += offset + 1;
        offset = 0;
      } else {
        offset += 1;
      }
    } else {
      left = right;
      right += 1;
      offset = 0;
      period = 1;
    }
  }
  return [left, period];
}

function reverseMaximalSuffix(bytes: Uint8Array, knownPeriod: number, orderGreater: boolean): number {
  let left = 0;
  let right = 1;
  let offset = 0;
  let period = 1;
  const count = bytes.length;
  while (right + offset < count) {
    const candidate = bytes[count - (1 + right + offset)] ?? 0;
    const held = bytes[count - (1 + left + offset)] ?? 0;
    if ((candidate < held && !orderGreater) || (candidate > held && orderGreater)) {
      right += offset + 1;
      offset = 0;
      period = right - left;
    } else if (candidate === held) {
      if (offset + 1 === period) {
        right += offset + 1;
        offset = 0;
      } else {
        offset += 1;
      }
    } else {
      left = right;
      right += 1;
      offset = 0;
      period = 1;
    }
    if (period === knownPeriod) break;
  }
  return left;
}
