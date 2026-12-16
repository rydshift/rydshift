import { describe, expect, it } from "vitest";
import { Context, RawWaker, type RawWakerType, RawWakerVTable, Rc, type Wake, Waker } from "../src/index.ts";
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

	it("wake what an `Arc` shares, and drop it with the last of them", () => {
		const events: string[] = [];
		interface Task {
			readonly name: string;
		}
		const task: Task = { name: "task" };
		const record: Wake<Task> = {
			wake: (waker) => {
				events.push(`${waker.value.name} woken of ${Rc.strongCount(waker)}`);
				if (Rc.drop(waker)) events.push("dropped by its wake");
			},
		};
		const shared = Rc.new(task);
		const waker = Waker.ofShared(record, Rc.clone(shared), (value) => events.push(`${value.name} dropped`));
		const again = Waker.ofShared(record, Rc.clone(shared), (value) => events.push(`${value.name} dropped`));
		expect(Waker.willWake(waker, again)).toBe(true);
		const clone = Waker.Clone.clone(waker);
		expect(Waker.willWake(waker, clone)).toBe(false);
		expect(Waker.willWake(clone, Waker.Clone.clone(clone))).toBe(true);
		expect(Rc.strongCount(shared)).toBe(5);
		// The trait's `wake_by_ref` wakes a clone.
		Waker.wake(waker);
		Waker.wakeOwned(waker);
		expect(events).toEqual(["task woken of 6", "task woken of 5"]);
	});

	it("give a local waker's clone the table of the waker it is cloned of, as an `Rc`'s is", () => {
		const record: Wake<string> = { wake: (waker) => void Rc.drop(waker) };
		const shared = Rc.new("local");
		const waker = Waker.ofLocalShared(record, Rc.clone(shared));
		const clone = Waker.Clone.clone(waker);
		expect(Waker.willWake(waker, clone)).toBe(true);
		expect(Waker.willWake(Waker.ofShared(record, Rc.clone(shared)), clone)).toBe(false);
		expect(Rc.strongCount(shared)).toBe(4);
	});

	it("call a program's own table", () => {
		const events: string[] = [];
		const table = RawWakerVTable.ofStatic(
			(data): RawWakerType => {
				events.push("clone");
				return RawWaker.of(data, table);
			},
			() => events.push("wake"),
			() => events.push("wake_by_ref"),
			() => events.push("drop"),
		);
		const waker = Waker.ofRaw(RawWaker.of(null, table));
		const clone = Waker.Clone.clone(waker);
		expect(Waker.willWake(waker, clone)).toBe(true);
		Waker.wake(waker);
		Waker.wakeOwned(clone);
		Waker.drop(waker);
		expect(events).toEqual(["clone", "wake_by_ref", "wake", "drop"]);
		expect(RawWakerVTable.PartialEq.eq(Waker.vtable(waker), table)).toBe(true);
		expect(written((formatter) => RawWaker.Debug.fmt(RawWaker.of(null, table), formatter))).toContain(
			"RawWaker { data: 0x0, vtable: RawWakerVTable { clone: 0x",
		);
	});

	it("find one table for a constant evaluated twice", () => {
		const clone = (data: unknown): RawWakerType => RawWaker.of(data, RawWakerVTable.promoted(clone, ignored, ignored, ignored));
		const ignored = (): void => undefined;
		const made = () => RawWakerVTable.promoted(clone, ignored, ignored, ignored);
		expect(made()).toBe(made());
	});
});
