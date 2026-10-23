// The platform's types, as the WebIDL the bindings are generated from declares them.
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Window } from "./globals/part-020.ts";
import type { Global } from "./globals/part-039.ts";
import type { Constructors } from "./globals/part-065.ts";

export type * from "./globals/part-000.ts";
export type * from "./globals/part-001.ts";
export type * from "./globals/part-002.ts";
export type * from "./globals/part-003.ts";
export type * from "./globals/part-004.ts";
export type * from "./globals/part-005.ts";
export type * from "./globals/part-006.ts";
export type * from "./globals/part-007.ts";
export type * from "./globals/part-008.ts";
export type * from "./globals/part-009.ts";
export type * from "./globals/part-010.ts";
export type * from "./globals/part-011.ts";
export type * from "./globals/part-012.ts";
export type * from "./globals/part-013.ts";
export type * from "./globals/part-014.ts";
export type * from "./globals/part-015.ts";
export type * from "./globals/part-016.ts";
export type * from "./globals/part-017.ts";
export type * from "./globals/part-018.ts";
export type * from "./globals/part-019.ts";
export type * from "./globals/part-020.ts";
export type * from "./globals/part-021.ts";
export type * from "./globals/part-022.ts";
export type * from "./globals/part-023.ts";
export type * from "./globals/part-024.ts";
export type * from "./globals/part-025.ts";
export type * from "./globals/part-026.ts";
export type * from "./globals/part-027.ts";
export type * from "./globals/part-028.ts";
export type * from "./globals/part-029.ts";
export type * from "./globals/part-030.ts";
export type * from "./globals/part-031.ts";
export type * from "./globals/part-032.ts";
export type * from "./globals/part-033.ts";
export type * from "./globals/part-034.ts";
export type * from "./globals/part-035.ts";
export type * from "./globals/part-036.ts";
export type * from "./globals/part-037.ts";
export type * from "./globals/part-038.ts";
export type * from "./globals/part-039.ts";
export type * from "./globals/part-040.ts";
export type * from "./globals/part-041.ts";
export type * from "./globals/part-042.ts";
export type * from "./globals/part-043.ts";
export type * from "./globals/part-044.ts";
export type * from "./globals/part-045.ts";
export type * from "./globals/part-046.ts";
export type * from "./globals/part-047.ts";
export type * from "./globals/part-048.ts";
export type * from "./globals/part-049.ts";
export type * from "./globals/part-050.ts";
export type * from "./globals/part-051.ts";
export type * from "./globals/part-052.ts";
export type * from "./globals/part-053.ts";
export type * from "./globals/part-054.ts";
export type * from "./globals/part-055.ts";
export type * from "./globals/part-056.ts";
export type * from "./globals/part-057.ts";
export type * from "./globals/part-058.ts";
export type * from "./globals/part-059.ts";
export type * from "./globals/part-060.ts";
export type * from "./globals/part-061.ts";
export type * from "./globals/part-062.ts";
export type * from "./globals/part-063.ts";
export type * from "./globals/part-064.ts";
export type * from "./globals/part-065.ts";

/** A function of the platform's, which a callback it gives is. */
export type HostFunction = (...args: never[]) => unknown;

/** The platform's global object: what every scope has, and the globals the bindings read. */
export type Host = Global & Partial<Constructors> & {
	readonly window?: Window;
	readonly globalThis: Global;
};
