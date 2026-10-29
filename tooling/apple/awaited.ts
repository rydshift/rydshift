// What Swift awaits of an Objective-C method that hands what it gives to a completion handler: the
// method Swift imports without the handler, which gives what the handler is handed and throws
// where the handler is handed an error. The graphs list only the method with its handler, so the
// generator writes the other, and the probe has Swift say whether it is as Swift imports it.
import type { Fragment } from "./graph.ts";
import type { Declaration } from "./model.ts";
import { parameterType, type SwiftType } from "./types.ts";

/** Swift's `Error` protocol, and its `Void`. */
const ERROR = "s:s5ErrorP";
const VOID = "s:s4Voida";

/** The labels Swift takes a method's last parameter for its completion handler by. */
const HANDLERS = new Set(["completionHandler", "completion", "reply"]);

const text = (spelling: string): Fragment => ({ kind: "text", spelling, precise: null });
const keyword = (spelling: string): Fragment => ({ kind: "keyword", spelling, precise: null });

/** The form Swift awaits of `declaration`, where it is an Objective-C method whose last parameter
 * is a completion handler that gives nothing. */
export function awaitedForm(declaration: Declaration): Declaration | null {
	// An Objective-C symbol, whatever module the model names it of.
	if (!declaration.precise.includes("c:objc(")) return null;
	if (declaration.kind !== "swift.method" && declaration.kind !== "swift.type.method") return null;
	const title = declaration.path.at(-1) ?? "";
	const spelled = /^([^(]+)\((.*)\)$/.exec(title);
	if (spelled === null) return null;
	const base = spelled[1] ?? "";
	const labels = (spelled[2] ?? "").split(":").filter((label) => label.length > 0);
	const handler = labels.at(-1);
	const parameters = declaration.parameters ?? [];
	const last = parameters.at(-1);
	if (handler === undefined || !HANDLERS.has(handler) || last === undefined) return null;
	const closure = parameterType(last.fragments);
	if (closure.kind !== "function" || !givesNothing(closure.output)) return null;
	// The handler is handed an error last where the method throws, and what it gives before it.
	const handed = closure.params;
	const error = handed.at(-1);
	const throws = error?.kind === "optional" && error.inner.kind === "named" && error.inner.precise === ERROR;
	const results = throws ? handed.slice(0, -1).map((result) => (result.kind === "optional" ? result.inner : result)) : handed;
	const given: SwiftType = results.length === 1 && results[0] !== undefined ? results[0] : { kind: "tuple", parts: results };
	const returns = fragmentsOf(given);
	if (returns === null) return null;
	const awaited = `${base}(${labels
		.slice(0, -1)
		.map((label) => `${label}:`)
		.join("")})`;
	return {
		...declaration,
		precise: `${declaration.precise}#awaited`,
		path: [...declaration.path.slice(0, -1), awaited],
		fragments: [...declaration.fragments, keyword("async"), ...(throws ? [keyword("throws")] : [])],
		parameters: parameters.slice(0, -1),
		returns,
	};
}

/** Whether `type` is `()`, or `Void`, which Swift's own module names it. */
function givesNothing(type: SwiftType): boolean {
	return (type.kind === "tuple" && type.parts.length === 0) || (type.kind === "named" && type.precise === VOID);
}

/** Fragments that spell `type` as the graphs do, or `null` for a type they do not spell so. */
function fragmentsOf(type: SwiftType): Fragment[] | null {
	const joined = (parts: readonly SwiftType[]): Fragment[] | null => {
		const spelled: Fragment[] = [];
		for (const [index, part] of parts.entries()) {
			const fragments = fragmentsOf(part);
			if (fragments === null) return null;
			if (index > 0) spelled.push(text(", "));
			spelled.push(...fragments);
		}
		return spelled;
	};
	switch (type.kind) {
		case "named": {
			const named: Fragment = { kind: "typeIdentifier", spelling: type.spelling, precise: type.precise };
			if (type.arguments.length === 0) return [named];
			const arguments_ = joined(type.arguments);
			return arguments_ === null ? null : [named, text("<"), ...arguments_, text(">")];
		}
		case "optional": {
			const inner = fragmentsOf(type.inner);
			return inner === null ? null : [...inner, text("?")];
		}
		case "array": {
			const element = fragmentsOf(type.element);
			return element === null ? null : [text("["), ...element, text("]")];
		}
		case "tuple": {
			const parts = joined(type.parts);
			return parts === null ? null : [text("("), ...parts, text(")")];
		}
		case "parameter":
			return [text(type.name)];
		case "any":
			return [text("Any")];
		case "function":
		case "opaque":
		case "unsupported":
			return null;
	}
}
