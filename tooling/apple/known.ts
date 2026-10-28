// What the graphs name without declaring: a structure of C's whose name starts with an
// underscore, which extraction leaves out, and which Swift calls by a type alias with no
// identifier (`NSRange`, of `_NSRange`). Each is written here from its header, and the probe holds
// it to what Swift takes, as it does every record.
import type { BoundType } from "./plan.ts";
import { ALWAYS } from "./model.ts";

/** The identifier the generator gives a type it knows by its name alone. */
export function knownPrecise(spelling: string): string {
	return `known:${spelling}`;
}

const INT = { rust: "isize", swift: "Swift.Int" };

/** `NSRange`, Foundation's `struct _NSRange { NSUInteger location; NSUInteger length; }`, which
 * Swift imports with `Int` fields. */
export const KNOWN: readonly BoundType[] = [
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
