// `net::SocketAddrV4`, `net::SocketAddrV6` and `net::SocketAddr`: an address and a port, and for
// version six a flow and a scope. Each is an object a binding owns, copied where Rust copies it,
// and a setter replaces the value the `&mut` that names it holds.

import type { Ref } from "../lang/ref.ts";
import type { IpAddr } from "./ip.ts";
import { type Ipv4Addr, textV4, UNSPECIFIED_V4 } from "./v4.ts";
import { type Ipv6Addr, textV6, UNSPECIFIED_V6 } from "./v6.ts";

export interface SocketAddrV4 {
	readonly ip: Ipv4Addr;
	readonly port: number;
}

export interface SocketAddrV6 {
	readonly ip: Ipv6Addr;
	readonly port: number;
	readonly flowinfo: number;
	readonly scopeId: number;
}

export type SocketAddr =
	| { readonly tag: "V4"; readonly 0: SocketAddrV4 }
	| { readonly tag: "V6"; readonly 0: SocketAddrV6 };

export function newSocketV4(ip: Ipv4Addr, port: number): SocketAddrV4 {
	return { ip, port };
}

export function newSocketV6(ip: Ipv6Addr, port: number, flowinfo: number, scopeId: number): SocketAddrV6 {
	return { ip, port, flowinfo, scopeId };
}

export function ipSocketV4(address: SocketAddrV4): Ipv4Addr {
	return address.ip;
}

export function ipSocketV6(address: SocketAddrV6): Ipv6Addr {
	return address.ip;
}

export function portSocketV4(address: SocketAddrV4): number {
	return address.port;
}

export function portSocketV6(address: SocketAddrV6): number {
	return address.port;
}

export function setIpSocketV4(address: Ref<SocketAddrV4>, ip: Ipv4Addr): undefined {
	address.v = { ...address.v, ip };
}

export function setIpSocketV6(address: Ref<SocketAddrV6>, ip: Ipv6Addr): undefined {
	address.v = { ...address.v, ip };
}

export function setPortSocketV4(address: Ref<SocketAddrV4>, port: number): undefined {
	address.v = { ...address.v, port };
}

export function setPortSocketV6(address: Ref<SocketAddrV6>, port: number): undefined {
	address.v = { ...address.v, port };
}

export function flowinfoSocketV6(address: SocketAddrV6): number {
	return address.flowinfo;
}

export function setFlowinfoSocketV6(address: Ref<SocketAddrV6>, flowinfo: number): undefined {
	address.v = { ...address.v, flowinfo };
}

export function scopeIdSocketV6(address: SocketAddrV6): number {
	return address.scopeId;
}

export function setScopeIdSocketV6(address: Ref<SocketAddrV6>, scopeId: number): undefined {
	address.v = { ...address.v, scopeId };
}

/** `SocketAddr::new`: a version-six one with no flow and no scope. */
export function newSocket(ip: IpAddr, port: number): SocketAddr {
	return ip.tag === "V4"
		? { tag: "V4", 0: newSocketV4(ip[0], port) }
		: { tag: "V6", 0: newSocketV6(ip[0], port, 0, 0) };
}

export function ipSocket(address: SocketAddr): IpAddr {
	return address.tag === "V4" ? { tag: "V4", 0: address[0].ip } : { tag: "V6", 0: address[0].ip };
}

/** `SocketAddr::set_ip`: an address of the other version makes it anew, keeping its port. */
export function setIpSocket(address: Ref<SocketAddr>, ip: IpAddr): undefined {
	const current = address.v;
	if (current.tag === "V4" && ip.tag === "V4") {
		address.v = { tag: "V4", 0: { ...current[0], ip: ip[0] } };
	} else if (current.tag === "V6" && ip.tag === "V6") {
		address.v = { tag: "V6", 0: { ...current[0], ip: ip[0] } };
	} else {
		address.v = newSocket(ip, current[0].port);
	}
}

export function portSocket(address: SocketAddr): number {
	return address[0].port;
}

export function setPortSocket(address: Ref<SocketAddr>, port: number): undefined {
	const current = address.v;
	address.v = current.tag === "V4"
		? { tag: "V4", 0: { ...current[0], port } }
		: { tag: "V6", 0: { ...current[0], port } };
}

export function isIpv4Socket(address: SocketAddr): boolean {
	return address.tag === "V4";
}

export function isIpv6Socket(address: SocketAddr): boolean {
	return address.tag === "V6";
}

/** `SocketAddr::unspecified_from`: the unspecified address and port zero, keeping a version-six one's flow and scope. */
export function unspecifiedFromSocket(address: SocketAddr): SocketAddr {
	return address.tag === "V4"
		? { tag: "V4", 0: newSocketV4(UNSPECIFIED_V4, 0) }
		: { tag: "V6", 0: newSocketV6(UNSPECIFIED_V6, 0, address[0].flowinfo, address[0].scopeId) };
}

export function socketOfV4(address: SocketAddrV4): SocketAddr {
	return { tag: "V4", 0: address };
}

export function socketOfV6(address: SocketAddrV6): SocketAddr {
	return { tag: "V6", 0: address };
}

export function textSocketV4(address: SocketAddrV4): string {
	return `${textV4(address.ip)}:${address.port}`;
}

export function textSocketV6(address: SocketAddrV6): string {
	const scope = address.scopeId === 0 ? "" : `%${address.scopeId}`;
	return `[${textV6(address.ip)}${scope}]:${address.port}`;
}

export function textSocket(address: SocketAddr): string {
	return address.tag === "V4" ? textSocketV4(address[0]) : textSocketV6(address[0]);
}

/** `From<(I, u16)>`: the address made an `IpAddr` by `ip`, its `Into`, and the port. */
export function fromPair<Address>(pair: readonly [Address, number], ip: (address: Address) => IpAddr): SocketAddr {
	return newSocket(ip(pair[0]), pair[1]);
}
