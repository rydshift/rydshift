export interface Item {
	quality: number;
}

export namespace Item {
	export function make(quality: number): Item {
		return { quality };
	}
}
