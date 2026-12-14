import { describe, expect, it } from "vitest";
import { Context, Waker } from "../src/index.ts";
import { DEFAULT_SPEC, type FormatSpec, Formatter, StringSink } from "../src/fmt/fmt.ts";
import { pointer } from "../src/fmt/pointer.ts";

function written(write: (formatter: Formatter) => unknown, spec: Partial<FormatSpec> = {}): string {
	const sink = new StringSink();
	write(new Formatter({ ...DEFAULT_SPEC, ...spec }, sink));
	return sink.text;
}

describe("Waker and Context", () => {
	it("write pointers as Rust does", () => {
		expect(written((formatter) => pointer(formatter, 0n))).toBe("0x0");
		expect(written((formatter) => pointer(formatter, 0xbeefn), { alternate: true })).toBe("0x000000000000beef");
		expect(written((formatter) => pointer(formatter, 0xbeefn), { width: 8 })).toBe("  0xbeef");
	});

	it("debug the waker's addresses, the no-op clone's vtable the library's own", () => {
		const waker = Waker.noop();
		const text = written((formatter) => Waker.Debug.fmt(waker, formatter));
		expect(text.startsWith("Waker { data: 0x0, vtable: 0x")).toBe(true);
		// A clone of the no-op waker has the library's own vtable, another allocation than
		// `Waker::noop`'s in a program cargo builds.
		const cloned = written((formatter) => Waker.Debug.fmt(Waker.Clone.clone(waker), formatter));
		expect(cloned.startsWith("Waker { data: 0x0, vtable: 0x")).toBe(true);
		expect(cloned).not.toBe(text);
		expect(written((formatter) => Context.Debug.fmt(Context.fromWaker(waker), formatter))).toBe(`Context { waker: ${text} }`);
	});

	it("call a closure, which the last clone drops", () => {
		const events: string[] = [];
		const waker = Waker.calling(
			() => {
				events.push("woken");
			},
			() => events.push("dropped"),
		);
		const clone = Waker.Clone.clone(waker);
		Waker.wake(waker);
		Waker.wakeOwned(waker);
		expect(events).toEqual(["woken", "woken"]);
		Waker.drop(clone);
		expect(events).toEqual(["woken", "woken", "dropped"]);
	});
});
