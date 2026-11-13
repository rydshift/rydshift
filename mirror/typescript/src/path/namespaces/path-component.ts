// The `PathComponent` namespace, of `Component`, `Prefix` and `PrefixComponent`.
export { componentBytes as asOsStr, isVerbatim, prefixBytes, prefixKind } from "../components.ts";
export {
	CloneComponent as Clone,
	CloneComponent as Copy,
	DebugComponent as Debug,
	DebugPrefix,
	DebugPrefixComponent,
	EqComponent as PartialEq,
	EqPrefix,
	EqPrefixComponent,
	HashComponent as Hash,
	HashPrefix,
	HashPrefixComponent,
	OrdComponent as Ord,
	OrdComponent as PartialOrd,
	OrdPrefix,
	OrdPrefixComponent,
} from "../records.ts";
