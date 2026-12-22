/** Where a string's buffer lies once its address is read: the storage made for it and the capacity it was made at. */
export class StringBuffer {
	storage: object | undefined = undefined;
	cap = 0;
}

/**
 * A Rust `String`, including the capacity of its `RawVec<u8>`. A string made of another that keeps the buffer is handed
 * the other's `buffer`, so it lies where the other did until its capacity changes.
 */
export class RustString {
	constructor(
		public text: string,
		public len: number,
		public cap: number,
		public buffer?: StringBuffer,
	) {}
}
