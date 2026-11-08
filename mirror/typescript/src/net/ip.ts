/** A version-four address as its network-order bits. */
export type Ipv4Addr = number;

/** Constants of `Ipv4Addr`. */
export const Ipv4Addr = {
	LOCALHOST: 0x7f00_0001,
};

/** A version-six address as its network-order bits. */
export type Ipv6Addr = bigint;

/** Constants of `Ipv6Addr`. */
export const Ipv6Addr = {
	LOCALHOST: 1n,
};

/** `std::net::IpAddr`, shaped like Rust's payload enum. */
export type IpAddr =
	| { readonly tag: "V4"; readonly 0: Ipv4Addr }
	| { readonly tag: "V6"; readonly 0: Ipv6Addr };

/** Methods of `IpAddr`. */
export const IpAddr = {
	/** `IpAddr::is_ipv4`. */
	isIpv4(address: IpAddr): boolean {
		return address.tag === "V4";
	},
	/** `IpAddr::is_ipv6`. */
	isIpv6(address: IpAddr): boolean {
		return address.tag === "V6";
	},
};
