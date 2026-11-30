import type { Cow as CowObject } from "./cow.ts";

export * as Cow from "./namespaces/cow.ts";
export * as Pin from "./namespaces/pin.ts";
export type CowType<B, O> = CowObject<B, O>;
export type { ToOwned } from "./cow.ts";
