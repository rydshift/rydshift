// A function that would take more than a Rust function takes in this tree (its receiver and a
// feature's token counted) takes one struct of its parameters instead, each a field by its name:
// the compiler hands the struct's fields to the platform as the operation's arguments, in order.
import { typeName } from "../bindings/names.ts";
import type { RustFunction } from "./signatures.ts";

/** What a function takes at most: clippy's `too_many_arguments`. */
const MOST = 7;

/** A struct of a function's parameters, rendered, and its name. */
export type ArgumentsStruct = { readonly name: string; readonly text: string };

function taken(function_: RustFunction): number {
	const receiver = function_.receiver.kind === "none" ? 0 : 1;
	return receiver + (function_.token === null ? 0 : 1) + function_.parameters.length;
}

/** The parameter types of a struct's fields, each borrow of the struct's lifetime. */
function borrowing(rust: string): string {
	return rust.replace(/&(?!')/g, "&'a ");
}

/**
 * The struct's name: the owner's and the operation's, and where several forms of the operation
 * take too many, the arguments this form takes and another does not.
 */
function structName(owner: string, function_: RustFunction, siblings: readonly RustFunction[]): string {
	const base = `${owner}${typeName(function_.operation)}`;
	const others = siblings.filter((sibling) => sibling !== function_);
	if (others.length === 0) return `${base}Arguments`;
	const own = function_.parameters.filter((parameter) => others.some((other) => !other.parameters.some((theirs) => theirs.name === parameter.name)));
	return `${base}${own.map((parameter) => typeName(parameter.name)).join("")}Arguments`;
}

/**
 * `functions` of `owner` (a type's name, or a namespace's), each that takes too many parameters
 * taking one struct of them, and those structs.
 */
export function folded(owner: string, functions: readonly RustFunction[]): { readonly functions: RustFunction[]; readonly structs: ArgumentsStruct[] } {
	const crowded = functions.filter((function_) => taken(function_) > MOST);
	const structs: ArgumentsStruct[] = [];
	const names = new Set<string>();
	const result = functions.map((function_) => {
		if (!crowded.includes(function_)) return function_;
		if (function_.binding.includes("variadic")) throw new Error(`\`${owner}::${function_.name}\` takes too many parameters to fold, and spreads its last`);
		const name = structName(owner, function_, crowded.filter((other) => other.operation === function_.operation));
		if (names.has(name)) throw new Error(`two functions of \`${owner}\` would take the struct \`${name}\``);
		names.add(name);
		const borrows = function_.parameters.some((parameter) => parameter.rust.includes("&"));
		const fields = function_.parameters.map((parameter) => `    pub ${parameter.name}: ${borrows ? borrowing(parameter.rust) : parameter.rust},\n`).join("");
		const generics = borrows ? "<'a>" : "";
		structs.push({
			name,
			text: `/// The arguments of \`${owner}::${function_.name}\`, each by its name.\n#[cfg_attr(rydshift, rydshift_tool::web(arguments))]\npub struct ${name}${generics} {\n${fields}}\n\n`,
		});
		return {
			...function_,
			parameters: [{ name: "arguments", rust: `${name}${borrows ? "<'_>" : ""}`, ts: function_.parameters.map((parameter) => parameter.ts).join(", ") }],
		};
	});
	return { functions: result, structs };
}
