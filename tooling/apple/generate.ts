// Writes the generated modules of `rydshift::apple` (`rydshift/src/apple/core_graphics/`,
// `foundation/`, `appkit/`, `uikit/`, and the tokens they share in `available/`) from the symbol
// graphs Swift extracts from Xcode's SDKs, what Swift says of each binding and adapter and the raw
// values a program run on the Mac reads, then formats the Rust, each file itself. What it leaves
// out, and why, is `tooling/apple/skipped.txt`.
// usage: pixi run generate:apple
import { chooseBindings } from "./bindings.ts";
import { ancestors, rustFiles } from "./files.ts";
import { loadInputs } from "./inputs.ts";
import type { Availability } from "./model.ts";
import { buildModel } from "./model.ts";
import { nameBindings, RESERVED } from "./naming.ts";
import { chooseTypes, rawCandidates, RUST_MODULES } from "./plan.ts";
import { bindingKey, rawValues, typecheck } from "./probe.ts";
import { chooseRequirements, probeAdapters } from "./protocols.ts";
import { cleared, formatted, write } from "../bindings/files.ts";
import { snakeCase } from "../bindings/names.ts";
import { codeUnitOrder } from "../bindings/order.ts";

const ROOT = new URL("../../", import.meta.url).pathname;
const CRATE = `${ROOT}rydshift/src/apple/`;
const REPORT = `${ROOT}tooling/apple/skipped.txt`;
/** The tree's limit on a file's lines, which `tooling/tests/line_limit.rs` holds it to. */
const LINE_LIMIT = 500;

const inputs = await loadInputs();
const model = buildModel(inputs.graphs);
const raw = await rawValues(rawCandidates(model), inputs.sdks);
const chosenTypes = chooseTypes(model, raw);
const types = chosenTypes.types;
const chosen = chooseBindings(model, types);
const probed = await typecheck(chosen.bindings, types, inputs.sdks);
const named = nameBindings(probed.kept, (owner) => {
	const type = owner === null ? undefined : types.get(owner);
	if (type === undefined) return RESERVED;
	return new Set([...RESERVED, ...ancestors(type, types).map((ancestor) => `as_${snakeCase(ancestor.rust)}`)]);
}, (owner) => (owner === null ? null : (types.get(owner)?.rust ?? null)));
const bindings = probed.kept.filter((binding) => named.names.has(bindingKey(binding)));
const chosenRequirements = chooseRequirements(model, types);
const adapters = await probeAdapters(types, chosenRequirements.requirements, chosenRequirements.unadoptable, inputs.sdks);
const namedRequirements = nameBindings(adapters.kept, () => RESERVED);
const names = new Map([...named.names, ...namedRequirements.names]);
const requirements = adapters.kept.filter((requirement) => names.has(bindingKey(requirement)));
const tokens = new Map<string, Availability>();
for (const binding of bindings) if (binding.token !== null) tokens.set(binding.token, binding.availability);

// A protocol is adoptable where its trait, which cannot be split, fits in one file as rustfmt
// writes it: each that does not is left out, and the files written again.
const unadoptable = new Map(adapters.unadoptable);
for (;;) {
	const adoptable = new Set([...types.values()].filter((type) => type.kind.kind === "protocol" && !unadoptable.has(type.precise)).map((type) => type.precise));
	const rust = rustFiles({ types, bindings, requirements: requirements.filter((requirement) => adoptable.has(requirement.owner ?? "")), adoptable, names, tokens, values: raw.values });
	for (const directory of [...RUST_MODULES.map((config) => config.name), "available"]) await cleared(`${CRATE}${directory}`);
	await write(CRATE, rust);
	await formatted(CRATE, rust.keys(), ROOT);
	let refusedNow = 0;
	for (const path of rust.keys()) {
		if ((await Deno.readTextFile(`${CRATE}${path}`)).split("\n").length - 1 <= LINE_LIMIT) continue;
		const protocol = [...adoptable].find((precise) => rust.get(path)?.includes(`pub trait ${types.get(precise)?.rust ?? ""}: `));
		if (protocol === undefined) throw new Error(`${path} is longer than the tree's ${LINE_LIMIT} lines, and holds no trait to leave out`);
		unadoptable.set(protocol, "a trait of more requirements than one file holds");
		refusedNow += 1;
	}
	if (refusedNow === 0) {
		console.log(`${types.size} types, ${bindings.length} bindings, ${adoptable.size} adoptable protocols, ${tokens.size} tokens`);
		break;
	}
}

const refused = [...unadoptable].map(([precise, reason]) => ({ what: `${types.get(precise)?.swift ?? precise} (adapter)`, reason }));
const skipped = [...chosenTypes.skipped, ...chosen.skipped, ...probed.skipped, ...named.skipped, ...chosenRequirements.skipped, ...adapters.skipped, ...namedRequirements.skipped, ...refused];
const lines = skipped.map((skip) => `${skip.what}: ${skip.reason}`).sort(codeUnitOrder);
await Deno.writeTextFile(REPORT, `# What the generator leaves out of \`rydshift::apple\`, and why: \`pixi run generate:apple\` writes it again.\n${lines.join("\n")}\n`);

const counts = new Map<string, number>();
for (const skip of skipped) {
	const reason = skip.reason.replace(/`[^`]*`/g, "`..`").replace(/: .*$/, "");
	counts.set(reason, (counts.get(reason) ?? 0) + 1);
}
for (const [reason, count] of [...counts.entries()].sort(([, first], [, second]) => second - first)) console.log(`left out: ${count} ${reason}`);
