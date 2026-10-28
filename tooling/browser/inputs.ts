// What the browser bindings are generated from, pinned: webref's WebIDL, events and extracted
// algorithms (one commit of webref), MDN's browser-compat-data, and web-sys's bindings, whose
// `catch` marks what Gecko's IDL says throws. What is fetched is kept under
// `RYDSHIFT_BROWSER_INPUTS` (by default `target/browser-inputs`), so a second run reads it there.
import { parseAll } from "npm:@webref/idl@3.85.1";
import webrefEvents from "npm:@webref/events@1.27.0/events.json" with { type: "json" };
import compatData from "npm:@mdn/browser-compat-data@8.1.5" with { type: "json" };
import { Compat } from "npm:compute-baseline@0.5.0/browser-compat-data";
import { type Definition, definition } from "./idl.ts";
import { type Access, memberKey } from "./throws.ts";
import { codeUnitOrder } from "../bindings/order.ts";

/** The webref commit tagged `@webref/idl@3.85.1`, whose algorithms are those of its IDL. */
const WEBREF_COMMIT = "fcf4ac2b72fb43e66ea022f1337dc92ea4eb7fb0";
const WEB_SYS_VERSION = "0.3.106";

export type WebrefEvent = {
	readonly type: string;
	readonly interface?: string;
	readonly targets?: readonly { readonly target: string }[];
};

/** A step of an algorithm webref extracted, and the steps under it. */
export type AlgorithmStep = {
	readonly html?: string;
	readonly steps?: readonly AlgorithmStep[];
};

export type Algorithm = AlgorithmStep & {
	readonly name?: string;
	readonly href?: string;
};

/** Where a spec defines one of its IDL members: what it is for and its anchor. */
export type MemberDefinition = {
	/** The interfaces or mixins it is a member of. */
	readonly owners: readonly string[];
	/** Its name, without the arguments of an operation. */
	readonly name: string;
	readonly kind: "method" | "attribute" | "constructor";
	readonly href: string;
};

export type Inputs = {
	/** Each spec's definitions, by its short name. */
	readonly idl: ReadonlyMap<string, readonly Definition[]>;
	readonly events: readonly WebrefEvent[];
	readonly compat: Compat;
	readonly algorithms: readonly Algorithm[];
	readonly definitions: readonly MemberDefinition[];
	/** The `memberKey` of every member web-sys marks `catch`. */
	readonly geckoThrows: ReadonlySet<string>;
};

function cacheDirectory(): string {
	return Deno.env.get("RYDSHIFT_BROWSER_INPUTS") ?? new URL("../../target/browser-inputs", import.meta.url).pathname;
}

async function fetched(url: string, path: string): Promise<string> {
	try {
		return await Deno.readTextFile(path);
	} catch (error) {
		if (!(error instanceof Deno.errors.NotFound)) throw error;
	}
	const response = await fetch(url);
	if (!response.ok) throw new Error(`cannot fetch ${url}: ${response.status}`);
	const text = await response.text();
	await Deno.mkdir(path.slice(0, path.lastIndexOf("/")), { recursive: true });
	await Deno.writeTextFile(path, text);
	return text;
}

const WEBREF = `https://raw.githubusercontent.com/w3c/webref/${WEBREF_COMMIT}/ed/`;

/** Each of webref's extracts of the kind `kind` (`algorithms`, `dfns`), as its JSON. */
async function extracts(cache: string, kind: "algorithms" | "dfns"): Promise<unknown[]> {
	const index: unknown = JSON.parse(await fetched(`${WEBREF}index.json`, `${cache}/webref-${WEBREF_COMMIT}/index.json`));
	const results = record(index, "webref's index").results;
	if (!Array.isArray(results)) throw new Error("webref's index has no results");
	const files = results.flatMap((result: unknown) => {
		const file = record(result, "a result of webref's index")[kind];
		return typeof file === "string" ? [file] : [];
	});
	const texts = await Promise.all(files.map((file) => fetched(`${WEBREF}${file}`, `${cache}/webref-${WEBREF_COMMIT}/${file}`)));
	return texts.map((text) => JSON.parse(text));
}

function record(value: unknown, where: string): Readonly<Record<string, unknown>> {
	if (typeof value !== "object" || value === null || Array.isArray(value)) throw new Error(`${where}: expected an object`);
	return Object.fromEntries(Object.entries(value));
}

function strings(value: unknown): string[] {
	return Array.isArray(value) ? value.filter((item): item is string => typeof item === "string") : [];
}

/** An algorithm's step, read from what webref extracted. */
function algorithmStep(value: unknown): AlgorithmStep {
	const step = record(value, "an algorithm's step");
	return {
		...(typeof step.html === "string" ? { html: step.html } : {}),
		steps: Array.isArray(step.steps) ? step.steps.map(algorithmStep) : [],
	};
}

async function algorithms(cache: string): Promise<Algorithm[]> {
	return (await extracts(cache, "algorithms")).flatMap((extract) => {
		const list = record(extract, "an algorithms extract").algorithms;
		if (!Array.isArray(list)) return [];
		return list.map((entry: unknown) => {
			const algorithm = record(entry, "an algorithm");
			return {
				...algorithmStep(entry),
				...(typeof algorithm.name === "string" ? { name: algorithm.name } : {}),
				...(typeof algorithm.href === "string" ? { href: algorithm.href } : {}),
			};
		});
	});
}

async function definitions(cache: string): Promise<MemberDefinition[]> {
	return (await extracts(cache, "dfns")).flatMap((extract) => {
		const list = record(extract, "a dfns extract").dfns;
		if (!Array.isArray(list)) return [];
		return list.flatMap((entry: unknown) => {
			const definition = record(entry, "a definition");
			const kind = definition.type;
			const [text] = strings(definition.linkingText);
			if ((kind !== "method" && kind !== "attribute" && kind !== "constructor") || text === undefined || typeof definition.href !== "string") return [];
			return [{ owners: strings(definition.for), name: text.replace(/\(.*$/, ""), kind, href: definition.href }];
		});
	});
}

/** web-sys's generated bindings, from its published crate. */
async function webSysSources(cache: string): Promise<string[]> {
	const directory = `${cache}/web-sys-${WEB_SYS_VERSION}`;
	const features = `${directory}/src/features`;
	try {
		await Deno.stat(features);
	} catch (error) {
		if (!(error instanceof Deno.errors.NotFound)) throw error;
		const response = await fetch(`https://crates.io/api/v1/crates/web-sys/${WEB_SYS_VERSION}/download`, {
			headers: { "user-agent": "rydshift browser bindings generator" },
		});
		if (!response.ok) throw new Error(`cannot fetch web-sys ${WEB_SYS_VERSION}: ${response.status}`);
		const archive = `${cache}/web-sys-${WEB_SYS_VERSION}.crate`;
		await Deno.mkdir(cache, { recursive: true });
		await Deno.writeFile(archive, new Uint8Array(await response.arrayBuffer()));
		const extract = await new Deno.Command("tar", { args: ["xzf", archive, "-C", cache] }).output();
		if (!extract.success) throw new Error(`cannot extract ${archive}: ${new TextDecoder().decode(extract.stderr)}`);
	}
	const sources: string[] = [];
	for await (const entry of Deno.readDir(features)) {
		if (entry.isFile && entry.name.endsWith(".rs")) sources.push(await Deno.readTextFile(`${features}/${entry.name}`));
	}
	return sources;
}

/**
 * What web-sys marks `catch`, by `memberKey`: each `#[wasm_bindgen(..)]` names its class and,
 * where the Rust name is not the JavaScript one, its JavaScript name, with `getter` and `setter`
 * for an attribute.
 */
export function geckoThrows(sources: readonly string[]): Set<string> {
	const throws = new Set<string>();
	// An attribute's strings may hold `]`: `#[doc = "[MDN Documentation](..)"]`.
	const binding = /#\[wasm_bindgen\(((?:[^\]"]|"(?:[^"\\]|\\.)*")*?)\)\]\s*(?:#\[(?:[^\]"]|"(?:[^"\\]|\\.)*")*\]\s*)*pub fn (\w+)/gs;
	for (const source of sources) {
		for (const match of source.matchAll(binding)) {
			const options = match[1] ?? "";
			const rustName = match[2] ?? "";
			const jsClass = /js_class\s*=\s*"([^"]+)"/.exec(options)?.[1];
			if (jsClass === undefined) continue;
			const named = /(?:js_name|getter|setter)\s*=\s*"?([A-Za-z_$][\w$]*)"?/.exec(options)?.[1];
			const member = named ?? (/\bconstructor\b/.test(options) ? "constructor" : camelCase(rustName.replace(/^(get|set)_/, "")));
			const access: Access = /\bgetter\b/.test(options) ? "get" : /\bsetter\b/.test(options) ? "set" : "call";
			if (/\bcatch\b/.test(options)) throws.add(memberKey(jsClass, member, access));
		}
	}
	return throws;
}

function camelCase(snake: string): string {
	return snake.replace(/_([a-z0-9])/g, (_, letter: string) => letter.toUpperCase());
}

export async function loadInputs(): Promise<Inputs> {
	const cache = cacheDirectory();
	// What webidl2 parsed is untyped JavaScript, read into types here.
	const parsed: unknown = await parseAll();
	if (typeof parsed !== "object" || parsed === null) throw new Error("webref gave no IDL");
	const idl = new Map<string, Definition[]>(
		// A directory lists its files in an order of the filesystem's, so the specs are sorted.
		Object.entries(parsed).sort(([first], [second]) => codeUnitOrder(first, second)).map(([spec, tree]) => {
			if (!Array.isArray(tree)) throw new Error(`${spec}: the IDL is not a list of definitions`);
			return [spec, tree.flatMap((entry: unknown) => definition(entry, spec) ?? [])];
		}),
	);
	return {
		idl,
		events: webrefEvents,
		compat: new Compat(compatData),
		algorithms: await algorithms(cache),
		definitions: await definitions(cache),
		geckoThrows: geckoThrows(await webSysSources(cache)),
	};
}
