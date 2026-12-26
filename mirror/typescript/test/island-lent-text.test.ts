import { describe, expect, it } from "vitest";
import { lentWhere } from "../src/island/lent-where.ts";
import { placedText, rustString } from "../src/island/text-wire.ts";
import { Reader } from "../src/island/wire.ts";
import { PlaceAddress, reserved } from "../src/lang/address.ts";
import { cell, PlacedRef, placeOfRef } from "../src/lang/ref.ts";
import { stringText } from "../src/str/placed.ts";

/**
 * Text of the island's own as it writes it to a program that reads addresses: where it lies, its
 * bytes, then the words of `tail`; after where the method is lent it, where `lentAt` says.
 */
function islands(at: bigint, text: string, tail: bigint[] = [], lentAt?: bigint): Reader {
  const bytes = new TextEncoder().encode(text);
  const head = lentAt === undefined ? 0 : 24;
  const view = new DataView(new ArrayBuffer(head + 1 + 8 + 4 + bytes.length + tail.length * 8));
  let offset = 0;
  if (lentAt !== undefined) {
    view.setBigUint64(0, lentAt, true);
    view.setBigUint64(8, 1n, true);
    view.setBigUint64(16, 1n, true);
    offset = head;
  }
  view.setUint8(offset, 3);
  view.setBigUint64(offset + 1, at, true);
  view.setUint32(offset + 9, bytes.length, true);
  offset += 13;
  new Uint8Array(view.buffer).set(bytes, offset);
  offset += bytes.length;
  for (const word of tail) {
    view.setBigUint64(offset, word, true);
    offset += 8;
  }
  return new Reader(new Uint8Array(view.buffer));
}

describe("text of the island's own it lends a program that reads addresses", () => {
  it("lies where the island has it", () => {
    const text = placedText.decode(islands(0x1000n, "one"));
    expect(text.v).toBe("one");
    expect(placeOfRef(text)?.address).toBe(0x1000n);
  });

  it("keeps that place where the island lends it to a method, empty too", () => {
    const text = lentWhere(islands(0x2004n, "", [], 0x9000n), placedText);
    expect(text.v).toBe("");
    expect(placeOfRef(text)?.address).toBe(0x2004n);
  });

  it("is the program's own where it is in the island's copy of what the call lent", () => {
    const storage = {};
    reserved(storage, 4n);
    const whole = new PlacedRef(cell("wxyz"), new PlaceAddress(storage, 0n));
    const allocation = whole.place.address;
    const text = new TextEncoder().encode("xy");
    const view = new DataView(new ArrayBuffer(24 + 17 + 4 + text.length));
    view.setBigUint64(0, 0x9000n, true);
    view.setBigUint64(8, 1n, true);
    view.setBigUint64(16, 1n, true);
    view.setUint8(24, 1);
    view.setBigUint64(25, allocation, true);
    view.setBigUint64(33, 1n, true);
    view.setUint32(41, text.length, true);
    new Uint8Array(view.buffer).set(text, 45);
    const reader = new Reader(new Uint8Array(view.buffer));
    reader.lent = { ...reader.lent, lentTexts: new Map([[allocation, [whole]]]) };
    const found = lentWhere(reader, placedText);
    expect(found.v).toBe("xy");
    expect(placeOfRef(found)?.address).toBe(allocation + 1n);
  });

  it("is a string whose buffer lies there", () => {
    const string = rustString.decode(islands(0x3000n, "ab", [8n]));
    expect(string.text).toBe("ab");
    expect(string.cap).toBe(8);
    expect(placeOfRef(stringText(string))?.address).toBe(0x3000n);
  });
});
