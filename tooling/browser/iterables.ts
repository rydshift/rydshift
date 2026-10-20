// The members an iterable declaration implies: `iterable<V>` its `values()`, `iterable<K, V>`
// its `entries()`, `keys()` and `values()`, `maplike` and `setlike` what a `Map` or a `Set` has.
// Each is a member like any other, so its support, what it throws and its name follow from
// what it is; an iterator comes back as a copy of what it gives.
import type { Argument, IdlType, Member } from "./idl.ts";
import type { OwnedMember } from "./model.ts";

function named(name: string): IdlType {
	return { generic: "", nullable: false, union: false, name, parts: [], extAttrs: [] };
}

/** `(type or undefined)`: what a JavaScript `Map` gives for a key it does not hold. */
function orUndefined(type: IdlType): IdlType {
	return { generic: "", nullable: false, union: true, name: null, parts: [type, named("undefined")], extAttrs: [] };
}

function iterator(...parts: readonly IdlType[]): IdlType {
	return { generic: "iterator", nullable: false, union: false, name: null, parts, extAttrs: [] };
}

function operation(name: string, type: IdlType, argumentsList: readonly Argument[] = []): Member {
	return { kind: "operation", name, type, arguments: argumentsList, isStatic: false, special: "", extAttrs: [] };
}

function argument(name: string, type: IdlType): Argument {
	return { name, type, optional: false, variadic: false };
}

/** What `owned` is, or the members it implies where it is an iterable declaration. */
export function implied(owned: OwnedMember, interfaceName: string): OwnedMember[] {
	const member = owned.member;
	const members = impliedMembers(member, interfaceName);
	return members === null ? [owned] : members.map((implicit) => ({ ...owned, member: implicit }));
}

function impliedMembers(member: Member, interfaceName: string): Member[] | null {
	const self = named(interfaceName);
	switch (member.kind) {
		case "iterable": {
			const [first, second] = member.types;
			if (first === undefined) return [];
			if (second === undefined) return [operation("values", iterator(first))];
			return [operation("entries", iterator(first, second)), operation("keys", iterator(first)), operation("values", iterator(second))];
		}
		case "maplike": {
			const [key, value] = member.types;
			if (key === undefined || value === undefined) return [];
			const reading: Member[] = [
				{ kind: "attribute", name: "size", type: named("unsigned long"), readonly: true, isStatic: false, extAttrs: [] },
				operation("get", orUndefined(value), [argument("key", key)]),
				operation("has", named("boolean"), [argument("key", key)]),
				operation("entries", iterator(key, value)),
				operation("keys", iterator(key)),
				operation("values", iterator(value)),
			];
			if (member.readonly) return reading;
			return [
				...reading,
				operation("set", self, [argument("key", key), argument("value", value)]),
				operation("delete", named("boolean"), [argument("key", key)]),
				operation("clear", named("undefined")),
			];
		}
		case "setlike": {
			const [value] = member.types;
			if (value === undefined) return [];
			const reading: Member[] = [
				{ kind: "attribute", name: "size", type: named("unsigned long"), readonly: true, isStatic: false, extAttrs: [] },
				operation("has", named("boolean"), [argument("value", value)]),
				operation("values", iterator(value)),
			];
			if (member.readonly) return reading;
			return [
				...reading,
				operation("add", self, [argument("value", value)]),
				operation("delete", named("boolean"), [argument("value", value)]),
				operation("clear", named("undefined")),
			];
		}
		// An async iterable's iterator gives promises, which nothing copies.
		case "async iterable":
			return [];
		case "attribute":
		case "operation":
		case "constructor":
		case "const":
			return null;
	}
}
