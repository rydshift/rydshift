// Text as UTF-16, and UTF-16 as `char`s: `str::encode_utf16`, which gives each `char`'s units in
// turn, and `char::decode_utf16`, which gives each `char` its units make, or the error of a
// surrogate no other pairs with, as Rust's steps them.
import { debugStruct, fieldDebugStruct, finishDebugStruct, finishNonExhaustiveDebugStruct } from "../fmt/builders.ts";
import { type Formatter, writeStrFormatter } from "../fmt/fmt.ts";
import { Iter, type TextIter } from "../iter/iter.ts";
import type { Clone, Debug, Display, PartialEq } from "../lang/traits.ts";
import { Debug as DebugU16 } from "../num/integer/namespaces/u16.ts";
import type { Option } from "../option/option.ts";
import { Debug as DebugOption, some } from "../option/option.ts";
import type { Result } from "../result/result.ts";
import { err, ok } from "../result/result.ts";
import { cloneText } from "../iter/clone.ts";
import { chars } from "./iterators.ts";

/** `EncodeUtf16`: each `char`'s UTF-16 units, the second of a pair held for the next step. */
export class EncodeUtf16 extends Iter<number> {
  constructor(readonly characters: TextIter<string>, public extra = 0) {
    super();
  }

  next(): Option<number> {
    if (this.extra !== 0) {
      const held = this.extra;
      this.extra = 0;
      return some(held);
    }
    const character = this.characters.next();
    if (character === null) return null;
    const first = character.charCodeAt(0);
    if (character.length === 2) this.extra = character.charCodeAt(1);
    return some(first);
  }

  /** As Rust's: from the bytes it has left, at least one unit per three bytes. */
  override sizeHint(): [number, Option<number>] {
    const bytes = this.characters.bytesLeft;
    const lower = Math.ceil(bytes / 3);
    return this.extra === 0 ? [lower, some(bytes)] : [lower + 1, some(bytes + 1)];
  }
}

export function encodeUtf16(value: string): EncodeUtf16 {
  return new EncodeUtf16(chars(value));
}

/** `Clone` of `EncodeUtf16`: where it is. */
export function cloneEncodeUtf16(): Clone<EncodeUtf16> {
  return { clone: (units, at) => new EncodeUtf16(cloneText<string>().clone(units.characters, at), units.extra) };
}

/** `EncodeUtf16 { .. }`. */
export const DebugEncodeUtf16: Debug<EncodeUtf16> = {
  fmt: (_units, formatter) => finishNonExhaustiveDebugStruct(debugStruct(formatter, "EncodeUtf16")),
};

/** `DecodeUtf16Error`: a surrogate no other pairs with. */
export class DecodeUtf16Error {
  constructor(readonly code: number) {}
}

export const unpairedSurrogate = (error: DecodeUtf16Error): number => error.code;

export const DebugDecodeUtf16Error: Debug<DecodeUtf16Error> = {
  fmt: (error, formatter) => finishDebugStruct(fieldDebugStruct(debugStruct(formatter, "DecodeUtf16Error"), "code", error.code, DebugU16)),
};

/** `unpaired surrogate found: {:x}`. */
export const DisplayDecodeUtf16Error: Display<DecodeUtf16Error> = {
  fmt: (error, formatter: Formatter) => writeStrFormatter(formatter, `unpaired surrogate found: ${error.code.toString(16)}`),
};

export const CloneDecodeUtf16Error: Clone<DecodeUtf16Error> = { clone: (error) => new DecodeUtf16Error(error.code) };

export const PartialEqDecodeUtf16Error: PartialEq<DecodeUtf16Error> = { eq: (left, right) => left.code === right.code };

/** What `DecodeUtf16` gives: a `char`, or the error of a surrogate no other pairs with. */
export type Decoded = Result<string, DecodeUtf16Error>;

/** `DecodeUtf16`: the `char`s its units make; a unit that ends no pair is held for the next step. */
export class DecodeUtf16 extends Iter<Decoded> {
  constructor(readonly units: Iter<number>, public buf: number | null = null) {
    super();
  }

  next(): Option<Decoded> {
    let unit: number;
    if (this.buf !== null) {
      unit = this.buf;
      this.buf = null;
    } else {
      const next = this.units.next();
      if (next === null) return null;
      unit = next;
    }
    if (unit < 0xd800 || unit > 0xdfff) return some<Decoded>(ok(String.fromCharCode(unit)));
    if (unit >= 0xdc00) return some<Decoded>(err(new DecodeUtf16Error(unit)));
    const second = this.units.next();
    if (second === null) return some<Decoded>(err(new DecodeUtf16Error(unit)));
    if (second < 0xdc00 || second > 0xdfff) {
      this.buf = second;
      return some<Decoded>(err(new DecodeUtf16Error(unit)));
    }
    return some<Decoded>(ok(String.fromCharCode(unit, second)));
  }

  /** As Rust's: half the units at least, and what the held unit adds. */
  override sizeHint(): [number, Option<number>] {
    const [low, high] = this.units.sizeHint();
    const held = this.buf;
    const [lowHeld, highHeld] = held === null ? [0, 0] : held < 0xd800 || held > 0xdfff ? [1, 1] : held < 0xdc00 ? [0, 1] : [1, 1];
    return [Math.ceil(low / 2) + lowHeld, high === null ? null : some(high + highHeld)];
  }

  override drop(): undefined {
    return this.units.drop();
  }
}

/** `char::decode_utf16` of the iterator the units' `IntoIterator` makes. */
export function decodeUtf16(units: Iter<number>): DecodeUtf16 {
  return new DecodeUtf16(units);
}

/** `#[derive(Clone)]`: a clone of the units, and the unit it holds. */
export function cloneDecodeUtf16(units: Clone<Iter<number>>): Clone<DecodeUtf16> {
  return { clone: (decode, at) => new DecodeUtf16(units.clone(decode.units, at), decode.buf) };
}

/** `#[derive(Debug)]`: `DecodeUtf16 { iter, buf }`. */
export function debugDecodeUtf16(units: Debug<Iter<number>>): Debug<DecodeUtf16> {
  return {
    fmt: (decode, formatter) => {
      const builder = fieldDebugStruct(debugStruct(formatter, "DecodeUtf16"), "iter", decode.units, units);
      const held: Option<number> = decode.buf === null ? null : some(decode.buf);
      return finishDebugStruct(fieldDebugStruct(builder, "buf", held, DebugOption(DebugU16)));
    },
  };
}
