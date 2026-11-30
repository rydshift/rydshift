import type { IpAddr as IpAddrObject } from "./ip.ts";
import type { AddrParseError as AddrParseErrorObject } from "./parse.ts";
import type {
	SocketAddr as SocketAddrObject,
	SocketAddrV4 as SocketAddrV4Object,
	SocketAddrV6 as SocketAddrV6Object,
} from "./socket.ts";
import type { Ipv4Addr as Ipv4AddrObject } from "./v4.ts";
import type { Ipv6Addr as Ipv6AddrObject, Ipv6MulticastScope as Ipv6MulticastScopeValue } from "./v6.ts";
export * as IpAddr from "./namespaces/ip-addr.ts";
export type IpAddrType = IpAddrObject;
export * as Ipv4Addr from "./namespaces/ipv4-addr.ts";
export type Ipv4AddrType = Ipv4AddrObject;
export * as Ipv6Addr from "./namespaces/ipv6-addr.ts";
export type Ipv6AddrType = Ipv6AddrObject;
export * as Ipv6MulticastScope from "./namespaces/ipv6-multicast-scope.ts";
export type Ipv6MulticastScopeType = Ipv6MulticastScopeValue;
export * as SocketAddr from "./namespaces/socket-addr.ts";
export type SocketAddrType = SocketAddrObject;
export * as SocketAddrV4 from "./namespaces/socket-addr-v4.ts";
export type SocketAddrV4Type = SocketAddrV4Object;
export * as SocketAddrV6 from "./namespaces/socket-addr-v6.ts";
export type SocketAddrV6Type = SocketAddrV6Object;
export * as AddrParseError from "./namespaces/addr-parse-error.ts";
export type AddrParseErrorType = AddrParseErrorObject;
