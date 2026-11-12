// The `IpAddr` namespace: exactly the functions and records generated code reaches through it.
export {
	asOctetsIp as asOctets,
	isBenchmarkingIp as isBenchmarking,
	isDocumentationIp as isDocumentation,
	isGlobalIp as isGlobal,
	isIpv4Ip as isIpv4,
	isIpv6Ip as isIpv6,
	isLoopbackIp as isLoopback,
	isMulticastIp as isMulticast,
	isUnspecifiedIp as isUnspecified,
	sameIp as fromIp,
	toCanonicalIp as toCanonical,
	unspecifiedFromIp as unspecifiedFrom,
	v4Ip as fromIpv4,
	v6Ip as fromIpv6,
} from "../ip.ts";
export { fromOctetsIp4 as fromOctets4, fromOctetsIp16 as fromOctets16, fromSegmentsIp as fromSegments } from "../operators.ts";
export { parseIp as parseAscii } from "../parse.ts";
export {
	CloneIp as Clone,
	CloneIp as Copy,
	EqIp as PartialEq,
	EqIpIpv4 as PartialEqIpv4,
	EqIpIpv6 as PartialEqIpv6,
	FromStrIp as FromStr,
	HashIp as Hash,
	OrdIp as Ord,
	OrdIp as PartialOrd,
	OrdIpIpv4 as PartialOrdIpv4,
	OrdIpIpv6 as PartialOrdIpv6,
	ShownIp as Debug,
	ShownIp as Display,
} from "../records.ts";
