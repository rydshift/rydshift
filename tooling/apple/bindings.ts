// Each member of a bound type, and each function of a module bound, as a binding: the operation
// Swift calls, what it takes and gives in Rust, where it runs and since when each platform has it.
import { awaitedForm } from "./awaited.ts";
import type { Fragment } from "./graph.ts";
import { PLATFORMS } from "./inputs.ts";
import { type Availability, type Declaration, isMainActor, isNonisolated, type Model, NEVER, qualifiedIn } from "./model.ts";
import { builtContent, generic, heldBy, meetsRequirement, names, parametersIn, resolved, scopeOf } from "./generics.ts";
import { boundOf, type BoundType, clientModule, isPublic, propertyFragments, RUST_MODULES, type RustModule, rustModule, type Skip, swiftPath } from "./plan.ts";
import { type Delivery, delivered, type Mapped, mapType, type Mapping, parameterType, parseType, type Position, type SwiftType } from "./types.ts";
import { needsToken, nowhere, tokenName } from "./tokens.ts";

export type Operation = "init" | "method" | "static_method" | "function" | "property" | "static_property" | "subscript";

/** A parameter, and whether it is content a builder makes, which Swift takes as a closure that
 * gives it. */
export type Parameter = { readonly name: string; readonly label: string | null; readonly type: Mapped; readonly built: boolean };

export type Binding = {
	/** The symbol it binds, and what the report and the probe call it. */
	readonly precise: string;
	readonly what: string;
	/** The bound type it is a member of; `null` for a function of a module. */
	readonly owner: string | null;
	readonly module: RustModule;
	readonly operation: Operation;
	/** What the attribute names: `init(string:)`, `components(separatedBy:)`, `length`. */
	readonly spelled: string;
	/** Its name without labels, and its labels, which name it in Rust. */
	readonly base: string;
	readonly labels: readonly (string | null)[];
	readonly set: boolean;
	readonly throws: boolean;
	/** Whether Swift awaits it: the binding gives a `Pending` of what it gives. */
	readonly awaited: boolean;
	readonly mainActor: boolean;
	/** What its attribute says of where it runs, where that is not its type's. */
	readonly isolation: "main_actor" | "nonisolated" | null;
	readonly availability: Availability;
	/** The module that declares it, where a call must import one its type's path does not. */
	readonly declaredIn: string | null;
	/** What it is called on: nothing, a borrow of a value of the platform's, a borrow it writes
 * through, or a value of Rust's a protocol's trait stands for, which Swift copies. */
	readonly receiver: "none" | "shared" | "exclusive" | "owned";
	readonly proof: "platform" | "main_thread" | null;
	readonly token: string | null;
	/** When the platform calls the closure it takes, where it takes one. */
	readonly delivery: Delivery | null;
	readonly parameters: readonly Parameter[];
	/** The generic parameters of its type it takes or gives a value of that no protocol a trait
	 * stands for holds: each `Copy`, since Swift copies what it holds of one. */
	readonly copied: readonly string[];
	/** What it gives where it does not throw; `null` for `()`. */
	readonly output: Mapped | null;
	/** The bound types it names. */
	readonly references: ReadonlySet<string>;
};

/** The modules every file that reaches the platform imports. */
const IMPORTED = new Set(["Foundation"]);

const UNIT: SwiftType = { kind: "tuple", parts: [] };

export function keyword(fragments: readonly Fragment[], spelling: string): boolean {
	return fragments.some((fragment) => fragment.kind === "keyword" && fragment.spelling === spelling);
}

/** A name's base and labels: `components(separatedBy:)` is `components` and `separatedBy`. */
export function spelling(title: string): { base: string; labels: (string | null)[] } | null {
	const open = title.indexOf("(");
	if (open === -1) return { base: title, labels: [] };
	if (!title.endsWith(")")) return null;
	const inside = title.slice(open + 1, -1);
	const labels = inside === "" ? [] : inside.replace(/:$/, "").split(":").map((label) => (label === "_" ? null : label));
	return { base: title.slice(0, open), labels };
}

/** Whether the declaration's parameter `name` is a closure that escapes: what is written between
 * its name and the next parameter's says `@escaping`. */
function escapes(fragments: readonly Fragment[], name: string): boolean {
	const at = fragments.findIndex((fragment) => (fragment.kind === "internalParam" || fragment.kind === "externalParam") && fragment.spelling === name);
	if (at === -1) return false;
	for (const fragment of fragments.slice(at + 1)) {
		if (fragment.kind === "externalParam" || fragment.kind === "internalParam") return false;
		// The graphs write an attribute with the space after it.
		if (fragment.kind === "attribute" && fragment.spelling.trim() === "@escaping") return true;
	}
	return false;
}

/** Where a member is: where both it and its type are. */
export function within(member: Availability, type: Availability): Availability {
	const on = (platform: (typeof PLATFORMS)[number]) => (type[platform].kind === "never" ? NEVER : member[platform]);
	return { macos: on("macos"), ios: on("ios"), catalyst: on("catalyst") };
}

type Built = Binding | Skip;

/** The bindings of every bound type's members and every bound module's functions. */
export function chooseBindings(model: Model, types: ReadonlyMap<string, BoundType>): { bindings: Binding[]; skipped: Skip[] } {
	const bindings: Binding[] = [];
	const skipped: Skip[] = [];
	const add = (built: Built | null) => {
		if (built === null) return;
		if ("reason" in built) skipped.push(built);
		else bindings.push(built);
	};
	for (const type of types.values()) {
		// A protocol's requirements are its trait's, which the platform calls; what an extension of
		// one a type conforms to itself adds is a method of its trait every conformer has.
		if (type.kind.kind === "protocol") continue;
		for (const member of model.members.get(type.precise) ?? []) {
			const declaration = model.declarations.get(member);
			if (declaration === undefined || !isPublic(declaration)) continue;
			if (type.kind.kind === "direct" && model.requirements.has(member)) continue;
			// A type's own `body` meets the requirement of the protocol it conforms to, whose
			// trait's impl is the platform's.
			if (meetsRequirement(types, type, declaration)) continue;
			for (const built of memberBindings(model, types, type, declaration)) add(built);
			// What Swift awaits of a method with a completion handler, which the graphs leave out.
			const awaited = awaitedForm(declaration);
			if (awaited !== null) for (const built of memberBindings(model, types, type, awaited)) add(built);
		}
		for (const built of inheritedInitializers(model, types, type)) add(built);
		for (const built of conformedRequirements(model, types, type)) add(built);
	}
	for (const declaration of model.declarations.values()) {
		if (declaration.kind !== "swift.func" || model.parents.has(declaration.precise) || !isPublic(declaration)) continue;
		const module = rustModule(declaration.module, declaration.path);
		if (module === null) continue;
		add(binding(model, types, null, declaration, module, "function", false));
	}
	return { bindings, skipped };
}

/** Of `bindings`, those Swift takes, the one form of each member a binding is made of: where Swift
 * gives a member at once and awaited alike, of the same parameters, Rust has one name for the two,
 * which is the one given at once; and where a member hands what it gives to a completion handler
 * it takes last and Swift awaits the same member without it, the one Swift awaits. */
export function preferredForms(bindings: readonly Binding[]): { bindings: Binding[]; skipped: Skip[] } {
	const skipped: Skip[] = [];
	const signature = (binding: Binding) => [binding.owner, binding.what, ...binding.parameters.map((parameter) => parameter.type.rust)].join("|");
	const returned = new Set(bindings.filter((binding) => !binding.awaited).map(signature));
	const awaitedAlso = (binding: Binding) => binding.awaited && returned.has(signature(binding));
	for (const binding of bindings.filter(awaitedAlso)) skipped.push({ what: binding.what, reason: "Swift gives it at once too, which is bound" });
	// A member that hands what it gives to a closure it takes last, a completion handler, is the
	// one Swift awaits where Swift has that too: the same name without the handler's label.
	const named = (binding: Binding, labels: readonly (string | null)[]) => [binding.owner, binding.base, ...labels.map((label) => label ?? "_")].join("|");
	const awaitedNames = new Set(bindings.filter((binding) => binding.awaited && !awaitedAlso(binding)).map((binding) => named(binding, binding.labels)));
	const handled = (binding: Binding) => {
		const last = binding.parameters.at(-1);
		return !binding.awaited && last !== undefined && last.type.rust.startsWith("Box<dyn Fn") && awaitedNames.has(named(binding, binding.labels.slice(0, -1)));
	};
	for (const binding of bindings.filter(handled)) skipped.push({ what: binding.what, reason: "Swift awaits it too, which is bound" });
	return { bindings: bindings.filter((binding) => !awaitedAlso(binding) && !handled(binding)), skipped };
}

/** The module a member of `type` that `declaration` declares is written in: the later of its
 * type's and its declarer's, which sees both, as modules stand on those listed before them. */
function writtenIn(type: BoundType, declaration: Declaration): RustModule {
	const declarer = rustModule(declaration.module, [declaration.path[0] ?? ""]) ?? type.module;
	const order = (name: RustModule) => RUST_MODULES.findIndex((config) => config.name === name);
	return order(declarer) > order(type.module) ? declarer : type.module;
}

function memberBindings(model: Model, types: ReadonlyMap<string, BoundType>, type: BoundType, declaration: Declaration): (Built | null)[] {
	const module = writtenIn(type, declaration);
	const record = type.kind.kind === "record";
	const valued = type.kind.kind === "raw" || type.kind.kind === "cases";
	switch (declaration.kind) {
		case "swift.init":
			if (valued) return [];
			return [binding(model, types, type, declaration, module, "init", false)];
		case "swift.method":
		case "swift.type.method":
			if (valued) return [{ what: swiftPath(declaration), reason: "a member of a raw value or of cases" }];
			return [binding(model, types, type, declaration, module, declaration.kind === "swift.method" ? "method" : "static_method", false)];
		case "swift.property":
		case "swift.type.property": {
			// A raw value's constants and a record's fields are written with their type.
			if (valued && declaration.kind === "swift.type.property") return [];
			if (record && declaration.precise.includes("@FI@")) return [];
			if (valued) return [{ what: swiftPath(declaration), reason: "a member of a raw value or of cases" }];
			const operation = declaration.kind === "swift.property" ? "property" : "static_property";
			const getter = binding(model, types, type, declaration, module, operation, false);
			const settable = keyword(declaration.fragments, "set") || (keyword(declaration.fragments, "var") && !declaration.fragments.some((fragment) => fragment.kind === "text" && fragment.spelling.includes("{")));
			if (!settable || keyword(declaration.fragments, "let")) return [getter];
			if (record) return [getter];
			return [getter, binding(model, types, type, declaration, module, operation, true)];
		}
		case "swift.subscript": {
			if (valued) return [{ what: swiftPath(declaration), reason: "a member of a raw value or of cases" }];
			const getter = binding(model, types, type, declaration, module, "subscript", false);
			if (!keyword(declaration.fragments, "set") || record) return [getter];
			return [getter, binding(model, types, type, declaration, module, "subscript", true)];
		}
		case "swift.func.op":
			return [{ what: swiftPath(declaration), reason: "an operator" }];
		default:
			return [];
	}
}

/** The initializers a class has of the classes it descends from, which a graph lists only where
 * they are declared: each one an ancestor declares that the class does not declare itself, even
 * as unavailable. Swift's rules of which a class inherits are the probe's to apply. */
function inheritedInitializers(model: Model, types: ReadonlyMap<string, BoundType>, type: BoundType): Built[] {
	if (type.kind.kind !== "class") return [];
	const initializers = (precise: string) =>
		(model.members.get(precise) ?? []).flatMap((member) => {
			const declaration = model.declarations.get(member);
			return declaration !== undefined && declaration.kind === "swift.init" ? [declaration] : [];
		});
	const declared = new Set(initializers(type.precise).map((declaration) => declaration.path.at(-1)));
	const built: Built[] = [];
	for (let ancestor = model.superclasses.get(type.precise); ancestor !== undefined; ancestor = model.superclasses.get(ancestor)) {
		for (const declaration of initializers(ancestor)) {
			const title = declaration.path.at(-1) ?? "";
			if (declared.has(title) || !isPublic(declaration)) continue;
			declared.add(title);
			const what = `${type.swift}.${title}`;
			const made = binding(model, types, type, declaration, writtenIn(type, declaration), "init", false);
			if (made === null) continue;
			if ("reason" in made) {
				built.push({ ...made, what });
				continue;
			}
			// An initializer a class inherits runs where the class does.
			const proof: Binding["proof"] = type.kind.mainActor ? "main_thread" : "platform";
			built.push({ ...made, mainActor: type.kind.mainActor, isolation: null, proof, precise: `${declaration.precise}@${type.precise}`, what, declaredIn: null });
		}
	}
	return built;
}

/** The Objective-C protocols `precise` conforms to, and those they inherit. */
export function protocolsOf(model: Model, precise: string): Set<string> {
	const found = new Set<string>();
	const pending = [...(model.conformances.get(precise) ?? [])];
	for (let next = pending.pop(); next !== undefined; next = pending.pop()) {
		if (found.has(next) || !next.includes("c:objc(pl)")) continue;
		found.add(next);
		pending.push(...(model.conformances.get(next) ?? []));
	}
	return found;
}

/** The requirements of the Objective-C protocols a class conforms to, which a graph lists only on
 * the protocol (`setAccessibilityIdentifier(_:)`, `identifier`): each that the class and its
 * ancestors do not declare, on the class nearest the root that conforms. Swift's rule of which an
 * optional one a class has is the probe's to apply. */
function conformedRequirements(model: Model, types: ReadonlyMap<string, BoundType>, type: BoundType): Built[] {
	if (type.kind.kind !== "class") return [];
	const ancestors: string[] = [];
	for (let ancestor = model.superclasses.get(type.precise); ancestor !== undefined; ancestor = model.superclasses.get(ancestor)) ancestors.push(ancestor);
	const inherited = new Set(ancestors.flatMap((ancestor) => [...protocolsOf(model, ancestor)]));
	const declared = new Set([type.precise, ...ancestors].flatMap((owner) => (model.members.get(owner) ?? []).map((member) => model.declarations.get(member)?.path.at(-1))));
	const built: Built[] = [];
	for (const protocol of [...protocolsOf(model, type.precise)].sort()) {
		if (inherited.has(protocol)) continue;
		for (const member of model.members.get(protocol) ?? []) {
			const declaration = model.declarations.get(member);
			const title = declaration?.path.at(-1);
			if (declaration === undefined || title === undefined || declared.has(title) || !isPublic(declaration)) continue;
			declared.add(title);
			const what = `${type.swift}.${title}`;
			// A class's witness of a requirement runs where the class does, unless it says otherwise.
			const mainActor = type.kind.mainActor && !isNonisolated(declaration.fragments);
			for (const made of memberBindings(model, types, type, declaration)) {
				if (made === null) continue;
				if ("reason" in made) {
					built.push({ ...made, what: made.what.endsWith(" (set)") ? `${what} (set)` : what });
					continue;
				}
				const proof: Binding["proof"] = made.receiver === "none" ? "main_thread" : null;
				const isolated = mainActor ? { mainActor, isolation: null, proof } : {};
				built.push({ ...made, ...isolated, precise: `${declaration.precise}@${type.precise}`, what: made.set ? `${what} (set)` : what });
			}
		}
	}
	return built;
}

/** The binding of `declaration`, a `set` of it where `set`, or why there is none. */
function binding(model: Model, types: ReadonlyMap<string, BoundType>, type: BoundType | null, declaration: Declaration, module: RustModule, operation: Operation, set: boolean): Built | null {
	const what = swiftPath(declaration);
	const skip = (reason: string): Skip => ({ what: set ? `${what} (set)` : what, reason });
	if (declaration.deprecated) return skip("deprecated");
	if (declaration.generic) return skip("generic");
	const awaited = keyword(declaration.fragments, "async");
	if (awaited && set) return skip("a write Swift awaits");
	if (keyword(declaration.fragments, "rethrows")) return skip("rethrows what a closure throws");
	if (keyword(declaration.fragments, "inout")) return skip("it takes a parameter Swift writes back to (`inout`)");
	const availability = type === null ? declaration.availability : within(declaration.availability, type.presence);
	if (nowhere(availability)) return null;
	const title = declaration.path.at(-1) ?? "";
	const spelled = spelling(title);
	if (spelled === null) return skip("a name Swift spells otherwise");
	const owner = type?.precise ?? null;
	const references = new Set<string>();
	// A binding names types of its own module and of those its module stands on, which are listed
	// before it.
	const order = (name: RustModule) => RUST_MODULES.findIndex((config) => config.name === name);
	const bound = (precise: string) => {
		const own = qualifiedIn(model, declaration.module, precise);
		const named = types.get(own);
		if (named === undefined || order(named.module) > order(module)) return null;
		const found = boundOf(types, own);
		if (found !== null) references.add(own);
		return found;
	};
	const scope = scopeOf(model, declaration, owner);
	const map = (swift: SwiftType, position: Position): Mapping => mapType(resolved(model, swift, scope), position, bound);
	const parameters: Parameter[] = [];
	const deliveries = new Set<Delivery>();
	// The generic parameters it names, and whether a closure it takes is the main actor's.
	const named: string[] = [];
	let isolatedClosure = false;
	const signature = declaration.parameters ?? [];
	const isProperty = operation === "property" || operation === "static_property";
	if (!isProperty) {
		if (signature.length !== spelled.labels.length) return skip("parameters its name does not label");
		for (const [index, parameter] of signature.entries()) {
			const read = resolved(model, parameterType(parameter.fragments), scope);
			named.push(...parametersIn(read));
			const label = spelled.labels[index] ?? null;
			const content = builtContent(model, types, declaration, parameter.fragments, read);
			if (content !== null) {
				if (label === null) return skip("content a builder makes that its name does not label");
				parameters.push({ name: parameter.name, label, type: { rust: content, swift: content }, built: true });
				continue;
			}
			// A parameter's own fragments leave out `@escaping`, which its declaration says.
			const swift = read.kind === "function" && escapes(declaration.fragments, parameter.name) ? { ...read, delivery: delivered(true, read.sendable) } : read;
			if (swift.kind === "function") deliveries.add(swift.delivery);
			if (swift.kind === "function" && swift.isolated) isolatedClosure = true;
			const mapped = map(swift, "parameter");
			if ("skipped" in mapped) return skip(`it takes ${mapped.skipped}`);
			if (mapped.measured === true && label === null) return skip("it takes a `CGFloat` inside an optional or an array its name does not label");
			parameters.push({ name: parameter.name, label, type: mapped, built: false });
		}
	}
	let output: Mapped | null;
	if (operation === "init") {
		if (type === null) return skip("an initializer of no type");
		const failable = declaration.fragments.some((fragment) => fragment.kind === "text" && /^[?!]\(/.test(fragment.spelling));
		const made = generic(type);
		output = { rust: failable ? `Option<${made.rust}>` : made.rust, swift: failable ? `Swift.Optional<${made.swift}>` : made.swift };
		references.add(type.precise);
	} else {
		const given = isProperty ? propertyFragments(declaration.fragments) : declaration.returns;
		const swift = given === null ? UNIT : parseType(given);
		const unit = resolved(model, swift, scope);
		// What a member of a protocol a type conforms to itself makes of the conformer, a type
		// generic over it (`ModifiedContent<Self, ..>`), is a value of the protocol's to Rust.
		const ofConformer = type?.kind.kind === "direct" && unit.kind === "named" && names(unit, type.precise);
		const mapped = ofConformer ? map({ kind: "opaque", protocol: { kind: "named", precise: type.precise, spelling: type.swift, arguments: [] } }, "output") : map(swift, "output");
		named.push(...parametersIn(unit));
		if (unit.kind === "tuple" && unit.parts.length === 0) output = null;
		else if ("skipped" in mapped) return skip(`it gives ${mapped.skipped}`);
		else output = mapped;
		if (set) {
			if (output === null) return skip("a write of nothing");
			const written = map(swift, "parameter");
			if ("skipped" in written) return skip(`it takes ${written.skipped}`);
			if (written.measured === true) return skip("a write of a `CGFloat` inside an optional or an array, which no label names");
			parameters.push({ name: "value", label: null, type: written, built: false });
			output = null;
		}
	}
	const instance = operation === "method" || operation === "property" || operation === "subscript";
	const mutating = keyword(declaration.fragments, "mutating");
	if (instance && type !== null && type.kind.kind === "record" && mutating) return skip("a mutating member of a record");
	const conformer = type?.kind.kind === "direct";
	// A setter Swift declares `nonmutating` writes through the value, as `State`'s does.
	const writes = (set && !keyword(declaration.fragments, "nonmutating")) || mutating;
	const receiver = !instance ? "none" : conformer ? "owned" : type?.kind.kind === "structure" && writes ? "exclusive" : "shared";
	if (conformer && (set || mutating)) return skip("a member of a protocol a type conforms to itself that changes the value");
	// The future of what Swift awaits holds no borrow, and the write would come after it ended.
	if (awaited && receiver === "exclusive") return skip("a member Swift awaits that writes through the value");
	// A static method of one is of the conformer, which a call names: `App.main()`.
	if (conformer && operation !== "static_method" && !instance) return skip("a static member of a protocol a type conforms to itself that is no method");
	// A binding that hands the platform a closure of the main actor's runs there, where the
	// closure is made.
	const mainActor = isMainActor(model, declaration) || isolatedClosure;
	const typeMain = type?.kind.kind === "class" && type.kind.mainActor;
	const isolation = mainActor === typeMain ? null : mainActor ? "main_actor" : "nonisolated";
	// A record's value exists natively, and a conformer is Rust's, so a member of either takes a
	// proof as a static does.
	const valued = type?.kind.kind === "record" || conformer;
	const proof = receiver !== "none" && !valued && (!mainActor || typeMain) ? null : mainActor ? "main_thread" : "platform";
	const token = needsToken(availability) ? tokenName(availability) : null;
	if (deliveries.size > 1) return skip("closures the platform calls at different times");
	const [delivery = null] = deliveries;
	// A closure called later where it was handed from runs on the main thread where the binding does.
	if (delivery === "main" && !mainActor) return skip("a closure Swift calls later where it was handed from, of a binding not of the main actor");
	// What Swift awaits runs once Rust has the future of it, after the call that handed a closure.
	if (awaited && delivery === "during") return skip("a closure Swift calls during a call it awaits");
	const declarer = clientModule(declaration.module);
	const declaredIn = type === null || IMPORTED.has(declarer) || type.swift.startsWith(`${declarer}.`) ? null : declarer;
	const throws = keyword(declaration.fragments, "throws");
	const handed = parameters.length + (receiver === "none" ? 0 : 1) + (proof === null ? 0 : 1) + (token === null ? 0 : 1);
	if (handed > 7) return skip("more than seven parameters");
	return {
		precise: declaration.precise,
		what: set ? `${what} (set)` : what,
		owner,
		module,
		operation,
		spelled: operation === "function" ? `${declarer}.${title}` : title,
		base: spelled.base,
		labels: spelled.labels,
		set,
		throws,
		awaited,
		mainActor,
		isolation,
		availability,
		declaredIn,
		receiver,
		proof,
		token,
		delivery,
		parameters,
		copied: [...new Set(named)].filter((name) => heldBy(model, types, declaration, name) === null).sort(),
		output,
		references,
	};
}
