// The `PointerSized` namespace: how an `isize` or a `usize` crosses between a crate that holds
// them as bigints and the runtime.
export { narrow, narrowRange, narrowSigned, pair, same, triple, wide, wideSigned } from "../crossing.ts";
