import type { Reader, Wire, Writer } from "./wire.ts";

/**
 * The codec of a type that holds itself, behind a box or in a collection: `make` is handed the
 * codec it makes, for the values of its own type its fields hold, which it reaches only as a
 * value is written or read.
 */
export function recursive<T>(make: (own: Wire<T>) => Wire<T>): Wire<T> {
  const made = new Recursive<T>();
  made.wire = make(made);
  return made;
}

class Recursive<T> implements Wire<T> {
  wire: Wire<T> | null = null;

  encode(writer: Writer, value: T): undefined {
    return this.made().encode(writer, value);
  }

  decode(reader: Reader): T {
    return this.made().decode(reader);
  }

  private made(): Wire<T> {
    if (this.wire === null) throw new Error("rydshift: a codec was used before it was made");
    return this.wire;
  }
}

/**
 * A codec made by `make` the first time it is used, and kept: one a module declares once, ahead
 * of what its codec names.
 */
export function lazy<T>(make: () => Wire<T>): Wire<T> {
  let made: Wire<T> | null = null;
  const wire = (): Wire<T> => {
    made ??= make();
    return made;
  };
  return {
    encode: (writer, value) => wire().encode(writer, value),
    decode: (reader) => wire().decode(reader),
  };
}
