// Writes one module per numeric type into the runtime, `src/num/integer/namespaces/<kind>.ts` and
// `src/num/float/namespaces/<kind>.ts`: each binds the members of the namespace to the functions
// that implement them for that type, so a bundler keeps only the members a program calls.
// usage: node tooling/generate-numeric-modules.ts
import { writeFloatModules } from "./numeric-modules/floats.ts";
import { writeIntegerModules } from "./numeric-modules/integers.ts";

console.log(`wrote ${writeIntegerModules()} integer modules`);
console.log(`wrote ${writeFloatModules()} float modules`);
