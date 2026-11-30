// A panic of the standard library's own, where rustc's build placed it: in a file compiled with
// the library, named as that build named it, or in a file of the library's source the program
// instantiates, named from where the program's build read that source. The runtime's table
// (`std-locations.ts`) holds a constant of each, and the program places them as they are read.
// The table's constants are made as the runtime loads, so this module imports nothing that could
// lead back to them (`std-source.ts` places sites from the program's source).
import type { Location } from "./location.ts";

/** A standard-library panic site, which keeps where the program placed it once it is read. */
export class StdSite {
	placed: Location | undefined = undefined;
	/** The placement `placed` was made under. */
	placement = 0;

	constructor(
		readonly file: string,
		readonly compiled: boolean,
		readonly line: number,
		readonly column: number,
	) {}
}

/** A site in `file` of the library's source, which the program instantiates. */
export function librarySite(file: string, line: number, column: number): StdSite {
	return new StdSite(file, false, line, column);
}

/** A site in `file` as rustc's build named it, compiled with the library. */
export function compiledSite(file: string, line: number, column: number): StdSite {
	return new StdSite(file, true, line, column);
}

/** How the program places a site. */
export type Placement = (site: StdSite) => Location;

let placing: Placement | undefined = undefined;
/** Counts the placements set, so a site placed under an earlier one is placed again. */
let placements = 0;

/** Sets how every site is placed. */
export function setStdPlacement(place: Placement): undefined {
	placing = place;
	placements += 1;
}

/** Sets how every site is placed where nothing has set it yet. */
export function setDefaultStdPlacement(place: Placement): undefined {
	if (placing === undefined) setStdPlacement(place);
}

/** Where the program places `site`, which a check of the library's reports. */
export function stdAt(site: StdSite): Location {
	if (site.placement === placements && site.placed !== undefined) return site.placed;
	if (placing === undefined) throw new Error("rydshift: standard-library panic locations were read before they were set");
	const placed = placing(site);
	site.placed = placed;
	site.placement = placements;
	return placed;
}
