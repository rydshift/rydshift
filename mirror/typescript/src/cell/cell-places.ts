// Where the value of each `RefCell` lies whose value's address the program reads: in the cell, at
// the offset Rust lays it out at, which its guards lend it at.
import { PlaceAddress, reserved } from "../lang/address.ts";

const valuePlaces = new WeakMap<object, PlaceAddress>();

/** `cell`, of `size` bytes, whose value lies `offset` bytes into it. */
export function laidOutCell<C extends object>(cell: C, size: bigint, offset: bigint): C {
  reserved(cell, size);
  valuePlaces.set(cell, new PlaceAddress(cell, offset));
  return cell;
}

/** Where the value of `cell` lies, where a borrow of it laid it out. */
export function valuePlace(cell: object): PlaceAddress | undefined {
  return valuePlaces.get(cell);
}
