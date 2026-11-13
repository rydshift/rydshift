// The `PathPrefixComponent` namespace, of `path::PrefixComponent`.
export { prefixBytes as asOsStr, prefixKind as kind } from "../components.ts";
export {
	ClonePrefixComponent as Clone,
	ClonePrefixComponent as Copy,
	DebugPrefixComponent as Debug,
	EqPrefixComponent as PartialEq,
	HashPrefixComponent as Hash,
	OrdPrefixComponent as Ord,
	OrdPrefixComponent as PartialOrd,
} from "../records.ts";
