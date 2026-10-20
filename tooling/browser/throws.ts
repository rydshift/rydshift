// What each member throws. The specification says, where webref extracted the member's
// algorithm: a step that throws, in it or in an algorithm it calls, names the exception. Where
// it did not, web-sys's `catch`, from Gecko's IDL, says whether the member throws, not what, and
// a promise with neither may reject with anything. Otherwise the member throws nothing a program
// handles, and whatever it throws is a panic.
import type { Algorithm, AlgorithmStep, MemberDefinition } from "./inputs.ts";

/** How a member is reached: called, or an attribute read or written. */
export type Access = "call" | "get" | "set";

/** A member and how it is reached, as one key: `Node.textContent:set`. */
export function memberKey(interfaceName: string, member: string, access: Access): string {
	return `${interfaceName}.${member}:${access}`;
}

/** The `DOMException` names WebIDL defines. */
const DOM_EXCEPTIONS = new Set([
	"IndexSizeError", "HierarchyRequestError", "WrongDocumentError", "InvalidCharacterError", "NoModificationAllowedError",
	"NotFoundError", "NotSupportedError", "InUseAttributeError", "InvalidStateError", "SyntaxError", "InvalidModificationError",
	"NamespaceError", "InvalidAccessError", "TypeMismatchError", "SecurityError", "NetworkError", "AbortError",
	"URLMismatchError", "QuotaExceededError", "TimeoutError", "InvalidNodeTypeError", "DataCloneError", "EncodingError",
	"NotReadableError", "UnknownError", "ConstraintError", "DataError", "TransactionInactiveError", "ReadOnlyError",
	"VersionError", "OperationError", "NotAllowedError", "OptOutError",
]);

/** ECMAScript's own errors, which WebIDL calls simple exceptions. */
const SIMPLE_EXCEPTIONS = new Set(["EvalError", "RangeError", "ReferenceError", "TypeError", "URIError"]);

/** An exception a member throws: a `DOMException` by name, or an error by its constructor. */
export type Exception = { readonly kind: "dom"; readonly name: string } | { readonly kind: "error"; readonly name: string };

/**
 * The Rust name of an exception's struct: a `DOMException` by its name, an error of
 * ECMAScript's by its constructor, `Js` before it where the two share one (`SyntaxError`), and
 * `Exception` after a name an interface of `interfaces` has too (`QuotaExceededError`).
 */
export function exceptionTypeName(exception: Exception, interfaces: ReadonlySet<string>): string {
	if (exception.kind === "error" && DOM_EXCEPTIONS.has(exception.name)) return `Js${exception.name}`;
	return interfaces.has(exception.name) ? `${exception.name}Exception` : exception.name;
}

/** What a member throws: exceptions the specification names, some it does not, or none. */
export type Throws = { readonly kind: "named"; readonly exceptions: readonly Exception[] } | { readonly kind: "unnamed" } | { readonly kind: "none" };

const HREF = /href="([^"]+)"/g;

/**
 * Algorithms that throw nothing to what calls them: reporting an exception, dispatching an
 * event, whose listeners' exceptions are reported, and queueing what runs later.
 */
const NOT_THROWN_TO_CALLER = /^(?:report-(?:an|the)-exception|concept-event-(?:dispatch|fire)|queue-an?-|perform-a-microtask-checkpoint$)/;

/** An introduction of a member's own steps: "The `share(data)` method steps are:". */
const MEMBER_STEPS = /\b(?:method|getter|setter|constructor|attribute)(?:'s|’s)? steps\b|\bwhen the\b.*\b(?:method|constructor)\b.*\b(?:invoked|called)\b/i;

/**
 * The accesses an algorithm is the steps of, by its introduction. One that says what getting
 * returns and then "on setting, the following algorithm must be run" has the setter's steps.
 */
function accessesOf(algorithm: Algorithm): readonly Access[] {
	const intro = prose(algorithm.html ?? "");
	if (/\bsetter(?:'s|’s)? steps\b|\bon setting\b/i.test(intro)) return ["set"];
	if (/\bgetter(?:'s|’s)? steps\b|\bon getting\b/i.test(intro)) return ["get"];
	return ["call", "get", "set"];
}

export class ThrowsTable {
	/** The algorithms defined at each anchor, by how each reaches the member. */
	private readonly byAnchor = new Map<string, { readonly algorithm: Algorithm; readonly accesses: readonly Access[] }[]>();
	/** What each algorithm throws, for a member that gives a promise and for one that does not. */
	private readonly analysed = { promise: new Map<Algorithm, Exception[] | "unnamed">(), plain: new Map<Algorithm, Exception[] | "unnamed">() };

	/** The anchors each member is defined at, by `Owner.member`. */
	private readonly anchors = new Map<string, string[]>();

	constructor(
		algorithms: readonly Algorithm[],
		definitions: readonly MemberDefinition[],
		private readonly geckoThrows: ReadonlySet<string>,
	) {
		const members = new Set<string>();
		for (const definition of definitions) {
			const anchor = anchorOf(definition.href);
			if (anchor === null) continue;
			members.add(anchor);
			const name = definition.kind === "constructor" ? "constructor" : definition.name;
			for (const owner of definition.owners) {
				const key = `${owner}.${name}`;
				this.anchors.set(key, [...(this.anchors.get(key) ?? []), anchor]);
			}
		}
		for (const algorithm of algorithms) {
			const anchor = anchorOf(algorithm.href) ?? introducedMember(algorithm, members);
			if (anchor === null) continue;
			this.byAnchor.set(anchor, [...(this.byAnchor.get(anchor) ?? []), { algorithm, accesses: accessesOf(algorithm) }]);
		}
	}

	/**
	 * What `Interface.member` throws when it is reached by `access`: `member` is `constructor`
	 * for a constructor. A member a mixin gives the interface is defined under the mixin, `owner`.
	 */
	of(interfaceName: string, member: string, access: Access, promise: boolean, owner: string = interfaceName): Throws {
		const anchors = [...new Set([owner, interfaceName])].flatMap((name) => this.anchors.get(`${name}.${member}`) ?? []);
		const algorithms = anchors.flatMap((anchor) => this.byAnchor.get(anchor) ?? []).filter((entry) => entry.accesses.includes(access));
		if (algorithms.length > 0) {
			const found: Exception[] = [];
			for (const { algorithm } of algorithms) {
				const exceptions = this.exceptions(algorithm, promise, new Set());
				if (exceptions === "unnamed") return { kind: "unnamed" };
				addAll(found, exceptions);
			}
			return found.length === 0 ? { kind: "none" } : { kind: "named", exceptions: found };
		}
		return promise || this.geckoThrows.has(memberKey(interfaceName, member, access)) ? { kind: "unnamed" } : { kind: "none" };
	}

	/** The algorithm at `anchor` that any access reaches, the first one defined there. */
	private called(anchor: string): Algorithm | undefined {
		return this.byAnchor.get(anchor)?.[0]?.algorithm;
	}

	/**
	 * The exceptions `algorithm` throws, or rejects with where it is a promise's, in its steps
	 * and in the algorithms they link to. A throw whose exception it does not name is
	 * `unnamed`; one of a value a step was given rethrows what threw it, which is the
	 * algorithm that step called or the program's own code.
	 */
	private exceptions(algorithm: Algorithm, promise: boolean, visiting: Set<Algorithm>): Exception[] | "unnamed" {
		const analysed = promise ? this.analysed.promise : this.analysed.plain;
		const known = analysed.get(algorithm);
		if (known !== undefined) return known;
		if (visiting.has(algorithm)) return [];
		visiting.add(algorithm);
		const found: Exception[] = [];
		const steps = (algorithm.steps ?? []).flatMap((step) => [...stepTexts(step)]);
		let unnamed = false;
		// An introduction says what the steps do, "these steps either return or throw", and is
		// read only for what it calls: a one-line algorithm is all introduction.
		for (const html of [algorithm.html ?? "", ...steps]) {
			if (html !== algorithm.html && throwsHere(html, promise)) {
				const named = namedExceptions(html);
				if (named.length > 0) addAll(found, named);
				// What a step throws by name is made in another: "let error be a new".
				else if (rethrows(html)) for (const made of steps.filter(makesException)) addAll(found, namedExceptions(made));
				else unnamed = true;
			}
			for (const match of html.matchAll(HREF)) {
				const anchor = anchorOf(match[1]);
				const called = anchor === null || NOT_THROWN_TO_CALLER.test(anchor) ? undefined : this.called(anchor);
				if (called === undefined || called === algorithm) continue;
				const inner = this.exceptions(called, promise, visiting);
				if (inner === "unnamed") unnamed = true;
				else addAll(found, inner);
			}
		}
		visiting.delete(algorithm);
		const result = unnamed ? "unnamed" : found;
		analysed.set(algorithm, result);
		return result;
	}
}

function addAll(found: Exception[], exceptions: readonly Exception[]): void {
	for (const exception of exceptions) {
		if (!found.some((other) => other.kind === exception.kind && other.name === exception.name)) found.push(exception);
	}
}

/** A step's text without its markup. */
function prose(html: string): string {
	return html.replace(/<[^>]*>/g, "");
}

/** Whether a step throws, or rejects where the member gives a promise. */
function throwsHere(html: string, promise: boolean): boolean {
	// Some specifications link "throw" and "reject" to their definitions, others write them.
	const text = prose(html);
	if (html.includes("#dfn-throw") || /\bthrow\b/i.test(text)) return true;
	return promise && (/#(?:reject|a-promise-rejected-with)/.test(html) || /\breject(?:ed)?\b/i.test(text));
}

/**
 * Whether a step throws or rejects with a value it was given, `throw completion.[[Value]]`,
 * which is what an algorithm it called threw, the program's own code, or an exception another
 * step made. An abort's reason is whatever the program aborted with, which is not one of those.
 */
function rethrows(html: string): boolean {
	const text = prose(html.replace(/<var\b[^>]*>[^<]*<\/var>/g, "VAR"));
	if (/\babort reason\b/i.test(text)) return false;
	return /\bthrow VAR\b|\breject(?:ed)?(?: VAR)? with VAR\b|\bre-?throw\b/i.test(text);
}

/** Whether a step makes an exception for another to throw: "let error be a new". */
function makesException(html: string): boolean {
	return /\bnew\b|\bcreate\b/i.test(prose(html)) && !/\bthrow\b/i.test(prose(html));
}

/** The member anchor an algorithm without one introduces itself as the steps of, if one. */
function introducedMember(algorithm: Algorithm, members: ReadonlySet<string>): string | null {
	if (algorithm.html === undefined || !MEMBER_STEPS.test(prose(algorithm.html))) return null;
	const linked = new Set([...algorithm.html.matchAll(HREF)].flatMap((match) => anchorOf(match[1]) ?? []).filter((anchor) => members.has(anchor)));
	const [only] = linked;
	return linked.size === 1 && only !== undefined ? only : null;
}

function anchorOf(href: string | undefined): string | null {
	if (href === undefined) return null;
	const hash = href.indexOf("#");
	return hash === -1 ? null : decodeURIComponent(href.slice(hash + 1)).toLowerCase();
}

/** A step that catches what it and its sub-steps throw: "while catching any exceptions". */
const CATCHES = /\bwhile catching any exceptions\b|\bcatch (?:it|them)\b/i;

/** The text of a step and of its sub-steps, past those that catch what they throw. */
function* stepTexts(step: AlgorithmStep): Generator<string> {
	if (step.html !== undefined && CATCHES.test(prose(step.html))) return;
	if (step.html !== undefined) yield step.html;
	for (const inner of step.steps ?? []) yield* stepTexts(inner);
}

/** The exceptions a step names after it throws: a `"SyntaxError" DOMException`, a `TypeError`. */
function namedExceptions(html: string): Exception[] {
	const named: Exception[] = [];
	for (const match of html.matchAll(/<a[^>]*href="[^"]*#([^"]+)"[^>]*>["“]?(?:<code>)?([A-Za-z]+)(?:<\/code>)?["”]?<\/a>/g)) {
		const anchor = (match[1] ?? "").toLowerCase();
		const name = match[2] ?? "";
		if (DOM_EXCEPTIONS.has(name) && !anchor.startsWith("exceptiondef-")) named.push({ kind: "dom", name });
		else if (SIMPLE_EXCEPTIONS.has(name) || (name === "SyntaxError" && anchor.startsWith("exceptiondef-"))) named.push({ kind: "error", name });
	}
	return named;
}
