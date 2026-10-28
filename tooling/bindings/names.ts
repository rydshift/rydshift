// Rust names of a platform's: `HTMLButtonElement` is `HtmlButtonElement`, `querySelector` is
// `query_selector`, `"no-referrer-when-downgrade"` is `NoReferrerWhenDowngrade`. Every generator
// of bindings names what it writes by these.

/** Rust's keywords, strict and reserved: a name that is one takes an underscore after it. */
const KEYWORDS = new Set([
	"abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate", "do", "dyn", "else",
	"enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl", "in", "let", "loop", "macro", "match", "mod",
	"move", "mut", "override", "priv", "pub", "ref", "return", "self", "static", "struct", "super", "trait", "true",
	"try", "type", "typeof", "union", "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
]);

/** The words of an identifier: a run of capitals before a capitalised word is one word. */
export function words(identifier: string): string[] {
	return identifier.match(/[A-Z]+(?=[A-Z][a-z])|[A-Z]?[a-z]+|[A-Z]+|[0-9]+/g) ?? [];
}

function capitalised(word: string): string {
	return word.charAt(0).toUpperCase() + word.slice(1).toLowerCase();
}

/** The Rust name of an interface, dictionary, enum or union: upper camel case. */
export function typeName(identifier: string): string {
	return words(identifier).map(capitalised).join("");
}

/** An identifier in snake case, as it is: what longer names are made of. */
export function snakeCase(identifier: string): string {
	return words(identifier).map((word) => word.toLowerCase()).join("_");
}

/** A snake case name Rust takes: past the keywords, and not starting with a digit. */
export function escaped(name: string): string {
	if (name === "") return "value_";
	if (/^[0-9]/.test(name)) return `n${name}`;
	return KEYWORDS.has(name) ? `${name}_` : name;
}

/** The Rust name of a member or field: snake case, past the keywords. */
export function memberName(identifier: string): string {
	return escaped(snakeCase(identifier));
}

/** The Rust name of a value of a string enumeration. */
export function variantName(value: string): string {
	const name = value.split(/[^A-Za-z0-9]+/).filter((part) => part.length > 0).flatMap(words).map(capitalised).join("");
	if (name === "") return "Empty";
	// `Self` is a keyword, as a variant's name is too.
	if (name === "Self") return "SelfValue";
	return /^[0-9]/.test(name) ? `Value${name}` : name;
}

/** The file a Rust item is written to: snake case. */
export function fileName(identifier: string): string {
	const name = words(identifier).map((word) => word.toLowerCase()).join("_");
	return KEYWORDS.has(name) ? `${name}_` : name;
}
