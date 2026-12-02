/**
 * What waits for something only another thread would do: the runtime has one thread, so it waits
 * forever, as Rust's thread does waiting for itself.
 */
export function waitForever(): never {
	for (;;) {
		// No other thread finishes what this one waits for.
	}
}
