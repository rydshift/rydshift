import { describe, expect, it } from "vitest";
import { Context, ContextBuilder, LocalWaker, Waker } from "../src/index.ts";
import { DEFAULT_SPEC, Formatter, StringSink } from "../src/fmt/fmt.ts";
import type { ContextData } from "../src/future/waker.ts";

function written(write: (formatter: Formatter) => unknown, alternate = false): string {
	const sink = new StringSink();
	write(new Formatter({ ...DEFAULT_SPEC, alternate }, sink));
	return sink.text;
}

function data(value: number, identity: string): ContextData {
	return { data: value, vtable: { typeId: identity, Any: { typeId: identity } } };
}

describe("LocalWaker and ContextBuilder", () => {
	it("write a local waker under its own name, with the waker's addresses", () => {
		const waker = Waker.noop();
		const local = written((formatter) => LocalWaker.Debug.fmt(waker, formatter));
		const shared = written((formatter) => Waker.Debug.fmt(waker, formatter));
		expect(local.startsWith("LocalWaker { data: 0x0, vtable: 0x")).toBe(true);
		expect(local.slice("Local".length)).toBe(shared);
	});

	it("give a context of a waker alone the waker as its local waker, and the unit as its data", () => {
		const waker = Waker.noop();
		const context = Context.fromWaker(waker);
		expect(Context.localWaker(context)).toBe(waker);
		const unit = data(0, "unit");
		expect(Context.ext(context, unit)).toBe(unit);
	});

	it("build a context of what each method replaced, and of another context", () => {
		const waker = Waker.noop();
		const local = Waker.ofFunction(() => undefined);
		const count = data(3, "u32");
		const built = ContextBuilder.build(
			ContextBuilder.withExt(ContextBuilder.withLocalWaker(ContextBuilder.fromWaker(waker), local), count),
		);
		expect(built.waker).toBe(waker);
		expect(Context.localWaker(built)).toBe(local);
		expect(Context.ext(built, data(0, "unit"))).toBe(count);
		const other = Waker.ofFunction(() => undefined);
		const inner = ContextBuilder.build(ContextBuilder.withWaker(ContextBuilder.of(built), other));
		expect(inner.waker).toBe(other);
		expect(Context.localWaker(inner)).toBe(local);
		expect(Context.ext(inner, data(0, "unit"))).toBe(count);
	});

	it("write a builder as Rust derives it, the data an `Any` that writes nothing", () => {
		const waker = Waker.noop();
		const named = written((formatter) => Waker.Debug.fmt(waker, formatter));
		const local = written((formatter) => LocalWaker.Debug.fmt(waker, formatter));
		const markers = "_marker: PhantomData<fn(&()) -> &()>, _marker2: PhantomData<*mut ()>";
		expect(written((formatter) => ContextBuilder.Debug.fmt(ContextBuilder.fromWaker(waker), formatter))).toBe(
			`ContextBuilder { waker: ${named}, local_waker: ${local}, ext: None(()), ${markers} }`,
		);
		const withData = ContextBuilder.withExt(ContextBuilder.fromWaker(waker), data(5, "u32"));
		expect(written((formatter) => ContextBuilder.Debug.fmt(withData, formatter))).toContain("ext: Some(Any { .. }),");
		const pretty = written((formatter) => ContextBuilder.Debug.fmt(withData, formatter), true);
		expect(pretty).toContain("    ext: Some(\n        Any { .. },\n    ),\n");
		expect(pretty).toContain("    _marker2: PhantomData<*mut ()>,\n}");
	});
});
