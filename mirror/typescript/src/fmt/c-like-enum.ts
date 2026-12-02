// A derived `Debug` of a fieldless enum, apart from `fmt.ts`: it slices text, and the text family
// stands on what imports `fmt.ts`.
import { slice } from "../str/str.ts";
import { textLength } from "../str/utf8.ts";
import type { Debug } from "../lang/traits.ts";
import { type FmtResult, type Formatter, writeStrFormatter } from "./fmt.ts";

/** `Formatter::debug_c_like_enum_write_str`, which a derived `Debug` of a fieldless enum calls:
 * the name in `names`, separated by spaces, that starts at the byte `start`, as
 * `write_str(names[start..].split(' ').next().unwrap())`. */
export function debugCLikeEnumWriteStr(self: Formatter, names: string, start: number): FmtResult {
	const rest = slice(names, start, textLength(names));
	const space = rest.indexOf(" ");
	return writeStrFormatter(self, space < 0 ? rest : rest.slice(0, space));
}

/** The derived `Debug` of a fieldless enum of the standard library's that the runtime holds as its
 * variant's name: the name, by `write_str`, unpadded. */
export const DebugVariantName: Debug<string> = { fmt: (name, formatter) => writeStrFormatter(formatter, name) };
