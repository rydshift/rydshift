/** A Rust `String`, including the capacity of its `RawVec<u8>`. */
export class RustString {
	constructor(
		public text: string,
		public len: number,
		public cap: number,
	) {}
}
