import { describe, expect, it } from "vitest";
import type { Algorithm, AlgorithmStep, MemberDefinition } from "./inputs.ts";
import { exceptionTypeName, memberKey, ThrowsTable } from "./throws.ts";

const SPEC = "https://spec.example/";
const WEBIDL = "https://webidl.spec.whatwg.org/";

/** A link as the specifications write one: to an anchor, around text. */
function link(anchor: string, text: string, base = SPEC): string {
	return `<a href="${base}#${anchor}">${text}</a>`;
}

function steps(...texts: readonly string[]): AlgorithmStep[] {
	return texts.map((html) => ({ html }));
}

function method(owner: string, name: string): MemberDefinition {
	return { owners: [owner], name, kind: "method", href: `${SPEC}#dom-${owner.toLowerCase()}-${name.toLowerCase()}` };
}

function attribute(owner: string, name: string): MemberDefinition {
	return { owners: [owner], name, kind: "attribute", href: `${SPEC}#dom-${owner.toLowerCase()}-${name.toLowerCase()}` };
}

/** The steps of `Thing.go`. */
function go(...texts: readonly string[]): Algorithm {
	return { name: "Thing/go()", href: `${SPEC}#dom-thing-go`, html: "The go() method steps are:", steps: steps(...texts) };
}

function table(algorithms: readonly Algorithm[], definitions: readonly MemberDefinition[] = [method("Thing", "go")], gecko: readonly string[] = []): ThrowsTable {
	return new ThrowsTable(algorithms, definitions, new Set(gecko));
}

describe("ThrowsTable", () => {
	it("reads the exception a step throws, linked or written, in a link or quoted in code", () => {
		const throws = table([
			go(
				`If it is not valid, then <a href="${WEBIDL}#dfn-throw">throw</a> a ${link("syntaxerror", "SyntaxError", WEBIDL)} DOMException.`,
				`Otherwise, throw a ${link("hierarchyrequesterror", '"<code>HierarchyRequestError</code>"', WEBIDL)} DOMException.`,
				`If it is too long, throw a <code>${link("exceptiondef-rangeerror", "RangeError", "https://tc39.es/ecma262/")}</code>.`,
			),
		]);
		expect(throws.of("Thing", "go", "call", false)).toEqual({
			kind: "named",
			exceptions: [
				{ kind: "dom", name: "SyntaxError" },
				{ kind: "dom", name: "HierarchyRequestError" },
				{ kind: "error", name: "RangeError" },
			],
		});
	});

	it("follows what a step calls, but not what catches, reports or runs later", () => {
		const helper: Algorithm = { name: "check", href: `${SPEC}#check`, html: "To check:", steps: steps(`Throw a ${link("notfounderror", "NotFoundError", WEBIDL)} DOMException.`) };
		const reported: Algorithm = { name: "report", href: `${SPEC}#report-the-exception`, html: "To report:", steps: steps(`Throw a ${link("operationerror", "OperationError", WEBIDL)}.`) };
		const throws = table([
			go(
				`Run ${link("check", "check")}.`,
				`${link("report-the-exception", "Report the exception")}.`,
			),
			helper,
			reported,
		]);
		expect(throws.of("Thing", "go", "call", false)).toEqual({ kind: "named", exceptions: [{ kind: "dom", name: "NotFoundError" }] });
	});

	it("skips the steps a step runs while catching what they throw", () => {
		const algorithm = go("Let result be null.");
		const caught: AlgorithmStep = {
			html: "Run these steps while catching any exceptions:",
			steps: steps(`Throw a ${link("notsupportederror", "NotSupportedError", WEBIDL)} DOMException.`),
		};
		const throws = table([{ ...algorithm, steps: [...(algorithm.steps ?? []), caught] }]);
		expect(throws.of("Thing", "go", "call", false)).toEqual({ kind: "none" });
	});

	it("takes a rethrown value for what another step made, and an unnamed throw for any", () => {
		const made = table([
			go(
				`Let <var>error</var> be a new ${link("notallowederror", "NotAllowedError", WEBIDL)} DOMException.`,
				"Reject <var>p</var> with <var>error</var>.",
			),
		]);
		expect(made.of("Thing", "go", "call", true)).toEqual({ kind: "named", exceptions: [{ kind: "dom", name: "NotAllowedError" }] });
		expect(table([go("If anything is wrong, throw an exception.")]).of("Thing", "go", "call", false)).toEqual({ kind: "unnamed" });
		expect(table([go("Reject <var>p</var> with <var>signal</var>'s abort reason.")]).of("Thing", "go", "call", true)).toEqual({ kind: "unnamed" });
	});

	it("tells a rejection from a throw only where the member gives a promise", () => {
		const throws = table([go(`Reject <var>p</var> with a ${link("aborterror", "AbortError", WEBIDL)} DOMException.`)]);
		expect(throws.of("Thing", "go", "call", true)).toEqual({ kind: "named", exceptions: [{ kind: "dom", name: "AbortError" }] });
		expect(throws.of("Thing", "go", "call", false)).toEqual({ kind: "none" });
	});

	it("gives a setter's steps to the setter, attributing steps webref left without an anchor", () => {
		const setter: Algorithm = {
			html: `The ${link("dom-thing-name", "name")} setter steps are:`,
			steps: steps(`If the value is empty, throw a ${link("syntaxerror", "SyntaxError", WEBIDL)} DOMException.`),
		};
		const throws = table([setter], [attribute("Thing", "name")]);
		expect(throws.of("Thing", "name", "set", false)).toEqual({ kind: "named", exceptions: [{ kind: "dom", name: "SyntaxError" }] });
		expect(throws.of("Thing", "name", "get", false)).toEqual({ kind: "none" });
	});

	it("does not take a helper that names a member for the member's steps", () => {
		const helper: Algorithm = {
			html: `Given options, the following algorithm returns whether ${link("dom-thing-go", "go()")} matches:`,
			steps: steps("Throw an exception."),
		};
		expect(table([helper]).of("Thing", "go", "call", false)).toEqual({ kind: "none" });
	});

	it("falls back to Gecko for a member with no algorithm, and a promise may reject with anything", () => {
		const throws = table([], [method("Thing", "go"), attribute("Thing", "name")], [memberKey("Thing", "name", "set")]);
		expect(throws.of("Thing", "name", "set", false)).toEqual({ kind: "unnamed" });
		expect(throws.of("Thing", "name", "get", false)).toEqual({ kind: "none" });
		expect(throws.of("Thing", "go", "call", false)).toEqual({ kind: "none" });
		expect(throws.of("Thing", "go", "call", true)).toEqual({ kind: "unnamed" });
	});
});

describe("exceptionTypeName", () => {
	it("names an exception's struct apart from an interface and from ECMAScript's errors", () => {
		const interfaces = new Set(["QuotaExceededError"]);
		expect(exceptionTypeName({ kind: "dom", name: "SyntaxError" }, interfaces)).toBe("SyntaxError");
		expect(exceptionTypeName({ kind: "error", name: "SyntaxError" }, interfaces)).toBe("JsSyntaxError");
		expect(exceptionTypeName({ kind: "error", name: "TypeError" }, interfaces)).toBe("TypeError");
		expect(exceptionTypeName({ kind: "dom", name: "QuotaExceededError" }, interfaces)).toBe("QuotaExceededErrorException");
	});
});
