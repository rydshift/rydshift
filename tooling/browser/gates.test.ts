import { describe, expect, it } from "vitest";
import { Gates, placeName, type ProbedCall } from "./gates.ts";
import type { Argument, Field, IdlType } from "./idl.ts";
import type { Dictionary, Model } from "./model.ts";

function named(name: string, nullable = false): IdlType {
	return { generic: "", nullable, union: false, name, parts: [], extAttrs: [] };
}

function argument(name: string, type: IdlType, optional = false): Argument {
	return { name, type, optional, variadic: false };
}

function field(name: string, type: IdlType, required = false): Field {
	return { name, type, required };
}

function dictionary(name: string, fields: Field[], inherits: string | null = null): Dictionary {
	return { name, inherits, fields, spec: "test" };
}

const MODEL: Model = {
	interfaces: new Map([["Element", { name: "Element", kind: "interface", inherits: null, members: [], exposure: new Set(["Window"]), spec: "dom", globals: [], withoutObject: false }]]),
	dictionaries: new Map([
		["BaseOptions", dictionary("BaseOptions", [field("signal", named("DOMString"))])],
		// Read as `signal` (inherited), then `alpha`, `mode`, `shape`, `zeta`.
		["Options", dictionary("Options", [field("zeta", named("boolean")), field("mode", named("Mode")), field("alpha", named("DOMString"), true), field("shape", named("Shape"))], "BaseOptions")],
		["Shape", dictionary("Shape", [field("width", named("double")), field("depth", named("double"))])],
		["Last", dictionary("Last", [field("only", named("Mode"))])],
	]),
	enums: new Map([["Mode", { values: ["fast", "steady"], spec: "test" }]]),
	typedefs: new Map(),
	callbacks: new Map(),
	mixins: new Map(),
};

/** browser-compat-data's subfeatures, as a tree of keys and the keys above them. */
function tree(...keys: string[]): (key: string) => string[] {
	const all = [...new Set(keys.flatMap((key) => key.split(".").map((_segment, index, segments) => segments.slice(0, index + 1).join("."))))];
	return (parent) => all.filter((key) => key.startsWith(`${parent}.`) && !key.slice(parent.length + 1).includes("."));
}

const gates = new Gates(MODEL);
const OPEN = [argument("name", named("DOMString")), argument("options", named("Options"), true)];

describe("places", () => {
	it("finds a member folded into its argument, named under it, and a value under that", () => {
		const children = tree("api.Reader.open.options_mode_parameter", "api.Reader.open.options_parameter", "api.Reader.open.options_parameter.shape", "api.Reader.open.options_parameter.shape.depth", "api.Reader.open.options_mode_parameter.steady_value");
		const found = gates.places(OPEN, "api.Reader.open", children);
		expect(found.map(placeName)).toEqual(["Options.mode", "Mode.steady", "Options.shape", "Shape.depth"]);
		expect(found[3]?.route.map((step) => step.member)).toEqual(["shape", "depth"]);
	});

	it("leaves out what names a behaviour, or more than one place", () => {
		expect(gates.places(OPEN, "api.Reader.open", tree("api.Reader.open.throws_on_closed", "api.Reader.open.mode"))).toEqual([gates.places(OPEN, "api.Reader.open", tree("api.Reader.open.mode"))[0]]);
	});

	it("names a member by the dictionary that declares it", () => {
		expect(gates.places(OPEN, "api.Reader.open", tree("api.Reader.open.options_signal_parameter")).map(placeName)).toEqual(["BaseOptions.signal"]);
	});
});

describe("probe", () => {
	const call: ProbedCall = { Constructor: { interface: "Reader" } };
	const place = (key: string) => {
		const found = gates.places(OPEN, "api.Reader.open", tree(key)).find((candidate) => candidate.key === key);
		if (found === undefined) throw new Error(`no place at ${key}`);
		return found;
	};

	it("hands what is read before the place, and the value probed", () => {
		expect(gates.probe(call, OPEN, place("api.Reader.open.options_mode_parameter.steady_value"), new Set())).toEqual({
			call,
			leading: [{ Text: "" }],
			route: [{ member: "mode", before: [["signal", "Undefined"], ["alpha", { Text: "" }]] }],
			value: "steady",
			trailing: 0,
		});
	});

	it("stops at a member read after the place, unless only some engines read it", () => {
		const mode = place("api.Reader.open.options_mode_parameter");
		expect(gates.probe(call, OPEN, mode, new Set())).not.toBeNull();
		expect(gates.probe(call, OPEN, mode, new Set(["Options.shape", "Options.zeta"]))).toBeNull();
	});

	it("stops a value at a later argument only where converting it reads what it is handed", () => {
		const taken = (later: IdlType) => [argument("options", named("Last")), argument("later", later)];
		const value = (types: readonly Argument[]) => {
			const key = "api.Reader.open.options_only_parameter.fast";
			const found = gates.places(types, "api.Reader.open", tree(key)).find((candidate) => candidate.key === key);
			if (found === undefined) throw new Error("no place");
			return gates.probe(call, types, found, new Set());
		};
		expect(value(taken(named("DOMString")))).not.toBeNull();
		expect(value(taken(named("Element")))).toBeNull();
		expect(value([argument("options", named("Last"))])).toBeNull();
	});

	it("is none where what is read before the place cannot be made", () => {
		const taken = [argument("element", named("Element")), argument("options", named("Options"))];
		const [found] = gates.places(taken, "api.Reader.open", tree("api.Reader.open.options_mode_parameter"));
		if (found === undefined) throw new Error("no place");
		expect(gates.probe(call, taken, found, new Set())).toBeNull();
	});
});
