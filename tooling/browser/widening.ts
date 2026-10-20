// What a member gives is typed by what every engine that ships the member gives: an interface an
// engine shipped the member without, a subclass the specification since narrowed the result to,
// is the nearest interface it inherits from that every such engine has. An interface every engine
// has had for 30 months is given wherever it is named.
import type { IdlType, Member } from "./idl.ts";
import { ancestors, type Model } from "./model.ts";
import type { Support, SupportTable } from "./support.ts";

/** What widening reads of the support table. */
type Supports = Pick<SupportTable, "of">;

const ANY_OBJECT: IdlType = { generic: "", nullable: false, union: false, name: "object", parts: [], extAttrs: [] };

/** Whether every core browser that ships `member` shipped `type` in the same release or before. */
export function covers(type: Support, member: Support): boolean {
	for (const [browser, release] of member.since) {
		const shipped = type.since.get(browser);
		if (shipped === undefined || shipped > release) return false;
	}
	return true;
}

/** `member` with what it gives typed by every engine that ships it, as `shipped` says. */
export function widened(model: Model, support: Supports, member: Member, shipped: Support): Member {
	switch (member.kind) {
		case "operation": {
			const type = given(model, support, member.type, shipped);
			return type === member.type ? member : { ...member, type };
		}
		case "attribute": {
			const type = given(model, support, member.type, shipped);
			if (type === member.type) return member;
			// A setter takes what every engine takes, which a wider type would not say.
			if (!member.readonly) throw new Error(`\`${member.name}\` is written as a type an engine that ships it does not give`);
			return { ...member, type };
		}
		case "constructor":
		case "const":
		case "iterable":
		case "async iterable":
		case "maplike":
		case "setlike":
			return member;
	}
}

/**
 * `type`, or the same type where nothing in it is wider for an engine: the same object then. A
 * union is left as it is: an engine without one of its interfaces gives one of the others.
 */
function given(model: Model, support: Supports, type: IdlType, shipped: Support): IdlType {
	if (type.union) return type;
	if (type.parts.length > 0) {
		const parts = type.parts.map((part) => given(model, support, part, shipped));
		return parts.every((part, index) => part === type.parts[index]) ? type : { ...type, parts };
	}
	const name = type.name;
	const declared = name === null ? undefined : model.interfaces.get(name);
	if (name === null || declared === undefined || declared.kind !== "interface") return type;
	const everyEngineGives = (interfaceName: string) => {
		const own = support.of(`api.${interfaceName}`);
		return own !== null && (own.widely || covers(own, shipped));
	};
	if (everyEngineGives(name) || support.of(`api.${name}`) === null) return type;
	const wider = ancestors(model, name).find((ancestor) => everyEngineGives(ancestor.name));
	return { ...(wider === undefined ? ANY_OBJECT : { ...type, name: wider.name }), nullable: type.nullable };
}
