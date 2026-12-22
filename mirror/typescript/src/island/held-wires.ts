// Wires of what the program holds in a place of its own as it crosses: the value of a cell of an
// island, and a shared reference whose address the crate reads.
import type { Island } from "./island.ts";
import { cell, type Ref } from "../lang/ref.ts";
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
 * that lies: it crosses as what it refers to, and one the island gives back lies where the island
 * has it, in no place of the program's.
 */
export function addressed<T>(value: Wire<T>): Wire<Ref<T>> {
  return {
    encode(writer, reference) {
      value.encode(writer, reference.v);
    },
    decode(reader) {
      return cell(value.decode(reader));
    },
  };
}
