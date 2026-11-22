// The standard library's impls of the operator traits for `String` and `Cow<str>` where a string
// is held as an object that knows its room: `+` gives the left side back with the right side
// appended, as `+=` appends it.
import type { Cow } from "../borrow/cow.ts";
import { textLength } from "../str/utf8.ts";
import { add, pushStr, withCapacity } from "./basics.ts";
import type { RustString } from "./rust-string.ts";

/** `String + &str`. */
export const Add = { add };

/** What a `Cow<str>` borrows or owns. */
function textOf(value: Cow<string, RustString>): string {
  return value.tag === "Borrowed" ? value[0] : value[0].text;
}

/**
 * `Cow<str>`'s `+=`, as Rust's: an empty left side becomes the right side; otherwise a borrow is
 * first made a string with room for both, and the right side pushed onto what it owns.
 */
function appended(value: Cow<string, RustString>, rhs: Cow<string, RustString>): Cow<string, RustString> {
  const left = textOf(value);
  if (left.length === 0) return rhs;
  const right = textOf(rhs);
  if (right.length === 0) return value;
  if (value.tag === "Owned") return { tag: "Owned", 0: pushStr(value[0], right) };
  const owned = pushStr(withCapacity(textLength(left) + textLength(right)), left);
  return { tag: "Owned", 0: pushStr(owned, right) };
}

/** `Cow<str> + &str`. */
export const CowAdd = {
  add: (value: Cow<string, RustString>, text: string): Cow<string, RustString> => appended(value, { tag: "Borrowed", 0: text }),
};

/** `Cow<str> + Cow<str>`. */
export const CowAddCow = { add: appended };
