// What Swift says of the bindings: whether it takes each call as a translation writes it, typed as
// a translation holds each value and importing what a translation imports, on each platform; and
// the raw value of each constant, which no graph has, from a program run on the Mac.
import type { Binding } from "./bindings.ts";
import { generic } from "./generics.ts";
import { cachePath, PLATFORMS, type Platform, type Sdk } from "./inputs.ts";
import type { BoundType, RawCandidate, RawRead, Skip } from "./plan.ts";
import { newerThanBaseline, swiftAvailable } from "./tokens.ts";
import { codeUnitOrder } from "../bindings/order.ts";

export function bindingKey(binding: Binding): string {
	return binding.set ? `${binding.precise}:set` : binding.precise;
}

/** The module a Swift path is in, where it is not Swift's own. */
export function moduleOf(swift: string): string[] {
	return [...swift.matchAll(/(?:^|[<, ])([A-Z][A-Za-z]*)\./g)].flatMap((match) => (match[1] === undefined || match[1] === "Swift" ? [] : [match[1]]));
}

/** The probe of one binding: a function that makes its call as a translation does. */
function probeFunction(binding: Binding, types: ReadonlyMap<string, BoundType>, name: string): { text: string; imports: Set<string> } {
	const owner = binding.owner === null ? null : (types.get(binding.owner) ?? null);
	const imports = new Set<string>(["Foundation"]);
	const parameters: string[] = [];
	// A conformer is a value of any type that conforms, and a generic type's member is probed over
	// its parameters, held as the type holds them.
	const receiverType = owner?.kind.kind === "direct" ? `some ${owner.swift}` : owner === null ? "" : generic(owner).swift;
	if (binding.receiver !== "none" && owner !== null) parameters.push(`_ receiver: ${receiverType}`);
	// A static method of a protocol a type conforms to itself is probed of any conformer.
	const typeParameters = owner?.kind.kind === "structure" ? owner.kind.parameters : owner?.kind.kind === "direct" && binding.receiver === "none" ? [{ name: "Conformer", bound: owner.precise }] : [];
	const generics = typeParameters.length === 0 ? "" : `<${typeParameters.map((parameter) => (parameter.bound === null ? parameter.name : `${parameter.name}: ${types.get(parameter.bound)?.swift ?? ""}`)).join(", ")}>`;
	binding.parameters.forEach((parameter, index) => parameters.push(`_ a${index}: ${parameter.type.swift}`));
	for (const named of [owner?.swift ?? "", ...binding.parameters.map((parameter) => parameter.type.swift), binding.output?.swift ?? ""]) for (const module of moduleOf(named)) imports.add(module);
	if (binding.declaredIn !== null) imports.add(binding.declaredIn);
	if (binding.operation === "function") imports.add(binding.spelled.split(".")[0] ?? "Foundation");
	// Content a builder makes is handed as a closure that gives it, as a translation hands it.
	const argument = (parameter: Binding["parameters"][number], index: number) => (parameter.built ? `{ () -> ${parameter.type.swift} in return a${index} }` : `a${index}`);
	const handed = (parameters: readonly Binding["parameters"][number][]) => parameters.map((parameter, index) => (parameter.label === null ? argument(parameter, index) : `${parameter.label}: ${argument(parameter, index)}`)).join(", ");
	const written = binding.set ? binding.parameters.slice(0, -1) : binding.parameters;
	const value = `a${binding.parameters.length - 1}`;
	const typePath = owner?.kind.kind === "direct" ? "Conformer" : (owner?.swift ?? "");
	for (const named of [receiverType, ...typeParameters.flatMap((parameter) => (parameter.bound === null ? [] : [types.get(parameter.bound)?.swift ?? ""]))]) for (const module of moduleOf(named)) imports.add(module);
	const target = binding.receiver === "none" ? typePath : "receiver";
	let call: string;
	switch (binding.operation) {
		case "init":
			call = `${typePath}(${handed(written)})`;
			break;
		case "method":
		case "static_method":
			call = `${target}.${binding.base}(${handed(written)})`;
			break;
		case "function":
			call = `${binding.spelled.split("(")[0]}(${handed(written)})`;
			break;
		case "property":
		case "static_property":
			call = `${target}.${binding.base}`;
			break;
		case "subscript":
			call = `${target}[${handed(written)}]`;
			break;
	}
	const attributes = [
		...(binding.token === null ? [] : [`@available(${swiftAvailable(binding.availability)})`]),
		// What Swift awaits a translation awaits in a task of the main actor's.
		...(binding.mainActor || binding.awaited ? ["@MainActor"] : []),
	];
	const awaited = binding.awaited ? `await ${call}` : call;
	const tried = binding.throws ? `try ${awaited}` : awaited;
	// A structure's mutating member is called on a variable, as a translation calls it on the
	// place a `&mut` reaches.
	const held = binding.receiver === "exclusive" ? ["    var receiver = receiver"] : [];
	const read = binding.receiver === "exclusive" ? ["    _ = receiver"] : [];
	// What a call gives is typed by where it goes, as a translation types it.
	const body = binding.set
		? [...held, `    ${call} = ${value}`, ...read]
		: binding.output === null
			? [...held, `    ${tried}`, ...read]
			: binding.receiver === "exclusive"
				? [...held, `    let given: ${binding.output.swift} = ${tried}`, ...read, "    return given"]
				: [`    return ${tried}`];
	const output = binding.set || binding.output === null ? "()" : binding.output.swift;
	return {
		text: [...attributes, `func ${name}${generics}(${parameters.join(", ")}) ${binding.awaited ? "async " : ""}${binding.throws ? "throws " : ""}-> ${output} {`, ...body, "}", ""].join("\n"),
		imports,
	};
}

async function digest(text: string): Promise<string> {
	const bytes = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text));
	return [...new Uint8Array(bytes)].map((byte) => byte.toString(16).padStart(2, "0")).join("");
}

async function run(command: string, args: readonly string[], cwd?: string): Promise<{ success: boolean; stdout: string; stderr: string }> {
	const result = await new Deno.Command(command, { args: [...args], stdout: "piped", stderr: "piped", ...(cwd === undefined ? {} : { cwd }) }).output();
	const decoder = new TextDecoder();
	return { success: result.success, stdout: decoder.decode(result.stdout), stderr: decoder.decode(result.stderr) };
}

/** What Swift reports of each probe on `platform`: each diagnostic's file and line. */
export async function typecheckOn(platform: Platform, sdk: Sdk, files: ReadonlyMap<string, string>): Promise<{ file: string; line: number; message: string }[]> {
	const key = await digest([sdk.target, ...[...files.entries()].map(([name, text]) => `${name}\n${text}`)].join("\n"));
	const cached = cachePath(`probes/${platform}-${key}.json`);
	try {
		return JSON.parse(await Deno.readTextFile(cached));
	} catch (error) {
		if (!(error instanceof Deno.errors.NotFound)) throw error;
	}
	const directory = await Deno.makeTempDir({ prefix: `rydshift-apple-probe-${platform}-` });
	for (const [name, text] of files) await Deno.writeTextFile(`${directory}/${name}`, text);
	const result = await run("xcrun", ["swiftc", "-typecheck", "-swift-version", "6", "-target", sdk.target, "-sdk", sdk.path, ...sdk.flags, "-module-name", "Probe", ...files.keys()], directory);
	const diagnostics: { file: string; line: number; message: string }[] = [];
	for (const line of result.stderr.split("\n")) {
		const match = /^(?:.*\/)?([A-Za-z0-9_]+\.swift):(\d+):\d+: (error|warning): (.*)$/.exec(line);
		if (match === null || match[1] === undefined || !files.has(match[1])) continue;
		diagnostics.push({ file: match[1], line: Number(match[2]), message: match[4] ?? "" });
	}
	if (!result.success && diagnostics.length === 0) throw new Error(`the probe for ${platform} failed with nothing to say of a binding:\n${result.stderr}`);
	await Deno.remove(directory, { recursive: true });
	await Deno.mkdir(cachePath("probes"), { recursive: true });
	await Deno.writeTextFile(cached, JSON.stringify(diagnostics));
	return diagnostics;
}

/** The probe of each record on `platform`, a file of its own: a value made of its fields, by
 * their labels in their order, and each field read back, as a translation converts one. A record
 * Swift does not take is a fault of the generator's, which fails. */
function recordProbes(types: ReadonlyMap<string, BoundType>, platform: Platform): Map<string, string> {
	const files = new Map<string, string>();
	for (const type of types.values()) {
		if (type.kind.kind !== "record" || type.presence[platform].kind === "never") continue;
		const fields = type.kind.fields;
		const imports = new Set(["Foundation", ...moduleOf(type.swift), ...fields.flatMap((field) => moduleOf(field.type.swift))]);
		const parameters = fields.map((field, index) => `_ a${index}: ${field.type.swift}`).join(", ");
		const made = fields.map((field, index) => `${field.swift}: a${index}`).join(", ");
		const read = fields.map((field, index) => `    let r${index}: ${field.type.swift} = made.${field.swift}`);
		const used = fields.length === 1 ? "r0" : `(${fields.map((_, index) => `r${index}`).join(", ")})`;
		files.set(`record_${type.rust}.swift`, [...[...imports].sort(codeUnitOrder).map((module) => `import ${module}`), "", `func probe_${type.rust}(${parameters}) -> ${type.swift} {`, `    let made = ${type.swift}(${made})`, ...read, `    _ = ${used}`, "    return made", "}", ""].join("\n"));
	}
	return files;
}

/** The bindings Swift takes on every platform each is on, and why each other is not bound. */
export async function typecheck(bindings: readonly Binding[], types: ReadonlyMap<string, BoundType>, sdks: ReadonlyMap<Platform, Sdk>): Promise<{ kept: Binding[]; skipped: Skip[] }> {
	let kept = [...bindings];
	const skipped: Skip[] = [];
	// A binding Swift rejects leaves the others as they were, so a second pass says nothing new
	// unless one rejection hid another.
	for (let pass = 0; pass < 4; pass += 1) {
		// Each platform is probed at once, and what each said is read in the platforms' order, so
		// a binding more than one rejects is reported for the same one every run.
		const said = new Map<Platform, Map<string, string>>();
		await Promise.all(PLATFORMS.map(async (platform) => {
			const found = new Map<string, string>();
			said.set(platform, found);
			const sdk = sdks.get(platform);
			if (sdk === undefined) throw new Error(`no SDK of ${platform}`);
			const groups = new Map<string, { lines: string[]; at: { line: number; key: string }[] }>();
			kept.forEach((binding, index) => {
				if (binding.availability[platform].kind === "never") return;
				const probe = probeFunction(binding, types, `probe_${index}`);
				const imports = [...probe.imports].sort(codeUnitOrder);
				const group = imports.join("_");
				const entry = groups.get(group) ?? { lines: imports.map((module) => `import ${module}`).concat([""]), at: [] };
				entry.at.push({ line: entry.lines.length + 1, key: bindingKey(binding) });
				entry.lines.push(...probe.text.split("\n"));
				groups.set(group, entry);
			});
			const files = new Map([...groups.entries()].map(([group, entry]) => [`probe_${group}.swift`, entry.lines.join("\n")]));
			for (const [name, text] of recordProbes(types, platform)) files.set(name, text);
			for (const diagnostic of await typecheckOn(platform, sdk, files)) {
				if (diagnostic.file.startsWith("record_")) throw new Error(`Swift does not take the record of ${diagnostic.file} on ${platform}: ${diagnostic.message}`);
				const at = groups.get(diagnostic.file.slice("probe_".length, -".swift".length))?.at ?? [];
				const owner = at.findLast((entry) => entry.line <= diagnostic.line);
				if (owner !== undefined && !found.has(owner.key)) found.set(owner.key, `Swift does not take it on ${platform}: ${diagnostic.message}`);
			}
		}));
		const failed = new Map<string, string>();
		for (const platform of PLATFORMS) {
			for (const [key, reason] of said.get(platform) ?? []) if (!failed.has(key)) failed.set(key, reason);
		}
		if (failed.size === 0) break;
		for (const binding of kept) {
			const reason = failed.get(bindingKey(binding));
			if (reason !== undefined) skipped.push({ what: binding.what, reason });
		}
		kept = kept.filter((binding) => !failed.has(bindingKey(binding)));
	}
	return { kept, skipped };
}

/** The raw value of each constant of `candidates`, by its identifier, and each one's raw type,
 * read by a program run on the Mac: built for the Mac where it has the type, and for Mac Catalyst,
 * which runs on it, where only that has it. A constant newer than the baseline is read where the
 * platform has it. */
export async function rawValues(candidates: readonly RawCandidate[], sdks: ReadonlyMap<Platform, Sdk>): Promise<RawRead> {
	const values = new Map<string, bigint>();
	const rawTypes = new Map<string, string>();
	for (const platform of ["macos", "catalyst"] as const) {
		const sdk = sdks.get(platform);
		if (sdk === undefined) throw new Error(`no SDK of ${platform}`);
		const read = candidates.filter((candidate) => candidate.readOn === platform);
		if (read.length === 0) continue;
		const output = await readRaw(read, platform, sdk);
		for (const line of output.split("\n")) {
			const [kind, precise, value] = line.split("\t");
			if (precise === undefined || value === undefined) continue;
			if (kind === "type") rawTypes.set(precise, value);
			else if (kind === "value") values.set(precise, BigInt(value));
		}
	}
	return { values, rawTypes };
}

/** What the program that reads the values of `candidates` on `platform` prints. */
async function readRaw(candidates: readonly RawCandidate[], platform: "macos" | "catalyst", sdk: Sdk): Promise<string> {
	const domain = platform === "macos" ? "macOS" : "macCatalyst";
	const modules = new Set(["Foundation", ...candidates.flatMap((candidate) => moduleOf(candidate.swift))]);
	const lines = [...[...modules].sort(codeUnitOrder).map((module) => `import ${module}`), ""];
	for (const type of candidates) {
		lines.push(`print("type\\t${type.precise}\\t\\(String(reflecting: ${type.swift}.RawValue.self))")`);
		for (const constant of type.constants) {
			const since = constant.availability[platform];
			if (since.kind === "never") continue;
			const read = `print("value\\t${constant.precise}\\t\\(${type.swift}.${constant.swift}.rawValue)")`;
			lines.push(since.kind === "version" && newerThanBaseline(since, platform) ? `if #available(${domain} ${since.version.major}.${since.version.minor}, *) { ${read} }` : read);
		}
	}
	const source = lines.join("\n");
	const arch = Deno.build.arch === "aarch64" ? "arm64" : "x86_64";
	// The program runs here, so it is built for this machine's architecture.
	const target = sdk.target.replace(/^[a-z0-9_]+-/, `${arch}-`);
	const key = await digest(`${target}\n${source}`);
	const cached = cachePath(`probes/raw-${key}.txt`);
	try {
		return await Deno.readTextFile(cached);
	} catch (error) {
		if (!(error instanceof Deno.errors.NotFound)) throw error;
	}
	const directory = await Deno.makeTempDir({ prefix: `rydshift-apple-raw-${platform}-` });
	await Deno.writeTextFile(`${directory}/raw.swift`, source);
	const built = await run("xcrun", ["swiftc", "-swift-version", "6", "-target", target, "-sdk", sdk.path, ...sdk.flags, "raw.swift", "-o", "raw"], directory);
	if (!built.success) throw new Error(`the probe of raw values on ${platform} does not build:\n${built.stderr}`);
	const ran = await run(`${directory}/raw`, []);
	if (!ran.success) throw new Error(`the probe of raw values on ${platform} failed:\n${ran.stderr}`);
	await Deno.remove(directory, { recursive: true });
	await Deno.mkdir(cachePath("probes"), { recursive: true });
	await Deno.writeTextFile(cached, ran.stdout);
	return ran.stdout;
}
