// @ts-self-types="./host.d.ts"
// The platform's global object, typed by the declarations of `globals.ts`, which are the
// WebIDL the bindings are generated from: plain JavaScript, so that nothing claims a type of
// the platform that the compiler checks against what the engine running it has.
/** @type {import("./globals.ts").Host} */
export const host = globalThis;
