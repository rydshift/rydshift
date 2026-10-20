import { describe, expect, it } from "vitest";
import type { IdlType, Member } from "./idl.ts";
import { implied } from "./iterables.ts";
import type { OwnedMember } from "./model.ts";

function named(name: string): IdlType {
	return { generic: "", nullable: false, union: false, name, parts: [], extAttrs: [] };
}

function owned(member: Member): OwnedMember {
	return { member, spec: "spec", exposure: new Set(["Window"]), owner: "Things" };
}

function names(members: readonly OwnedMember[]): string[] {
	return members.map(({ member }) => ("name" in member ? member.name : member.kind));
}

describe("implied", () => {
	it("gives a value iterable its values, and a pair iterable its entries, keys and values", () => {
		expect(names(implied(owned({ kind: "iterable", types: [named("Node")], readonly: false }), "Things"))).toEqual(["values"]);
		const pairs = implied(owned({ kind: "iterable", types: [named("DOMString"), named("Node")], readonly: false }), "Things");
		expect(names(pairs)).toEqual(["entries", "keys", "values"]);
		const [entries] = pairs;
		expect(entries?.member).toMatchObject({ kind: "operation", type: { generic: "iterator", parts: [{ name: "DOMString" }, { name: "Node" }] } });
	});

	it("gives a maplike what a map has to read, and what changes it unless it is read-only", () => {
		const types = [named("DOMString"), named("long")];
		expect(names(implied(owned({ kind: "maplike", types, readonly: true }), "Things"))).toEqual(["size", "get", "has", "entries", "keys", "values"]);
		expect(names(implied(owned({ kind: "maplike", types, readonly: false }), "Things"))).toEqual(["size", "get", "has", "entries", "keys", "values", "set", "delete", "clear"]);
	});

	it("gives a setlike what a set has, and an async iterable nothing", () => {
		expect(names(implied(owned({ kind: "setlike", types: [named("DOMString")], readonly: false }), "Things"))).toEqual(["size", "has", "values", "add", "delete", "clear"]);
		expect(implied(owned({ kind: "async iterable", types: [named("Chunk")], readonly: false }), "Things")).toEqual([]);
	});

	it("leaves any other member as it is", () => {
		const member: Member = { kind: "const", name: "LIMIT", type: named("short"), value: "1" };
		expect(implied(owned(member), "Things").map((entry) => entry.member)).toEqual([member]);
	});
});
