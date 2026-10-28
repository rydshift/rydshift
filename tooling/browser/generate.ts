// Writes the bindings of `rydshift::web` (`rydshift/src/web/sys/`, its feature tokens in
// `sys/features/`) and the runtime's declarations of the platform
// (`mirror/typescript/src/browser/globals.ts` and `globals/`) from webref's WebIDL,
// browser-compat-data and the throws data, then formats the Rust, each file itself.
// usage: pixi run generate:browser
import { declarationFiles } from "./declarations.ts";
import { rustFiles } from "./files.ts";
import { loadInputs } from "./inputs.ts";
import { buildModel } from "./model.ts";
import { planBindings } from "./plan.ts";
import { SupportTable } from "./support.ts";
import { ThrowsTable } from "./throws.ts";

const ROOT = new URL("../../", import.meta.url).pathname;
const CRATE = `${ROOT}rydshift/src/web/`;
const RUNTIME = `${ROOT}mirror/typescript/src/browser/`;

/** Empties a directory of generated files, which this run writes again. */
async function cleared(directory: string): Promise<void> {
	try {
		await Deno.remove(directory, { recursive: true });
	} catch (error) {
		if (!(error instanceof Deno.errors.NotFound)) throw error;
	}
}

async function write(base: string, files: ReadonlyMap<string, string>): Promise<void> {
	for (const [path, text] of files) {
		const full = `${base}${path}`;
		await Deno.mkdir(full.slice(0, full.lastIndexOf("/")), { recursive: true });
		await Deno.writeTextFile(full, text);
	}
}

const inputs = await loadInputs();
const model = buildModel(inputs.idl);
const plan = planBindings(model, new SupportTable(inputs.compat), new ThrowsTable(inputs.algorithms, inputs.definitions, inputs.geckoThrows), inputs.events);

await cleared(`${CRATE}sys`);
const rust = rustFiles(plan, model);
await write(CRATE, rust);
await cleared(`${RUNTIME}globals`);
await write(RUNTIME, declarationFiles(plan, model));

// Each file is formatted itself: `cargo fmt` follows `mod`, and not what a module includes.
const format = await new Deno.Command("rustfmt", { args: ["--edition", "2024", ...[...rust.keys()].map((path) => `${CRATE}${path}`)], cwd: ROOT }).output();
if (!format.success) throw new Error(`rustfmt failed:\n${new TextDecoder().decode(format.stderr)}`);

const functions = [...plan.handles.values()].reduce((sum, handle) => sum + [...handle.functions.values()].reduce((count, list) => count + list.length, 0), 0);
console.log(`${plan.handles.size} interfaces, ${functions} functions, ${plan.namespaces.size} namespaces`);
console.log(`${plan.types.reached.size} dictionaries and enumerations, ${plan.types.unions.size} unions`);
console.log(`${plan.features.size} feature tokens, ${plan.exceptions.size} exceptions, ${plan.exceptionEnums.size} exception enums`);
console.log(`${plan.events.length} event types, at ${plan.events.reduce((sum, event) => sum + event.targets.size, 0)} interfaces`);
for (const [reason, count] of plan.skipped) console.log(`left out: ${count} ${reason}`);
