// The iterators of a search of text, as `core::str::iter` steps them: the pieces between what a
// pattern's searcher matches, from either end, found as each is asked for, so a closure is called
// in the order Rust's calls it; what it matches; and the lines and the words of text. Each writes
// itself as Rust's type of it does.
import { debugStruct, debugTuple, fieldDebugStruct, fieldDebugTuple, finishDebugStruct, finishDebugTuple } from "../fmt/builders.ts";
import type { FmtResult, Formatter } from "../fmt/fmt.ts";
import { Iter, type MapIter } from "../iter/iter.ts";
import { cloneMap } from "../iter/clone.ts";
import type { Clone, Debug } from "../lang/traits.ts";
import { DebugBool } from "../bool/bool.ts";
import { isRustWhitespace } from "../char/char.ts";
import { Debug as DebugU8 } from "../num/integer/namespaces/u8.ts";
import { Debug as DebugUsize } from "../num/integer/namespaces/usize.ts";
import type { Option } from "../option/option.ts";
import { some } from "../option/option.ts";
import { debugSlicePieces, Pieces, split as splitSlice } from "../vec/pieces.ts";
import { cloneShared } from "../lang/closure.ts";
import { arrayOf, length, type Slice } from "../vec/indexing.ts";
import { SliceMut } from "../vec/slice-mut.ts";
import { between, CharSearcher, MultiCharEqSearcher, type Searcher, utf8 } from "./searchers.ts";
import { StrSearcher } from "./str-searcher.ts";
import type { StrPattern } from "./str.ts";

/** Which of Rust's `Pattern` impls a pattern is, which picks its searcher. */
export type PatternForm = "char" | "str" | "array" | "arrayRef" | "slice" | "predicate";

/** `Pattern::into_searcher`: nothing is asked of the pattern until the search steps. */
export function searcherOf(haystack: string, pattern: StrPattern, form: PatternForm): Searcher {
  const bytes = utf8(haystack);
  if (typeof pattern === "function") return new MultiCharEqSearcher(haystack, bytes, pattern, "predicate", []);
  if (typeof pattern !== "string") {
    const needles = pattern;
    const kind = form === "array" || form === "arrayRef" ? form : "slice";
    return new MultiCharEqSearcher(haystack, bytes, (character) => needles.includes(character), kind, needles);
  }
  return form === "char" ? new CharSearcher(haystack, bytes, pattern) : new StrSearcher(haystack, bytes, pattern);
}

/** `SplitInternal`: the pieces of the haystack between what its searcher matches, from either end. */
export class SplitPieces {
  start = 0;
  end: number;
  allowTrailingEmpty: boolean;
  finished = false;
  /** The byte the piece last given starts at. */
  started = 0;

  /** `trailing` is whether the split was made to give a last empty piece, which names its type. */
  constructor(readonly matcher: Searcher, readonly trailing: boolean) {
    this.end = matcher.bytes.length;
    this.allowTrailingEmpty = trailing;
  }

  cloned(): SplitPieces {
    const copy = new SplitPieces(this.matcher.clone(), this.trailing);
    copy.start = this.start;
    copy.end = this.end;
    copy.allowTrailingEmpty = this.allowTrailingEmpty;
    copy.finished = this.finished;
    return copy;
  }

  private piece(start: number, end: number): string {
    this.started = start;
    return between(this.matcher.bytes, start, end);
  }

  getEnd(): Option<string> {
    if (this.finished) return null;
    this.finished = true;
    if (!this.allowTrailingEmpty && this.end - this.start === 0) return null;
    return some(this.piece(this.start, this.end));
  }

  next(inclusive: boolean): Option<string> {
    if (this.finished) return null;
    const found = this.matcher.nextMatch();
    if (found === null) return this.getEnd();
    const piece = this.piece(this.start, inclusive ? found[1] : found[0]);
    this.start = found[1];
    return some(piece);
  }

  nextBack(inclusive: boolean): Option<string> {
    if (this.finished) return null;
    if (!this.allowTrailingEmpty) {
      this.allowTrailingEmpty = true;
      const piece = this.nextBack(inclusive);
      if (piece !== null && piece !== "") return piece;
      if (this.finished) return null;
    }
    const found = this.matcher.nextMatchBack();
    if (found === null) {
      this.finished = true;
      return some(this.piece(this.start, this.end));
    }
    const piece = this.piece(found[1], this.end);
    this.end = inclusive ? found[1] : found[0];
    return some(piece);
  }

  /** `SplitInternal { start, end, matcher, allow_trailing_empty, finished }`. */
  debug(formatter: Formatter): FmtResult {
    const matcher: Debug<Searcher> = { fmt: (searcher, written) => searcher.debug(written) };
    let builder = fieldDebugStruct(debugStruct(formatter, "SplitInternal"), "start", this.start, DebugUsize);
    builder = fieldDebugStruct(builder, "end", this.end, DebugUsize);
    builder = fieldDebugStruct(builder, "matcher", this.matcher, matcher);
    builder = fieldDebugStruct(builder, "allow_trailing_empty", this.allowTrailingEmpty, DebugBool);
    return finishDebugStruct(fieldDebugStruct(builder, "finished", this.finished, DebugBool));
  }
}

/** `Name(inner)`. */
function wrapped<T>(name: string, value: T, inner: Debug<T>, formatter: Formatter): FmtResult {
  return finishDebugTuple(fieldDebugTuple(debugTuple(formatter, name), value, inner));
}

const pieceDebug: Debug<SplitPieces> = { fmt: (pieces, formatter) => pieces.debug(formatter) };

/**
 * `Split`, `RSplit`, `SplitTerminator`, `RSplitTerminator`, `SplitInclusive`, `SplitN` and
 * `RSplitN`: the pieces, from the end the method names, of no more than `limit` where it has one.
 */
export class StrSplit extends Iter<string> {
  constructor(
    readonly pieces: SplitPieces,
    readonly backward: boolean,
    readonly inclusive: boolean,
    public limit: number | undefined,
  ) {
    super();
  }

  private step(back: boolean): Option<string> {
    return back ? this.pieces.nextBack(this.inclusive) : this.pieces.next(this.inclusive);
  }

  /** `SplitNInternal::next` where it has a limit: the last piece is the rest of the text. */
  next(): Option<string> {
    const limit = this.limit;
    if (limit !== undefined) {
      if (limit === 0) return null;
      this.limit = limit - 1;
      if (limit === 1) return this.pieces.getEnd();
    }
    return this.step(this.backward);
  }

  override nextBack(): Option<string> {
    return this.step(!this.backward);
  }

  override drop(): undefined {
    return this.pieces.matcher.dropPattern();
  }

  cloned(): StrSplit {
    return new StrSplit(this.pieces.cloned(), this.backward, this.inclusive, this.limit);
  }

  debug(formatter: Formatter): FmtResult {
    if (this.inclusive) return finishDebugStruct(fieldDebugStruct(debugStruct(formatter, "SplitInclusive"), "0", this.pieces, pieceDebug));
    const count = this.limit;
    if (count !== undefined) {
      const internal: Debug<SplitPieces> = {
        fmt: (pieces, written) => {
          const builder = fieldDebugStruct(debugStruct(written, "SplitNInternal"), "iter", pieces, pieceDebug);
          return finishDebugStruct(fieldDebugStruct(builder, "count", count, DebugUsize));
        },
      };
      return wrapped(this.backward ? "RSplitN" : "SplitN", this.pieces, internal, formatter);
    }
    const name = (this.backward ? "R" : "") + (this.pieces.trailing ? "Split" : "SplitTerminator");
    return wrapped(name, this.pieces, pieceDebug, formatter);
  }
}

/** `SplitWhitespace`: a split at each `char` that is whitespace, its empty pieces passed over. */
export class SplitWhitespace extends Iter<string> {
  constructor(readonly split: StrSplit) {
    super();
  }

  next(): Option<string> {
    for (let piece = this.split.next(); piece !== null; piece = this.split.next()) {
      if (piece !== "") return piece;
    }
    return null;
  }

  override nextBack(): Option<string> {
    for (let piece = this.split.nextBack(); piece !== null; piece = this.split.nextBack()) {
      if (piece !== "") return piece;
    }
    return null;
  }

  override last(): Option<string> {
    return this.nextBack();
  }

  /** `SplitWhitespace { inner: Filter { iter: Split(..) } }`. */
  debug(formatter: Formatter): FmtResult {
    const filter: Debug<StrSplit> = {
      fmt: (split, written) => finishDebugStruct(fieldDebugStruct(debugStruct(written, "Filter"), "iter", split, { fmt: (held, shown) => held.debug(shown) })),
    };
    return finishDebugStruct(fieldDebugStruct(debugStruct(formatter, "SplitWhitespace"), "inner", this.split, filter));
  }
}

/** `Matches` and `RMatches`: the text of each match, from the end the method names. */
export class StrMatches extends Iter<string> {
  /** The byte the match last given starts at. */
  started = 0;
  constructor(readonly matcher: Searcher, readonly backward: boolean) {
    super();
  }

  private step(back: boolean): Option<string> {
    const found = back ? this.matcher.nextMatchBack() : this.matcher.nextMatch();
    if (found !== null) this.started = found[0];
    return found === null ? null : some(between(this.matcher.bytes, found[0], found[1]));
  }

  next(): Option<string> {
    return this.step(this.backward);
  }

  override nextBack(): Option<string> {
    return this.step(!this.backward);
  }

  override drop(): undefined {
    return this.matcher.dropPattern();
  }

  cloned(): StrMatches {
    return new StrMatches(this.matcher.clone(), this.backward);
  }

  /** `Matches(MatchesInternal(searcher))`, or `RMatches`; `MatchIndices` and `RMatchIndices` of
   * `MatchIndicesInternal`. */
  debug(name: string, internal: string, formatter: Formatter): FmtResult {
    const searcher: Debug<Searcher> = { fmt: (held, written) => wrapped(internal, held, { fmt: (inner, shown) => inner.debug(shown) }, written) };
    return wrapped(name, this.matcher, searcher, formatter);
  }
}

/** `MatchIndices` and `RMatchIndices`: where each match starts, and its text. */
export class StrMatchIndices extends Iter<[number, string]> {
  constructor(readonly matches: StrMatches) {
    super();
  }

  private located(back: boolean): Option<[number, string]> {
    const matcher = this.matches.matcher;
    const found = back ? matcher.nextMatchBack() : matcher.nextMatch();
    return found === null ? null : some<[number, string]>([found[0], between(matcher.bytes, found[0], found[1])]);
  }

  next(): Option<[number, string]> {
    return this.located(this.matches.backward);
  }

  override nextBack(): Option<[number, string]> {
    return this.located(!this.matches.backward);
  }

  override drop(): undefined {
    return this.matches.matcher.dropPattern();
  }

  debug(formatter: Formatter): FmtResult {
    return this.matches.debug(this.matches.backward ? "RMatchIndices" : "MatchIndices", "MatchIndicesInternal", formatter);
  }
}

/** Match indices, each offset a bigint, for a crate whose `usize` is one. */
export class StrMatchIndicesWide extends Iter<[bigint, string]> {
  constructor(readonly indices: StrMatchIndices) {
    super();
  }

  private static widened(found: Option<[number, string]>): Option<[bigint, string]> {
    return found === null ? null : some<[bigint, string]>([BigInt(found[0]), found[1]]);
  }

  next(): Option<[bigint, string]> {
    return StrMatchIndicesWide.widened(this.indices.next());
  }

  override nextBack(): Option<[bigint, string]> {
    return StrMatchIndicesWide.widened(this.indices.nextBack());
  }

  override drop(): undefined {
    return this.indices.drop();
  }

  debug(formatter: Formatter): FmtResult {
    return this.indices.debug(formatter);
  }
}

/** `Lines`: the text split after each `\n`, each line without its `\n`, or its `\r\n`. */
export class StrLines extends Iter<string> {
  constructor(readonly split: StrSplit) {
    super();
  }

  /** `LinesMap`: the line without the `\n` it ends with, then without a `\r` before it. */
  private static line(piece: Option<string>): Option<string> {
    if (piece === null) return null;
    const text = piece;
    if (!text.endsWith("\n")) return piece;
    const line = text.slice(0, -1);
    return some(line.endsWith("\r") ? line.slice(0, -1) : line);
  }

  next(): Option<string> {
    return StrLines.line(this.split.next());
  }

  override nextBack(): Option<string> {
    return StrLines.line(this.split.nextBack());
  }

  override last(): Option<string> {
    return this.nextBack();
  }

  /** `Lines(Map { iter: SplitInclusive { 0: .. } })`. */
  debug(formatter: Formatter): FmtResult {
    const map: Debug<StrSplit> = {
      fmt: (split, written) => finishDebugStruct(fieldDebugStruct(debugStruct(written, "Map"), "iter", split, { fmt: (held, shown) => held.debug(shown) })),
    };
    return wrapped("Lines", this.split, map, formatter);
  }
}

/** `SplitAsciiWhitespace`: the bytes split at each one that is ASCII whitespace, the empty runs
 * passed over, each run its text. */
export class SplitAsciiWhitespace extends Iter<string> {
  /** The byte the run last given starts at. */
  started = 0;
  constructor(readonly runs: Iter<Slice<number>>) {
    super();
  }

  private given(run: Slice<number>): Option<string> {
    this.started = run instanceof SliceMut ? run.start : 0;
    return some(new TextDecoder("utf-8", { ignoreBOM: true }).decode(Uint8Array.from(arrayOf(run))));
  }

  next(): Option<string> {
    for (let run = this.runs.next(); run !== null; run = this.runs.next()) {
      if (length(run) !== 0) return this.given(run);
    }
    return null;
  }

  override nextBack(): Option<string> {
    for (let run = this.runs.nextBack(); run !== null; run = this.runs.nextBack()) {
      if (length(run) !== 0) return this.given(run);
    }
    return null;
  }

  /** `SplitAsciiWhitespace { inner: Map { iter: Filter { iter: Split { v, finished } } } }`. */
  debug(formatter: Formatter): FmtResult {
    const split = debugSlicePieces(DebugU8);
    const filter: Debug<Iter<Slice<number>>> = { fmt: (runs, written) => finishDebugStruct(fieldDebugStruct(debugStruct(written, "Filter"), "iter", runs, split)) };
    const map: Debug<Iter<Slice<number>>> = { fmt: (runs, written) => finishDebugStruct(fieldDebugStruct(debugStruct(written, "Map"), "iter", runs, filter)) };
    return finishDebugStruct(fieldDebugStruct(debugStruct(formatter, "SplitAsciiWhitespace"), "inner", this.runs, map));
  }
}

const isAsciiWhitespace = (byte: number): boolean => byte === 0x20 || byte === 0x09 || byte === 0x0a || byte === 0x0c || byte === 0x0d;

/** The pieces of a search of text written by the class each is. */
export const debugStrPieces: Debug<Iter<string> | Iter<[number, string]> | Iter<[bigint, string]>> = {
  fmt: (pieces, formatter) => {
    if (pieces instanceof StrSplit || pieces instanceof SplitWhitespace || pieces instanceof StrLines) return pieces.debug(formatter);
    if (pieces instanceof SplitAsciiWhitespace || pieces instanceof StrMatchIndices) return pieces.debug(formatter);
    if (pieces instanceof StrMatchIndicesWide) return pieces.debug(formatter);
    if (pieces instanceof StrMatches) return pieces.debug(pieces.backward ? "RMatches" : "Matches", "MatchesInternal", formatter);
    throw new Error("rydshift: the `Debug` of the pieces of a search of text no search made");
  },
};

/** `Clone` of the pieces of a search of text: where each is, with a clone of its searcher. */
export function cloneStrPieces(): Clone<Iter<string>> {
  return {
    clone: (pieces) => {
      if (pieces instanceof StrSplit) return pieces.cloned();
      if (pieces instanceof SplitWhitespace) return new SplitWhitespace(pieces.split.cloned());
      if (pieces instanceof StrLines) return new StrLines(pieces.split.cloned());
      if (pieces instanceof StrMatches) return pieces.cloned();
      if (pieces instanceof SplitAsciiWhitespace && pieces.runs instanceof Pieces) {
        return new SplitAsciiWhitespace(pieces.runs.cloneWith(cloneShared<(byte: number) => boolean>()));
      }
      throw new Error("rydshift: a clone of the pieces of a search of text no search made");
    },
  };
}

/** `Clone` of match indices: where they are, with a clone of their searcher. */
export function cloneStrMatchIndices(): Clone<Iter<[number, string]>> {
  return {
    clone: (pieces) => {
      if (pieces instanceof StrMatchIndices) return new StrMatchIndices(pieces.matches.cloned());
      throw new Error("rydshift: a clone of match indices no search made");
    },
  };
}

/** `Clone` of match indices whose offsets cross out of the runtime as a mapping of them. */
export function cloneCrossedMatchIndices<U>(): Clone<MapIter<[number, string], U>> {
  return cloneMap(cloneStrMatchIndices(), { clone: (mapper) => mapper });
}

/** `Clone` of match indices whose offsets are bigints. */
export function cloneStrMatchIndicesWide(): Clone<Iter<[bigint, string]>> {
  return {
    clone: (pieces) => {
      if (pieces instanceof StrMatchIndicesWide) return new StrMatchIndicesWide(new StrMatchIndices(pieces.indices.matches.cloned()));
      throw new Error("rydshift: a clone of match indices no search made");
    },
  };
}

export function split(value: string, pattern: StrPattern, form: PatternForm): StrSplit {
  return new StrSplit(new SplitPieces(searcherOf(value, pattern, form), true), false, false, undefined);
}

export function rsplit(value: string, pattern: StrPattern, form: PatternForm): StrSplit {
  return new StrSplit(new SplitPieces(searcherOf(value, pattern, form), true), true, false, undefined);
}

export function splitTerminator(value: string, pattern: StrPattern, form: PatternForm): StrSplit {
  return new StrSplit(new SplitPieces(searcherOf(value, pattern, form), false), false, false, undefined);
}

export function rsplitTerminator(value: string, pattern: StrPattern, form: PatternForm): StrSplit {
  return new StrSplit(new SplitPieces(searcherOf(value, pattern, form), false), true, false, undefined);
}

export function splitInclusive(value: string, pattern: StrPattern, form: PatternForm): StrSplit {
  return new StrSplit(new SplitPieces(searcherOf(value, pattern, form), false), false, true, undefined);
}

export function splitN(value: string, count: number | bigint, pattern: StrPattern, form: PatternForm): StrSplit {
  return new StrSplit(new SplitPieces(searcherOf(value, pattern, form), true), false, false, Number(count));
}

export function rsplitN(value: string, count: number | bigint, pattern: StrPattern, form: PatternForm): StrSplit {
  return new StrSplit(new SplitPieces(searcherOf(value, pattern, form), true), true, false, Number(count));
}

export function matches(value: string, pattern: StrPattern, form: PatternForm): StrMatches {
  return new StrMatches(searcherOf(value, pattern, form), false);
}

export function rmatches(value: string, pattern: StrPattern, form: PatternForm): StrMatches {
  return new StrMatches(searcherOf(value, pattern, form), true);
}

export function matchIndices(value: string, pattern: StrPattern, form: PatternForm): StrMatchIndices {
  return new StrMatchIndices(matches(value, pattern, form));
}

export function rmatchIndices(value: string, pattern: StrPattern, form: PatternForm): StrMatchIndices {
  return new StrMatchIndices(rmatches(value, pattern, form));
}

/** `str::match_indices`, for a crate whose `usize` is a bigint. */
export function matchIndicesWide(value: string, pattern: StrPattern, form: PatternForm): StrMatchIndicesWide {
  return new StrMatchIndicesWide(matchIndices(value, pattern, form));
}

/** `str::rmatch_indices`, for a crate whose `usize` is a bigint. */
export function rmatchIndicesWide(value: string, pattern: StrPattern, form: PatternForm): StrMatchIndicesWide {
  return new StrMatchIndicesWide(rmatchIndices(value, pattern, form));
}

/** `split_whitespace`: a split at `char::is_whitespace`, its empty pieces passed over. */
export function splitWhitespace(value: string): SplitWhitespace {
  return new SplitWhitespace(split(value, isRustWhitespace, "predicate"));
}

/** `lines`: `split_inclusive('\n')`, each line without its line ending. */
export function lines(value: string): StrLines {
  return new StrLines(splitInclusive(value, "\n", "char"));
}

/** `split_ascii_whitespace`: the bytes split at ASCII whitespace, the empty runs passed over. */
export function splitAsciiWhitespace(value: string): SplitAsciiWhitespace {
  return new SplitAsciiWhitespace(splitSlice(Array.from(utf8(value)), isAsciiWhitespace));
}
