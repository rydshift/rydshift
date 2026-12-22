// The allocations of the program an island keeps copies of (`rydshift_island`'s
// `wire/allocations.rs`), which it lets go of once nothing of the program reaches them: each is
// named before the next placement a call of that island writes.

/** What one crate's half of an island was lent, by the storage each allocation is. */
export class Releases {
	private readonly lent = new WeakMap<object, Set<bigint>>();
	private gone: bigint[] = [];
	private readonly forgotten = new FinalizationRegistry((allocation: bigint) => {
		this.gone.push(allocation);
	});

	/** The island was lent something of `allocation`, which `storage` is while anything reaches it. */
	note(storage: object, allocation: bigint): undefined {
		const known = this.lent.get(storage);
		if (known?.has(allocation) === true) return;
		if (known === undefined) this.lent.set(storage, new Set([allocation]));
		else known.add(allocation);
		this.forgotten.register(storage, allocation);
	}

	/** The allocations collected since this was last asked. */
	collected(): readonly bigint[] {
		if (this.gone.length === 0) return this.gone;
		const collected = this.gone;
		this.gone = [];
		return collected;
	}
}
