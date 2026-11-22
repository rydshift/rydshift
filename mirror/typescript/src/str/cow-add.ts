// The standard library's impls of the operator traits for `String` and `Cow<str>` where text is
// held as itself: `+` gives the left side back with the right side appended, as `+=` appends it.
import type { Cow } from "../borrow/cow.ts";
import { pushStr } from "./operations.ts";

/** `String + &str`. */
export const Add = { add: pushStr };

/** `Cow<str>`'s `+=`, as Rust's: an empty left side becomes the right side, and otherwise the two joined. */
function appended(value: Cow<string, string>, rhs: Cow<string, string>): Cow<string, string> {
  if (value[0].length === 0) return rhs;
  if (rhs[0].length === 0) return value;
  return { tag: "Owned", 0: value[0] + rhs[0] };
}

/** `Cow<str> + &str`. */
export const CowAdd = {
  add: (value: Cow<string, string>, text: string): Cow<string, string> => appended(value, { tag: "Borrowed", 0: text }),
};

/** `Cow<str> + Cow<str>`. */
export const CowAddCow = { add: appended };
