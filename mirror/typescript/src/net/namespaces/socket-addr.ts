// The `SocketAddr` namespace: exactly the functions and records generated code reaches through it.
export {
	fromPair,
	ipSocket as ip,
	isIpv4Socket as isIpv4,
	isIpv6Socket as isIpv6,
	newSocket as new,
	portSocket as port,
	setIpSocket as setIp,
	setPortSocket as setPort,
	socketOfV4 as fromV4,
	socketOfV6 as fromV6,
	unspecifiedFromSocket as unspecifiedFrom,
} from "../socket.ts";
export { parseSocket as parseAscii } from "../parse.ts";
export {
	CloneSocket as Clone,
	CloneSocket as Copy,
	EqSocket as PartialEq,
	FromStrSocket as FromStr,
	HashSocket as Hash,
	OrdSocket as Ord,
	OrdSocket as PartialOrd,
	ShownSocket as Debug,
	ShownSocket as Display,
} from "../records.ts";
