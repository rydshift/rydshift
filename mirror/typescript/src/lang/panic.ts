export class RustPanic extends Error {
	override readonly name = "RustPanic";

	constructor(message: string) {
		super(message);
	}
}

export function panic(message: string): never {
	throw new RustPanic(message);
}
