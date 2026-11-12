// `net::IpAddr`, shaped like Rust's payload enum: a version-four or version-six address.

import {
	isBenchmarkingV4,
	isDocumentationV4,
	isGlobalV4,
	isLoopbackV4,
	isMulticastV4,
	isUnspecifiedV4,
	octetsV4,
	textV4,
	UNSPECIFIED_V4,
	type Ipv4Addr,
} from "./v4.ts";
import {
	isBenchmarkingV6,
	isDocumentationV6,
	isGlobalV6,
	isLoopbackV6,
	isMulticastV6,
	isUnspecifiedV6,
	octetsV6,
	textV6,
	toCanonicalV6,
	UNSPECIFIED_V6,
	type Ipv6Addr,
} from "./v6.ts";

export type IpAddr =
	| { readonly tag: "V4"; readonly 0: Ipv4Addr }
	| { readonly tag: "V6"; readonly 0: Ipv6Addr };

export function isUnspecifiedIp(address: IpAddr): boolean {
	return address.tag === "V4" ? isUnspecifiedV4(address[0]) : isUnspecifiedV6(address[0]);
}

export function isLoopbackIp(address: IpAddr): boolean {
	return address.tag === "V4" ? isLoopbackV4(address[0]) : isLoopbackV6(address[0]);
}

export function isGlobalIp(address: IpAddr): boolean {
	return address.tag === "V4" ? isGlobalV4(address[0]) : isGlobalV6(address[0]);
}

export function isMulticastIp(address: IpAddr): boolean {
	return address.tag === "V4" ? isMulticastV4(address[0]) : isMulticastV6(address[0]);
}

export function isDocumentationIp(address: IpAddr): boolean {
	return address.tag === "V4" ? isDocumentationV4(address[0]) : isDocumentationV6(address[0]);
}

export function isBenchmarkingIp(address: IpAddr): boolean {
	return address.tag === "V4" ? isBenchmarkingV4(address[0]) : isBenchmarkingV6(address[0]);
}

export function isIpv4Ip(address: IpAddr): boolean {
	return address.tag === "V4";
}

export function isIpv6Ip(address: IpAddr): boolean {
	return address.tag === "V6";
}

/** `IpAddr::to_canonical`: a mapped version-six address as the version-four one it maps. */
export function toCanonicalIp(address: IpAddr): IpAddr {
	return address.tag === "V4" ? address : toCanonicalV6(address[0]);
}

/** `IpAddr::as_octets`: the address's four or sixteen octets. */
export function asOctetsIp(address: IpAddr): number[] {
	return address.tag === "V4" ? octetsV4(address[0]) : octetsV6(address[0]);
}

/** `IpAddr::unspecified_from`: the unspecified address of the same version. */
export function unspecifiedFromIp(address: IpAddr): IpAddr {
	return address.tag === "V4" ? { tag: "V4", 0: UNSPECIFIED_V4 } : { tag: "V6", 0: UNSPECIFIED_V6 };
}

/** `From<IpAddr>` of itself, as `Into<IpAddr>` hands an `IpAddr` to a socket address. */
export function sameIp(address: IpAddr): IpAddr {
	return address;
}

export function v4Ip(address: Ipv4Addr): IpAddr {
	return { tag: "V4", 0: address };
}

export function v6Ip(address: Ipv6Addr): IpAddr {
	return { tag: "V6", 0: address };
}

/** The address's text, as its `Display` writes it before padding. */
export function textIp(address: IpAddr): string {
	return address.tag === "V4" ? textV4(address[0]) : textV6(address[0]);
}
