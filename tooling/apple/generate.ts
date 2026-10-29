// Writes the generated modules of `rydshift::apple` (`rydshift/src/apple/core_graphics/`,
// `foundation/`, `appkit/`, `uikit/`, and the tokens they share in `available/`) from the symbol
// graphs Swift extracts from Xcode's SDKs, what Swift says of each binding and adapter and the raw
// values a program run on the Mac reads, then formats the Rust, each file itself. What it leaves
// out, and why, is `tooling/apple/skipped.txt`.
// usage: pixi run generate:apple
import { type Binding, chooseBindings, preferredForms } from "./bindings.ts";
import { scopedTypes } from "./scope.ts";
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

const inputs = await loadInputs();
const model = buildModel(inputs.graphs);
const raw = await rawValues(rawCandidates(model), inputs.sdks);
const chosenTypes = chooseTypes(model, raw);
// Of Foundation, what the other frameworks and its services take and give, found by binding over
// every type, then bound over what is kept.
const scope = scopedTypes(chosenTypes.types, chooseBindings(model, chosenTypes.types).bindings);
const types = scope.types;
const chosen = chooseBindings(model, types);
const freeOfFoundation = (binding: Binding) => binding.owner === null && binding.module === "foundation";
const unscoped = chosen.bindings.filter(freeOfFoundation).map((binding) => ({ what: binding.what, reason: "a function of Foundation's, which a translation has of Rust's own" }));
const probed = await typecheck(chosen.bindings.filter((binding) => !freeOfFoundation(binding)), types, inputs.sdks);
// Of the forms of a member Swift takes, the one a binding is made of.
const preferred = preferredForms(probed.kept);
const named = nameBindings(preferred.bindings, (owner) => {
	const type = owner === null ? undefined : types.get(owner);
	if (type === undefined) return RESERVED;
	return new Set([...RESERVED, ...ancestors(type, types).map((ancestor) => `as_${snakeCase(ancestor.rust)}`)]);
}, (owner) => (owner === null ? null : (types.get(owner)?.rust ?? null)));
const bindings = preferred.bindings.filter((binding) => named.names.has(bindingKey(binding)));
const chosenRequirements = chooseRequirements(model, types);
const adapters = await probeAdapters(types, chosenRequirements.requirements, chosenRequirements.unadoptable, inputs.sdks);
const namedRequirements = nameBindings(adapters.kept, () => RESERVED);
const names = new Map([...named.names, ...namedRequirements.names]);
const requirements = adapters.kept.filter((requirement) => names.has(bindingKey(requirement)));
const tokens = new Map<string, Availability>();
for (const binding of bindings) if (binding.token !== null) tokens.set(binding.token, binding.availability);

const unadoptable = adapters.unadoptable;
const adoptable = new Set([...types.values()].filter((type) => type.kind.kind === "protocol" && !unadoptable.has(type.precise)).map((type) => type.precise));
const rust = rustFiles({ types, bindings, requirements: requirements.filter((requirement) => adoptable.has(requirement.owner ?? "")), adoptable, names, tokens, values: raw.values });
for (const directory of [...RUST_MODULES.map((config) => config.name), "available"]) await cleared(`${CRATE}${directory}`);
await write(CRATE, rust);
await formatted(CRATE, rust.keys(), ROOT);
console.log(`${types.size} types, ${bindings.length} bindings, ${adoptable.size} adoptable protocols, ${tokens.size} tokens`);

const refused = [...unadoptable].map(([precise, reason]) => ({ what: `${types.get(precise)?.swift ?? precise} (adapter)`, reason }));
const skipped = [...chosenTypes.skipped, ...scope.skipped, ...unscoped, ...chosen.skipped, ...probed.skipped, ...preferred.skipped, ...named.skipped, ...chosenRequirements.skipped, ...adapters.skipped, ...namedRequirements.skipped, ...refused];
const lines = skipped.map((skip) => `${skip.what}: ${skip.reason}`).sort(codeUnitOrder);
await Deno.writeTextFile(REPORT, `# What the generator leaves out of \`rydshift::apple\`, and why: \`pixi run generate:apple\` writes it again.\n${lines.join("\n")}\n`);

const counts = new Map<string, number>();
for (const skip of skipped) {
	const reason = skip.reason.replace(/`[^`]*`/g, "`..`").replace(/: .*$/, "");
	counts.set(reason, (counts.get(reason) ?? 0) + 1);
}
for (const [reason, count] of [...counts.entries()].sort(([, first], [, second]) => second - first)) console.log(`left out: ${count} ${reason}`);
