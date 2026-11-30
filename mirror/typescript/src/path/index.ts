import type {
	Ancestors as AncestorsObject,
	Component as ComponentValue,
	Components as ComponentsObject,
	PathIter as PathIterObject,
	Prefix,
	PrefixComponent,
} from "./components.ts";
import type { OsBytes } from "./os-str.ts";
import type { NormalizeError as NormalizeErrorObject, StripPrefixError as StripPrefixErrorObject } from "./path.ts";
export * as OsStr from "./namespaces/os-str.ts";
export type OsStrType = OsBytes;
export * as Path from "./namespaces/path.ts";
export type PathType = OsBytes;
export * as PathComponent from "./namespaces/path-component.ts";
export type PathComponentType = ComponentValue;
export * as PathComponents from "./namespaces/path-components.ts";
export type PathComponentsType = ComponentsObject;
export * as PathIter from "./namespaces/path-iter.ts";
export type PathIterType = PathIterObject;
export * as PathAncestors from "./namespaces/path-ancestors.ts";
export type PathAncestorsType = AncestorsObject;
export * as StripPrefixError from "./namespaces/strip-prefix-error.ts";
export type StripPrefixErrorType = StripPrefixErrorObject;
export * as NormalizeError from "./namespaces/normalize-error.ts";
export type NormalizeErrorType = NormalizeErrorObject;
export * as PathPrefix from "./namespaces/path-prefix.ts";
export type PathPrefixType = Prefix;
export * as PathPrefixComponent from "./namespaces/path-prefix-component.ts";
export type PathPrefixComponentType = PrefixComponent;
