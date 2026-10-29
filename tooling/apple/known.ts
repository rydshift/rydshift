// What the graphs name without declaring: a structure of C's whose name starts with an
// underscore, which extraction leaves out, and which Swift calls by a type alias with no
// identifier (`NSRange`, of `_NSRange`), written here from its header, which the probe holds to
// what Swift takes, as it does every record; and Swift's own `String`, which the graphs of no
// framework declare, as a type a generic type of the platform's is of.
import type { BoundType } from "./plan.ts";
import { ALWAYS } from "./model.ts";

/** The identifier the generator gives a type it knows by its name alone. */
export function knownPrecise(spelling: string): string {
	return `known:${spelling}`;
}

const INT = { rust: "isize", swift: "Swift.Int" };

/** `NSRange`, Foundation's `struct _NSRange { NSUInteger location; NSUInteger length; }`, which
 * Swift imports with `Int` fields. */
/** `Swift.String`, which a binding takes and gives as Rust's text, as an argument of a generic
 * type: `Binding<String>`, which a text field edits. */
export const SWIFT_STRING: BoundType = {
	precise: "s:SS",
	rust: "SwiftString",
	module: "foundation",
	swift: "Swift.String",
	presence: { macos: ALWAYS, ios: ALWAYS, catalyst: ALWAYS },
	kind: { kind: "text" },
};

export const KNOWN: readonly BoundType[] = [
	SWIFT_STRING,
	{
		precise: knownPrecise("NSRange"),
		rust: "NsRange",
		module: "foundation",
		swift: "Foundation.NSRange",
		presence: { macos: ALWAYS, ios: ALWAYS, catalyst: ALWAYS },
		kind: {
			kind: "record",
			fields: [
				{ swift: "location", rust: "location", type: INT, holds: null },
				{ swift: "length", rust: "length", type: INT, holds: null },
			],
		},
	},
];
