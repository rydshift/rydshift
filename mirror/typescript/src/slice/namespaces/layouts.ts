// The `Layouts` namespace: the layout of a type generic code builds, composed of the layouts of
// the parts it is handed as rustc lays out the same parts.
export { array, enumeration, laid, structure, tuple } from "../sort/compose.ts";
export { fieldOffset } from "../sort/rust-layout.ts";
