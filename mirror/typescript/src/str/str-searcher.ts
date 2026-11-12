// `StrSearcher`: text, searched as Rust's searches it. An empty needle matches between every two
// `char`s and at either end; a needle of one byte is found by that byte; any longer one by the
// two-way search, whose state its `Debug` writes.
import { DebugBool } from "../bool/bool.ts";
import { debugStruct, debugTuple, fieldDebugStruct, fieldDebugTuple, finishDebugStruct, finishDebugTuple } from "../fmt/builders.ts";
import type { FmtResult, Formatter } from "../fmt/fmt.ts";
import type { Debug } from "../lang/traits.ts";
import { Debug as DebugU8 } from "../num/integer/namespaces/u8.ts";
import { Debug as DebugUsize } from "../num/integer/namespaces/usize.ts";
import { DebugStr } from "./records.ts";
import { isBoundary, type SearchStep, Searcher, TwoWaySearcher, utf8, width } from "./searchers.ts";

/** `StrSearcherImpl`. */
type Searching =
  | { kind: "empty"; position: number; end: number; matchForward: boolean; matchBackward: boolean; finished: boolean }
  | { kind: "byte"; byte: number; position: number; end: number }
  | { kind: "twoWay"; searcher: TwoWaySearcher };

export class StrSearcher extends Searcher {
  readonly needleBytes: Uint8Array;
  searching: Searching;

  constructor(haystack: string, bytes: Uint8Array, readonly needle: string) {
    super(haystack, bytes);
    this.needleBytes = utf8(needle);
    const [only] = this.needleBytes;
    if (this.needleBytes.length === 0) {
      this.searching = { kind: "empty", position: 0, end: bytes.length, matchForward: true, matchBackward: true, finished: false };
    } else if (this.needleBytes.length === 1 && only !== undefined) {
      this.searching = { kind: "byte", byte: only, position: 0, end: bytes.length };
    } else {
      this.searching = { kind: "twoWay", searcher: new TwoWaySearcher(this.needleBytes, bytes.length) };
    }
  }

  clone(): StrSearcher {
    const copy = new StrSearcher(this.haystack, this.bytes, this.needle);
    copy.searching = this.searching.kind === "twoWay"
      ? { kind: "twoWay", searcher: this.searching.searcher.copy(this.needleBytes) }
      : { ...this.searching };
    return copy;
  }

  private ceilBoundary(offset: number): number {
    let bound = offset;
    while (bound < this.bytes.length && !isBoundary(this.bytes, bound)) bound += 1;
    return bound;
  }

  private floorBoundary(offset: number): number {
    let bound = offset;
    while (bound > 0 && !isBoundary(this.bytes, bound)) bound -= 1;
    return bound;
  }

  next(): SearchStep {
    const searching = this.searching;
    switch (searching.kind) {
      case "empty": {
        if (searching.finished) return null;
        const position = searching.position;
        if (searching.matchForward) {
          searching.matchForward = false;
          return { kind: "match", start: position, end: position };
        }
        searching.matchForward = true;
        const lead = this.bytes[position];
        if (lead === undefined) {
          searching.finished = true;
          return null;
        }
        searching.position += width(lead);
        return { kind: "reject", start: position, end: searching.position };
      }
      case "byte": {
        const position = searching.position;
        if (position >= this.bytes.length) return null;
        if (this.bytes[position] === searching.byte) {
          searching.position = position + 1;
          return { kind: "match", start: position, end: position + 1 };
        }
        searching.position = this.ceilBoundary(position + 1);
        return { kind: "reject", start: position, end: searching.position };
      }
      case "twoWay": {
        const searcher = searching.searcher;
        if (searcher.position === this.bytes.length) return null;
        const step = searcher.next(this.bytes, this.needleBytes, true);
        if (step === null || step.kind === "match") return step;
        const bound = this.ceilBoundary(step.end);
        searcher.position = Math.max(bound, searcher.position);
        return { kind: "reject", start: step.start, end: bound };
      }
    }
  }

  override nextMatch(): [number, number] | null {
    const searching = this.searching;
    switch (searching.kind) {
      case "empty":
        return super.nextMatch();
      case "byte": {
        if (searching.position >= this.bytes.length) return null;
        const offset = this.bytes.subarray(searching.position).indexOf(searching.byte);
        if (offset < 0) {
          searching.position = this.bytes.length;
          return null;
        }
        const found = searching.position + offset;
        searching.position = found + 1;
        return [found, found + 1];
      }
      case "twoWay": {
        const step = searching.searcher.next(this.bytes, this.needleBytes, false);
        return step === null ? null : [step.start, step.end];
      }
    }
  }

  nextBack(): SearchStep {
    const searching = this.searching;
    switch (searching.kind) {
      case "empty": {
        if (searching.finished) return null;
        const end = searching.end;
        if (searching.matchBackward) {
          searching.matchBackward = false;
          return { kind: "match", start: end, end };
        }
        searching.matchBackward = true;
        if (end === 0) {
          searching.finished = true;
          return null;
        }
        searching.end = this.floorBoundary(end - 1);
        return { kind: "reject", start: searching.end, end };
      }
      case "byte": {
        const end = searching.end;
        if (end === 0) return null;
        if (this.bytes[end - 1] === searching.byte) {
          searching.end = end - 1;
          return { kind: "match", start: end - 1, end };
        }
        searching.end = this.floorBoundary(end - 1);
        return { kind: "reject", start: searching.end, end };
      }
      case "twoWay": {
        const searcher = searching.searcher;
        if (searcher.end === 0) return null;
        const step = searcher.nextBack(this.bytes, this.needleBytes, true);
        if (step === null || step.kind === "match") return step;
        const bound = this.floorBoundary(step.start);
        searcher.end = Math.min(bound, searcher.end);
        return { kind: "reject", start: bound, end: step.end };
      }
    }
  }

  override nextMatchBack(): [number, number] | null {
    const searching = this.searching;
    switch (searching.kind) {
      case "empty":
        return super.nextMatchBack();
      case "byte": {
        if (searching.end === 0) return null;
        const found = this.bytes.subarray(0, searching.end).lastIndexOf(searching.byte);
        if (found < 0) {
          searching.end = 0;
          return null;
        }
        searching.end = found;
        return [found, found + 1];
      }
      case "twoWay": {
        const step = searching.searcher.nextBack(this.bytes, this.needleBytes, false);
        return step === null ? null : [step.start, step.end];
      }
    }
  }

  debug(formatter: Formatter): FmtResult {
    const wrapped = <T>(name: string, value: T, record: Debug<T>): Debug<undefined> => ({
      fmt: (_unit, written) => finishDebugTuple(fieldDebugTuple(debugTuple(written, name), value, record)),
    });
    const searching = this.searching;
    let searcher: Debug<undefined>;
    switch (searching.kind) {
      case "empty":
        searcher = wrapped("Empty", searching, {
          fmt: (held, written) => {
            let builder = fieldDebugStruct(debugStruct(written, "EmptyNeedle"), "position", held.position, DebugUsize);
            builder = fieldDebugStruct(builder, "end", held.end, DebugUsize);
            builder = fieldDebugStruct(builder, "is_match_fw", held.matchForward, DebugBool);
            builder = fieldDebugStruct(builder, "is_match_bw", held.matchBackward, DebugBool);
            return finishDebugStruct(fieldDebugStruct(builder, "is_finished", held.finished, DebugBool));
          },
        });
        break;
      case "byte":
        searcher = wrapped("Byte", searching, {
          fmt: (held, written) => {
            const builder = fieldDebugStruct(debugStruct(written, "ByteNeedle"), "b", held.byte, DebugU8);
            return finishDebugStruct(fieldDebugStruct(fieldDebugStruct(builder, "position", held.position, DebugUsize), "end", held.end, DebugUsize));
          },
        });
        break;
      case "twoWay":
        searcher = wrapped("TwoWay", searching.searcher, { fmt: (held, written) => held.debug(written) });
        break;
    }
    let builder = fieldDebugStruct(debugStruct(formatter, "StrSearcher"), "haystack", this.haystack, DebugStr);
    builder = fieldDebugStruct(builder, "needle", this.needle, DebugStr);
    return finishDebugStruct(fieldDebugStruct(builder, "searcher", undefined, searcher));
  }
}
