import type { Cow as CowObject } from "./cow.ts";

export * as Cow from "./namespaces/cow.ts";
export type Cow<B, O> = CowObject<B, O>;
export type { ToOwned } from "./cow.ts";
