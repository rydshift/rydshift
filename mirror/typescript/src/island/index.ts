import type {
	Handle as HandleObject,
	HandleElements as HandleElementsObject,
	WideHandle as WideHandleObject,
} from "./handle.ts";
import type { Island as IslandObject } from "./island.ts";

export * as Island from "./namespaces/island.ts";
export type IslandType = IslandObject;
export type Handle = HandleObject;
export type HandleElements = HandleElementsObject;
export type WideHandle = WideHandleObject;
