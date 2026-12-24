// Wires of what the program holds in a place of its own as it crosses: the value of a cell of an
// island, and a shared reference whose address the crate reads.
import type { Island } from "./island.ts";
import { fixedPlace, PlaceAddress, placePart } from "../lang/address.ts";
import { cell, PlacedRef, placeOfRef, type Ref, UnplacedRef } from "../lang/ref.ts";
import { noteLentValues, takeGivenReference } from "./given-references.ts";
import type { LentLayouts } from "./lent-parts.ts";
import { sharedValue } from "./shared.ts";
import type { Reader, Wire, Writer } from "./wire.ts";

/**
 * `value` as the value of a cell of `island` crosses, where the cell moves or not: a mutable
 * reference within it crosses as the place it refers to (`changing.ts`).
 */
export function celled<T, Input>(island: Island, value: Wire<T, Input>, moving: boolean): Wire<T, Input> {
  return {
    ...value,
    encode(writer: Writer, written: Input): undefined {
      const outer = writer.cell;
      writer.cell = { island, moving };
      try {
        value.encode(writer, written);
      } finally {
        writer.cell = outer;
      }
    },
    decode(reader: Reader): T {
      const outer = reader.cell;
      reader.cell = island;
      try {
        return value.decode(reader);
      } finally {
        reader.cell = outer;
      }
    },
  };
}

/**
 * A shared reference of a crate that reads the addresses of what it refers to, the `Ref` of where
 * that lies: it crosses as what it refers to, a value of the type `kind` names. One the island
 * gives back to a value the call lent it is the program's reference to that value
 * (`givingLentValues`), one to the island's own memory lies there, and the address of any other is
 * refused where it is read.
 */
export function addressed<T>(value: Wire<T>, kind: string): Wire<Ref<T>> {
  return {
    encode(writer, reference) {
      if (writer.lentValues !== undefined) {
        noteLentValues(writer.lentValues, writer.length, [{ kind, reference, wire: value, lying: () => placeOfRef(reference) }]);
      }
      value.encode(writer, reference.v);
    },
    decode(reader) {
      const given = takeGivenReference(reader);
      const read = value.decode(reader);
      if (given === undefined) return cell(read);
      switch (given.refers) {
        case "island":
          return new PlacedRef(cell(read), fixedPlace(given.at));
        case "lent": {
          const lent = given.own.find((noted) => noted.kind === kind)?.reference;
          if (lent === undefined) {
            const part = given.parts.find((found) => found.kind === kind);
            if (part === undefined || !holdsLike(part.place, read)) return new UnplacedRef(cell(read));
            return part.lying === undefined ? new UnplacedRef(part.place) : new PlacedRef(part.place, part.lying);
          }
          if (!holdsLike(lent, read)) {
            throw new Error("the island gave back a reference to a value of another type than it was lent");
          }
          return lent;
        }
      }
    },
  };
}

/**
 * A shared reference to an object, of the type `kind` names, which is that object: one the island
 * gives back to what the call lent it is the program's object, or the object in it the island
 * says, and one to the island's own memory lies there.
 */
export function referred<T extends object>(value: Wire<T>, kind: string): Wire<T> {
  return {
    ...value,
    encode(writer, object) {
      if (writer.lentValues !== undefined) {
        noteLentValues(writer.lentValues, writer.length, [
          { kind, reference: cell(object), wire: value, lying: () => new PlaceAddress(object, 0n) },
        ]);
      }
      value.encode(writer, object);
    },
    decode(reader) {
      const given = takeGivenReference(reader);
      const read = value.decode(reader);
      switch (given?.refers) {
        case "island":
          placePart(read, fixedPlace(given.at));
          return read;
        case "lent": {
          const lent = given.own.find((noted) => noted.kind === kind)?.reference;
          if (lent !== undefined) return holdsLike(lent, read) ? lent.v : read;
          const part = given.parts.find((found) => found.kind === kind);
          if (part === undefined || !holdsLike(part.place, read)) return read;
          const object = part.place.v;
          if (part.lying !== undefined) placePart(object, part.lying);
          return object;
        }
        case undefined:
          return read;
      }
    },
  };
}

/** A slice of elements of `kind`, a type's name, which a reference the island gives back may be into. */
export function lentRun<T, Input>(value: Wire<T, Input>, kind: string): Wire<T, Input> {
  return {
    ...value,
    encode(writer, elements) {
      if (writer.lentValues !== undefined) {
        noteLentValues(writer.lentValues, writer.length, [
          { kind, reference: cell(elements), wire: value, lying: () => undefined },
        ]);
      }
      value.encode(writer, elements);
    },
    decode: (reader) => value.decode(reader),
  };
}

/** A shared reference whose address the crate reads nowhere, held as what it refers to, `value`. */
export function passed<T, Input>(value: Wire<T, Input>): Wire<T, Input> {
  return {
    ...value,
    encode: (writer, written) => value.encode(writer, written),
    decode(reader) {
      takeGivenReference(reader);
      return value.decode(reader);
    },
  };
}

/**
 * `writer`, of a call whose answer may give back a shared reference to a value it lends: it notes
 * where it writes each, and the answer says after it where each reference it gives refers (`lent_values.rs`),
 * whose parts lie as `layouts` says, in what it lends and in the allocations it shares with `island`.
 */
export function givingLentValues(writer: Writer, layouts?: LentLayouts, island?: Island): Writer {
  writer.lentValues = new Map();
  writer.lentLayouts = layouts;
  writer.sharedValues = (link) => island === undefined ? undefined : sharedValue(island, link);
  return writer;
}

/** Whether `lent` refers to a value of the kind `read` is, as the island's same type has. */
function holdsLike<T>(lent: Ref<unknown>, read: T): lent is Ref<T> {
  const held = lent.v;
  if (typeof held !== typeof read) return false;
  if (typeof held !== "object" || held === null) return true;
  return read !== null && Object.getPrototypeOf(held) === Object.getPrototypeOf(read);
}
