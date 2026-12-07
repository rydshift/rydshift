// The records of the addresses: each writes its text padded as `Formatter::pad` pads, for its
// `Display` and its `Debug` alike; compares as Rust's derives and impls do, a version-four
// address before a version-six one; and hashes the bytes a little-endian target hashes.

import type { Ordering } from "../cmp/cmp.ts";
import { debugTuple, fieldDebugTuple, finishDebugTuple } from "../fmt/builders.ts";
import { pad, writeStrFormatter } from "../fmt/fmt.ts";
import { type Hasher, writeIsize, writeU128, writeU16, writeU32 } from "../hash/hash.ts";
import type { Clone, Debug, Display, FromStr, Hash, Ord, PartialEq, PartialOrd } from "../lang/traits.ts";
import { type IpAddr, textIp } from "./ip.ts";
import {
	AddrParseError,
	addrParseErrorMessage,
	fromStrIp,
	fromStrIpv4,
	fromStrIpv6,
	fromStrSocket,
	fromStrSocketV4,
	fromStrSocketV6,
} from "./parse.ts";
import { type SocketAddr, type SocketAddrV4, type SocketAddrV6, textSocket, textSocketV4, textSocketV6 } from "./socket.ts";
import { type Ipv4Addr, textV4 } from "./v4.ts";
import { type Ipv6Addr, type Ipv6MulticastScope, textV6 } from "./v6.ts";
import { errorRecord } from "../lang/dyn.ts";

function order(left: number | bigint, right: number | bigint): Ordering {
	return left < right ? "Less" : left > right ? "Greater" : "Equal";
}

function then(first: Ordering, next: () => Ordering): Ordering {
	return first === "Equal" ? next() : first;
}

function swapped32(bits: number): number {
	return (((bits & 0xff) << 24) | ((bits & 0xff00) << 8) | ((bits >>> 8) & 0xff00) | (bits >>> 24)) >>> 0;
}

function swapped128(bits: bigint): bigint {
	let swapped = 0n;
	for (let index = 0; index < 16; index += 1) swapped = (swapped << 8n) | ((bits >> BigInt(index * 8)) & 0xffn);
	return swapped;
}

/** A record of `Display` and `Debug` alike, writing `text` padded. */
function shown<T>(text: (value: T) => string): Display<T> & Debug<T> {
	return { fmt: (value, formatter) => pad(formatter, text(value)) };
}

export const ShownIpv4: Display<Ipv4Addr> & Debug<Ipv4Addr> = shown(textV4);
export const ShownIpv6: Display<Ipv6Addr> & Debug<Ipv6Addr> = shown(textV6);
export const ShownIp: Display<IpAddr> & Debug<IpAddr> = shown(textIp);
export const ShownSocketV4: Display<SocketAddrV4> & Debug<SocketAddrV4> = shown(textSocketV4);
export const ShownSocketV6: Display<SocketAddrV6> & Debug<SocketAddrV6> = shown(textSocketV6);
export const ShownSocket: Display<SocketAddr> & Debug<SocketAddr> = shown(textSocket);

/** An address held as its bits: equal, ordered and copied as they are. */
export const EqIpv4: PartialEq<Ipv4Addr> = { isEq: true, eq: (left, right) => left === right };
export const OrdIpv4: Ord<Ipv4Addr> & PartialOrd<Ipv4Addr> = {
	cmp: order,
	partialCmp: order,
};
export const EqIpv6: PartialEq<Ipv6Addr> = { isEq: true, eq: (left, right) => left === right };
export const OrdIpv6: Ord<Ipv6Addr> & PartialOrd<Ipv6Addr> = {
	cmp: order,
	partialCmp: order,
};
export const CloneBits: Clone<number> & Clone<bigint> = { clone: <T>(value: T): T => value };

/** `u32::from_ne_bytes(octets)` hashed, as `Ipv4Addr`'s `Hash` writes it. */
export const HashIpv4: Hash<Ipv4Addr> = {
	hash: (value, state) => writeU32(state, swapped32(value)),
};

/** `u128::from_ne_bytes(octets)` hashed, as `Ipv6Addr`'s `Hash` writes it. */
export const HashIpv6: Hash<Ipv6Addr> = {
	hash: (value, state) => writeU128(state, swapped128(value)),
};

function cmpIp(left: IpAddr, right: IpAddr): Ordering {
	if (left.tag === "V4" && right.tag === "V4") return order(left[0], right[0]);
	if (left.tag === "V6" && right.tag === "V6") return order(left[0], right[0]);
	return left.tag === "V4" ? "Less" : "Greater";
}

export const EqIp: PartialEq<IpAddr> = {
	isEq: true,
	eq: (left, right) => left.tag === right.tag && left[0] === right[0],
};
export const OrdIp: Ord<IpAddr> & PartialOrd<IpAddr> = { cmp: cmpIp, partialCmp: cmpIp };
export const CloneIp: Clone<IpAddr> = { clone: (value) => value };

/** The derived `Hash`: the variant's index as an `isize`, then the address. */
export const HashIp: Hash<IpAddr> = {
	hash: (value, state: Hasher) => {
		writeIsize(state, value.tag === "V4" ? 0 : 1);
		return value.tag === "V4" ? HashIpv4.hash(value[0], state) : HashIpv6.hash(value[0], state);
	},
};

/** An `IpAddr` beside one version's address: equal where it is of that version and that address, and otherwise ordered by version. */
export const EqIpIpv4: PartialEq<IpAddr, Ipv4Addr> = { eq: (left, right) => left.tag === "V4" && left[0] === right };
export const EqIpv4Ip: PartialEq<Ipv4Addr, IpAddr> = { eq: (left, right) => right.tag === "V4" && right[0] === left };
export const EqIpIpv6: PartialEq<IpAddr, Ipv6Addr> = { eq: (left, right) => left.tag === "V6" && left[0] === right };
export const EqIpv6Ip: PartialEq<Ipv6Addr, IpAddr> = { eq: (left, right) => right.tag === "V6" && right[0] === left };
export const OrdIpIpv4: PartialOrd<IpAddr, Ipv4Addr> = {
	partialCmp: (left, right) => left.tag === "V4" ? order(left[0], right) : "Greater",
};
export const OrdIpv4Ip: PartialOrd<Ipv4Addr, IpAddr> = {
	partialCmp: (left, right) => right.tag === "V4" ? order(left, right[0]) : "Less",
};
export const OrdIpIpv6: PartialOrd<IpAddr, Ipv6Addr> = {
	partialCmp: (left, right) => left.tag === "V6" ? order(left[0], right) : "Less",
};
export const OrdIpv6Ip: PartialOrd<Ipv6Addr, IpAddr> = {
	partialCmp: (left, right) => right.tag === "V6" ? order(left, right[0]) : "Greater",
};

function cmpSocketV4(left: SocketAddrV4, right: SocketAddrV4): Ordering {
	return then(order(left.ip, right.ip), () => order(left.port, right.port));
}

function cmpSocketV6(left: SocketAddrV6, right: SocketAddrV6): Ordering {
	return then(
		order(left.ip, right.ip),
		() => then(order(left.port, right.port), () => then(order(left.flowinfo, right.flowinfo), () => order(left.scopeId, right.scopeId))),
	);
}

function cmpSocket(left: SocketAddr, right: SocketAddr): Ordering {
	if (left.tag === "V4" && right.tag === "V4") return cmpSocketV4(left[0], right[0]);
	if (left.tag === "V6" && right.tag === "V6") return cmpSocketV6(left[0], right[0]);
	return left.tag === "V4" ? "Less" : "Greater";
}

export const EqSocketV4: PartialEq<SocketAddrV4> = { isEq: true, eq: (left, right) => cmpSocketV4(left, right) === "Equal" };
export const EqSocketV6: PartialEq<SocketAddrV6> = { isEq: true, eq: (left, right) => cmpSocketV6(left, right) === "Equal" };
export const EqSocket: PartialEq<SocketAddr> = { isEq: true, eq: (left, right) => cmpSocket(left, right) === "Equal" };
export const OrdSocketV4: Ord<SocketAddrV4> & PartialOrd<SocketAddrV4> = { cmp: cmpSocketV4, partialCmp: cmpSocketV4 };
export const OrdSocketV6: Ord<SocketAddrV6> & PartialOrd<SocketAddrV6> = { cmp: cmpSocketV6, partialCmp: cmpSocketV6 };
export const OrdSocket: Ord<SocketAddr> & PartialOrd<SocketAddr> = { cmp: cmpSocket, partialCmp: cmpSocket };

/** A socket address is never changed in place: a setter replaces it whole, so a clone is itself. */
export const CloneSocketV4: Clone<SocketAddrV4> = { clone: (value) => value };
export const CloneSocketV6: Clone<SocketAddrV6> = { clone: (value) => value };
/** A `SocketAddr`'s variant may be replaced through a borrow of its payload, so a clone is an object of its own. */
export const CloneSocket: Clone<SocketAddr> = {
	clone: (value) => value.tag === "V4" ? { tag: "V4", 0: value[0] } : { tag: "V6", 0: value[0] },
};

/** The derived `Hash`: each field in order. */
export const HashSocketV4: Hash<SocketAddrV4> = {
	hash: (value, state) => {
		HashIpv4.hash(value.ip, state);
		return writeU16(state, value.port);
	},
};
export const HashSocketV6: Hash<SocketAddrV6> = {
	hash: (value, state) => {
		HashIpv6.hash(value.ip, state);
		writeU16(state, value.port);
		writeU32(state, value.flowinfo);
		return writeU32(state, value.scopeId);
	},
};
export const HashSocket: Hash<SocketAddr> = {
	hash: (value, state) => {
		writeIsize(state, value.tag === "V4" ? 0 : 1);
		return value.tag === "V4" ? HashSocketV4.hash(value[0], state) : HashSocketV6.hash(value[0], state);
	},
};

export const FromStrIp: FromStr<IpAddr, AddrParseError> = { fromStr: fromStrIp };
export const FromStrIpv4: FromStr<Ipv4Addr, AddrParseError> = { fromStr: fromStrIpv4 };
export const FromStrIpv6: FromStr<Ipv6Addr, AddrParseError> = { fromStr: fromStrIpv6 };
export const FromStrSocket: FromStr<SocketAddr, AddrParseError> = { fromStr: fromStrSocket };
export const FromStrSocketV4: FromStr<SocketAddrV4, AddrParseError> = { fromStr: fromStrSocketV4 };
export const FromStrSocketV6: FromStr<SocketAddrV6, AddrParseError> = { fromStr: fromStrSocketV6 };

/** `AddrParseError`'s message, padded as `str`'s `Display` pads. */
export const DisplayAddrParseError: Display<AddrParseError> = {
	fmt: (value, formatter) => pad(formatter, addrParseErrorMessage(value)),
};

/** The derived `Debug` of a tuple struct of a fieldless enum: `AddrParseError(Ipv4)`. */
export const DebugAddrParseError: Debug<AddrParseError> = {
	fmt: (value, formatter) =>
		finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "AddrParseError"), value.kind, {
			fmt: (kind: string, inner) => writeStrFormatter(inner, kind),
		})),
};

export const EqAddrParseError: PartialEq<AddrParseError> = { isEq: true, eq: (left, right) => left.kind === right.kind };
export const CloneAddrParseError: Clone<AddrParseError> = { clone: (value) => new AddrParseError(value.kind) };
export const ErrorAddrParseError = errorRecord((_value: AddrParseError): null => null);

/** The variants of `Ipv6MulticastScope`, each at its discriminant. */
const SCOPES = [
	"Reserved0",
	"InterfaceLocal",
	"LinkLocal",
	"RealmLocal",
	"AdminLocal",
	"SiteLocal",
	"Unassigned6",
	"Unassigned7",
	"OrganizationLocal",
	"Unassigned9",
	"UnassignedA",
	"UnassignedB",
	"UnassignedC",
	"UnassignedD",
	"Global",
	"ReservedF",
];

function scopeName(scope: Ipv6MulticastScope): string {
	const name = SCOPES[scope];
	if (name === undefined) throw new RangeError(`no multicast scope has the discriminant ${scope}`);
	return name;
}

/** A multicast scope: written by its variant's name, and equal, ordered and hashed by its
 * discriminant, as its derived traits are. */
export const DebugScope: Debug<Ipv6MulticastScope> = {
	fmt: (scope, formatter) => writeStrFormatter(formatter, scopeName(scope)),
};
export const EqScope: PartialEq<Ipv6MulticastScope> = { isEq: true, eq: (left, right) => left === right };
export const OrdScope: Ord<Ipv6MulticastScope> & PartialOrd<Ipv6MulticastScope> = {
	cmp: order,
	partialCmp: order,
};
export const HashScope: Hash<Ipv6MulticastScope> = {
	hash: (scope, state) => writeIsize(state, scope),
};
