/** A Rust `String`, including the capacity of its `RawVec<u8>`. */
export class RustString {
	constructor(
		readonly text: string,
		readonly len: number,
		readonly cap: number,
	) {}
}
