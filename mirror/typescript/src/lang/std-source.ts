// Where the program's build read the standard library's source, which places each of the
// library's own panics, as the program's crate sets it before anything translated runs.
import { at } from "./location.ts";
import { setStdPlacement } from "./std-site.ts";

/** Places every site as the program's build did, which read the library's source at `source`. */
export function setStdSource(source: string): undefined {
	setStdPlacement((site) => at(site.compiled ? site.file : `${source}${site.file}`, site.line, site.column));
}
