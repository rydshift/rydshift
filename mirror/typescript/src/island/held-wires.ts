// Wires of what the program holds in a place of its own as it crosses: the value of a cell of an
// island, and a shared reference whose address the crate reads.
import type { Island } from "./island.ts";
import { cell, type Ref } from "../lang/ref.ts";
import { noteLentValues, type Reader, type Wire, type Writer } from "./wire.ts";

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
 * (`givingLentValues`); any other lies where the island has it, in no place of the program's.
 */
export function addressed<T>(value: Wire<T>, kind: string): Wire<Ref<T>> {
  return {
    encode(writer, reference) {
      if (writer.lentValues !== undefined) noteLentValues(writer.lentValues, writer.length, [{ kind, reference }]);
      value.encode(writer, reference.v);
    },
    decode(reader) {
      const lent = reader.lentValues.get(reader.at)?.find((noted) => noted.kind === kind)?.reference;
      const read = value.decode(reader);
      if (lent === undefined) return cell(read);
      if (!holdsLike(lent, read)) {
        throw new Error("the island gave back a reference to a value of another type than it was lent");
      }
      return lent;
    },
  };
}

/**
 * `writer`, of a call whose answer may give back a shared reference to a value it lends: it notes
 * where it writes each, and the answer says after it which it gives back (`lent_values.rs`).
 */
export function givingLentValues(writer: Writer): Writer {
  writer.lentValues = new Map();
  return writer;
}

/** Whether `lent` refers to a value of the kind `read` is, as the island's same type has. */
function holdsLike<T>(lent: Ref<unknown>, read: T): lent is Ref<T> {
  const held = lent.v;
  if (typeof held !== typeof read) return false;
  if (typeof held !== "object" || held === null) return true;
  return read !== null && Object.getPrototypeOf(held) === Object.getPrototypeOf(read);
}
