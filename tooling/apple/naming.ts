// The Rust name of each binding. A type's bindings share its impl's names, and a module's
// functions its namespace: a name Swift gives several is told apart by their labels, then by what
// they take, and those it still cannot tell apart are not bound.
import type { Binding } from "./bindings.ts";
import { bindingKey } from "./probe.ts";
import type { Skip } from "./plan.ts";
import { memberName, snakeCase } from "../bindings/names.ts";

/** What a type's impl defines that no binding of a member may be named. */
export const RESERVED: ReadonlySet<string> = new Set(["clone", "identical", "downcast", "never", "detect"]);

/** Names Rust reads as something a binding is not: the methods of the standard library's traits,
 * which a method so named stands for. A method so named takes an underscore after it, as a
 * keyword does. A static one named as its type, which reads as its constructor, gives the type's
 * one shared instance (`ProcessInfo.processInfo`), and is named `the_` and the name. */
const TRAIT_METHODS: ReadonlySet<string> = new Set([
	"add", "as_mut", "as_ref", "bitand", "bitor", "bitxor", "borrow", "borrow_mut", "cmp", "default", "deref", "deref_mut", "div", "drop",
	"eq", "from_iter", "from_str", "hash", "index", "index_mut", "into_iter", "mul", "neg", "next", "not", "rem", "shl", "shr", "sub",
]);

function labelled(binding: Binding): string {
	return binding.labels.flatMap((label) => (label === null ? [] : [snakeCase(label)])).join("_");
}

/** The words of what a binding takes at `positions`, for a name that tells it from one that
 * takes otherwise there. */
function taken(binding: Binding, positions: readonly number[]): string {
	// A Rust type of the language's own, `f64`, is a name already.
	return positions
		.flatMap((position) => (binding.parameters[position]?.type.rust.match(/[A-Za-z0-9]+/g) ?? []).map((word) => (/^[a-z0-9]+$/.test(word) ? word : snakeCase(word))))
		.join("_");
}

/** The positions at which the parameters of `group` are not all of one type. */
function differing(group: readonly Binding[]): number[] {
	const longest = Math.max(...group.map((binding) => binding.parameters.length));
	return [...Array(longest).keys()].filter((position) => new Set(group.map((binding) => binding.parameters[position]?.type.rust ?? "")).size > 1);
}

/** The name of `binding` at `level`: its own, then with its labels, then with what it takes. */
export function candidate(binding: Binding, level: number, ownerName: string | null = null, positions: readonly number[] = []): string {
	let name: string;
	switch (binding.operation) {
		case "init":
			name = labelled(binding) === "" ? "new" : `with_${labelled(binding)}`;
			break;
		case "property":
		case "static_property":
			name = binding.set ? `set_${snakeCase(binding.base)}` : memberName(binding.base);
			break;
		case "subscript":
			name = binding.set ? "set" : "get";
			if (level >= 1 && labelled(binding) !== "") name = `${name}_${labelled(binding)}`;
			break;
		case "method":
		case "static_method":
		case "function":
			name = memberName(binding.base);
			if (level >= 1 && labelled(binding) !== "") name = `${name.replace(/_$/, "")}_${labelled(binding)}`;
			break;
	}
	const types = level >= 2 ? taken(binding, positions) : "";
	if (types !== "") name = `${name.replace(/_$/, "")}_${types}`;
	// A number is part of the word before it, as Rust writes `base64` and `int32`.
	name = name.replace(/([a-z])_([0-9])/g, "$1$2");
	if (binding.receiver === "none" && ownerName !== null && name === snakeCase(ownerName)) return `the_${name}`;
	// A static binding takes a proof first, so never has the shape of a trait's method.
	return RESERVED.has(name) || (TRAIT_METHODS.has(name) && binding.receiver !== "none") ? `${name}_` : name;
}

/** Each binding's name, by its key, and the bindings no name tells apart. */
export function nameBindings(bindings: readonly Binding[], reserved: (owner: string | null) => ReadonlySet<string>, ownerName: (owner: string | null) => string | null = () => null): { names: Map<string, string>; skipped: Skip[] } {
	const names = new Map<string, string>();
	const skipped: Skip[] = [];
	const byNamespace = new Map<string, Binding[]>();
	for (const binding of bindings) {
		const namespace = binding.owner ?? `module:${binding.module}`;
		byNamespace.set(namespace, [...(byNamespace.get(namespace) ?? []), binding]);
	}
	for (const members of byNamespace.values()) {
		const owner = members[0]?.owner ?? null;
		const defined = reserved(owner);
		const named = ownerName(owner);
		const levels = new Map(members.map((binding) => [bindingKey(binding), 0]));
		const positions = new Map<string, number[]>();
		let left = [...members];
		for (;;) {
			const grouped = new Map<string, Binding[]>();
			for (const binding of left) {
				const name = candidate(binding, levels.get(bindingKey(binding)) ?? 0, named, positions.get(bindingKey(binding)));
				grouped.set(name, [...(grouped.get(name) ?? []), binding]);
			}
			const clashing = [...grouped.entries()].filter(([name, group]) => group.length > 1 || defined.has(name));
			if (clashing.length === 0) {
				for (const [name, [binding]] of grouped) if (binding !== undefined) names.set(bindingKey(binding), name);
				break;
			}
			for (const [name, group] of clashing) {
				const apart = differing(group);
				for (const binding of group) {
					const level = (levels.get(bindingKey(binding)) ?? 0) + 1;
					if (level === 2) positions.set(bindingKey(binding), apart);
					if (level > 2) {
						skipped.push({ what: binding.what, reason: `named \`${name}\` in Rust, as another binding of its type is` });
						left = left.filter((other) => other !== binding);
					} else levels.set(bindingKey(binding), level);
				}
			}
		}
	}
	return { names, skipped };
}
