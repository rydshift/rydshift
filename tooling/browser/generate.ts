// Writes the bindings of `rydshift::web` (`rydshift/src/web/sys/`, its feature tokens in
// `sys/features/`) and the runtime's declarations of the platform
// (`mirror/typescript/src/browser/globals.ts` and `globals/`) from webref's WebIDL,
// browser-compat-data and the throws data, then formats the Rust, each file itself.
// usage: pixi run generate:browser
import { cleared, formatted, write } from "../bindings/files.ts";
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

const inputs = await loadInputs();
const model = buildModel(inputs.idl);
const plan = planBindings(model, new SupportTable(inputs.compat), new ThrowsTable(inputs.algorithms, inputs.definitions, inputs.geckoThrows), inputs.events);

await cleared(`${CRATE}sys`);
const rust = rustFiles(plan, model);
await write(CRATE, rust);
await cleared(`${RUNTIME}globals`);
await write(RUNTIME, declarationFiles(plan, model));

await formatted(CRATE, rust.keys(), ROOT);

const functions = [...plan.handles.values()].reduce((sum, handle) => sum + [...handle.functions.values()].reduce((count, list) => count + list.length, 0), 0);
console.log(`${plan.handles.size} interfaces, ${functions} functions, ${plan.namespaces.size} namespaces`);
console.log(`${plan.types.reached.size} dictionaries and enumerations, ${plan.types.unions.size} unions`);
console.log(`${plan.features.size} feature tokens, ${plan.exceptions.size} exceptions, ${plan.exceptionEnums.size} exception enums`);
console.log(`${plan.events.length} event types, at ${plan.events.reduce((sum, event) => sum + event.targets.size, 0)} interfaces`);
for (const [reason, count] of plan.skipped) console.log(`left out: ${count} ${reason}`);
