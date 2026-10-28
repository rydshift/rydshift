// Writes the generated modules of `rydshift::apple` (`rydshift/src/apple/foundation/`,
// `core_graphics/`, and the tokens they share in `available/`) from the symbol graphs Swift
// extracts from Xcode's SDKs, what Swift says of each binding and the raw values a program run on
// the Mac reads, then formats the Rust, each file itself. What it leaves out, and why, is
// `tooling/apple/skipped.txt`.
// usage: pixi run generate:apple
import { chooseBindings } from "./bindings.ts";
import { ancestors, rustFiles } from "./files.ts";
import { loadInputs } from "./inputs.ts";
import type { Availability } from "./model.ts";
import { buildModel } from "./model.ts";
import { nameBindings, RESERVED } from "./naming.ts";
import { chooseTypes, rawCandidates, RUST_MODULES } from "./plan.ts";
import { bindingKey, rawValues, typecheck } from "./probe.ts";
import { cleared, formatted, write } from "../bindings/files.ts";
import { snakeCase } from "../bindings/names.ts";
import { codeUnitOrder } from "../bindings/order.ts";

const ROOT = new URL("../../", import.meta.url).pathname;
const CRATE = `${ROOT}rydshift/src/apple/`;
const REPORT = `${ROOT}tooling/apple/skipped.txt`;

const inputs = await loadInputs();
const model = buildModel(inputs.graphs);
const mac = inputs.sdks.get("macos");
if (mac === undefined) throw new Error("no SDK of the Mac");
const raw = await rawValues(rawCandidates(model), mac);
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
const tokens = new Map<string, Availability>();
for (const binding of bindings) if (binding.token !== null) tokens.set(binding.token, binding.availability);

const rust = rustFiles({ types, bindings, names: named.names, tokens, values: raw.values });
for (const directory of [...RUST_MODULES.map((config) => config.name), "available"]) await cleared(`${CRATE}${directory}`);
await write(CRATE, rust);
await formatted(CRATE, rust.keys(), ROOT);

const skipped = [...chosenTypes.skipped, ...chosen.skipped, ...probed.skipped, ...named.skipped];
const lines = skipped.map((skip) => `${skip.what}: ${skip.reason}`).sort(codeUnitOrder);
await Deno.writeTextFile(REPORT, `# What the generator leaves out of \`rydshift::apple\`, and why: \`pixi run generate:apple\` writes it again.\n${lines.join("\n")}\n`);

const counts = new Map<string, number>();
for (const skip of skipped) {
	const reason = skip.reason.replace(/`[^`]*`/g, "`..`").replace(/: .*$/, "");
	counts.set(reason, (counts.get(reason) ?? 0) + 1);
}
console.log(`${types.size} types, ${bindings.length} bindings, ${tokens.size} tokens`);
for (const [reason, count] of [...counts.entries()].sort(([, first], [, second]) => second - first)) console.log(`left out: ${count} ${reason}`);
