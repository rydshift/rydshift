import { describe, expect, it, vi } from "vitest";
import { Formatter, type FormatSpec, toString as toStringFormatter } from "../src/fmt/fmt.ts";
import { finish as finishHasher, writeUsize as writeUsizeHasher } from "../src/hash/hash.ts";
import { DefaultHasher } from "../src/hash/sip.ts";
import type { Dyn } from "../src/lang/dyn.ts";
import { Location } from "../src/lang/location.ts";
import { reportPanics } from "../src/lang/panic.ts";
import {
	address,
	addressNumber,
	asRef,
	dereferenced,
	dereferencedSized,
	dynAddrEq,
	dynAddress,
	dynData,
	counted,
	dynEq,
	dynFromRaw,
	dynIntoRaw,
	eq,
	fixed,
	fromRaw,
	intoRaw,
	placed,
	referenced,
} from "../src/ptr/ptr.ts";
import {
	DynHash,
	DynOrd,
	DynPointer,
	ThinHash,
	ThinOrd,
	ThinPointer,
} from "../src/ptr/pointer-traits.ts";
import { rc } from "../src/lang/unsized.ts";
import { clone, newRc, ptrEq, strongCountRc } from "../src/rc/rc.ts";
import { Handle, WideHandle } from "../src/island/handle.ts";
import { written } from "./island-probe.ts";

const plain: FormatSpec = new Formatter().spec;

function render<T>(value: T, record: { fmt(value: T, formatter: Formatter): unknown }, changes: Partial<FormatSpec> = {}): string {
	const formatter = new Formatter({ ...plain, ...changes });
	record.fmt(value, formatter);
	return toStringFormatter(formatter);
}

function object(data: object, vtable: object): Dyn<unknown> {
	return { data, vtable };
}

describe("raw pointers", () => {
	it("gives an object one address for its life, and null the address 0", () => {
		const point = { x: 1 };
		expect(address(point)).toBe(address(point));
		expect(address(point)).not.toBe(address({ x: 1 }));
		expect(address(point)).toBeGreaterThan(0n);
		expect(address(null)).toBe(0n);
		expect(addressNumber(null)).toBe(0);
		expect(eq(point, point)).toBe(true);
		expect(eq(point, { x: 1 })).toBe(false);
	});

	it("refuses the address of a value held by value", () => {
		expect(() => address(5)).toThrow("rydshift: the address of a value held by value, which has none");
	});

	it("compares a pointer to a trait object by its data, then its vtable", () => {
		const data = { x: 1 };
		const vtable = {};
		const same = object(data, vtable);
		const other = object(data, {});
		expect(dynAddress(same)).toBe(address(data));
		expect(dynAddress(null)).toBe(0n);
		expect(dynEq(same, object(data, vtable))).toBe(true);
		expect(dynEq(same, other)).toBe(false);
		expect(dynAddrEq(same, other)).toBe(true);
		expect(DynOrd().cmp(same, object(data, vtable))).toBe("Equal");
		expect(dynData(same)).toBe(data);
		expect(dynData(null)).toBe(null);
	});

	it("orders thin pointers by address", () => {
		const first = {};
		const second = {};
		expect(ThinOrd().cmp(first, first)).toBe("Equal");
		expect(ThinOrd().cmp(first, second)).toBe(address(first) < address(second) ? "Less" : "Greater");
		expect(ThinOrd().cmp(null, first)).toBe("Less");
	});

	it("hashes a thin pointer as its address, and one to a trait object as its data's and vtable's", () => {
		const data = {};
		const vtable = {};
		const thin = new DefaultHasher();
		ThinHash().hash(data, thin);
		const expectedThin = new DefaultHasher();
		writeUsizeHasher(expectedThin, address(data));
		expect(finishHasher(thin)).toBe(finishHasher(expectedThin));
		const fat = new DefaultHasher();
		DynHash().hash(object(data, vtable), fat);
		const expectedFat = new DefaultHasher();
		writeUsizeHasher(expectedFat, address(data));
		writeUsizeHasher(expectedFat, address(vtable));
		expect(finishHasher(fat)).toBe(finishHasher(expectedFat));
	});

	it("gives a value an island keeps the island's address, and compares a wide one by its metadata too", () => {
		expect(address(new Handle(0x40n))).toBe(0x40n);
		expect(eq(new Handle(0x40n), new Handle(0x40n))).toBe(true);
		expect(eq(new Handle(0x40n), new Handle(0x48n))).toBe(false);
		expect(eq(new WideHandle(0x40n, 3n), new WideHandle(0x40n, 3n))).toBe(true);
		expect(eq(new WideHandle(0x40n, 3n), new WideHandle(0x40n, 4n))).toBe(false);
		expect(ThinOrd().cmp(new WideHandle(0x40n, 3n), new WideHandle(0x40n, 4n))).toBe("Less");
		expect(ThinOrd().cmp(new Handle(0x48n), new Handle(0x40n))).toBe("Greater");
		const wide = new DefaultHasher();
		ThinHash().hash(new WideHandle(0x40n, 3n), wide);
		const expectedWide = new DefaultHasher();
		writeUsizeHasher(expectedWide, 0x40n);
		writeUsizeHasher(expectedWide, 3n);
		expect(finishHasher(wide)).toBe(finishHasher(expectedWide));
		const thin = new DefaultHasher();
		ThinHash().hash(new Handle(0x40n), thin);
		const expectedThin = new DefaultHasher();
		writeUsizeHasher(expectedThin, 0x40n);
		expect(finishHasher(thin)).toBe(finishHasher(expectedThin));
		expect(render(new Handle(0x40n), ThinPointer())).toBe("0x40");
	});

	it("writes an address as `{:p}` and `{:#p}` do", () => {
		expect(render(null, ThinPointer())).toBe("0x0");
		expect(render(null, ThinPointer(), { alternate: true })).toBe("0x0000000000000000");
		expect(render(null, DynPointer())).toBe("Pointer { addr: 0x0, metadata: DynMetadata(0x0) }");
		const point = {};
		expect(render(point, ThinPointer())).toBe(`0x${address(point).toString(16)}`);
	});

	it("gives a reference unless null, and the value of a shared pointer", () => {
		const point = { x: 3 };
		expect(asRef(point)).toBe(point);
		expect(asRef(null)).toBe(null);
		const shared = newRc(point);
		expect(intoRaw(shared)).toBe(point);
	});

	it("gives the object of a shared trait object as a pointer to it", () => {
		const point = { x: 3 };
		const vtable = {};
		const raw = dynIntoRaw(rc(newRc(point), (held) => ({ data: held.value, vtable })));
		expect(raw.data).toBe(point);
		expect(raw.vtable).toBe(vtable);
	});

	it("takes back the reference a pointer was given of, its count as it was", () => {
		const shared = newRc({ x: 3 });
		const back = fromRaw(intoRaw(clone(shared)));
		expect(back.allocation).toBe(shared.allocation);
		expect(strongCountRc(shared)).toBe(2);
		const number = newRc(7);
		const place = counted(number);
		expect(fromRaw(placed(fixed(number.value), place)).allocation).toBe(number.allocation);
		const vtable = {};
		const object = dynFromRaw(dynIntoRaw(rc(shared, (held) => ({ data: held.value, vtable }))));
		expect(ptrEq(object, rc(shared, (held) => ({ data: held.value, vtable })))).toBe(true);
		expect(object.value.vtable).toBe(vtable);
	});

	it("refuses to take back a pointer no reference was given for", () => {
		expect(() => fromRaw({ x: 3 })).toThrow("`from_raw` of a pointer `into_raw` gave none of");
		expect(() => fromRaw(null)).toThrow("`from_raw` of a null pointer");
	});

	it("reads through a pointer that is not null", () => {
		const point = { x: 3 };
		const at = new Location("src/main.rs", 4, 9);
		expect(referenced(point, at)).toBe(point);
		expect(dereferenced(point, at)).toBe(point);
		expect(dereferencedSized(point, { size: 8 }, at)).toBe(point);
		expect(dereferencedSized(null, { size: 0 }, at)).toBe(null);
	});

	it("aborts on a null pointer read or made a reference, as Rust's checks of undefined behavior do", () => {
		reportPanics();
		const at = new Location("src/main.rs", 4, 9);
		const report = (message: string) =>
			`\nthread 'main' panicked at src/main.rs:4:9:\n${message}\nthread caused non-unwinding panic. aborting.\n`;
		const cases: [() => unknown, string][] = [
			[() => dereferenced(null, at), "null pointer dereference occurred"],
			[() => dereferencedSized(null, { size: 4n }, at), "null pointer dereference occurred"],
			[() => referenced(null, at), "null reference produced"],
		];
		for (const [run, message] of cases) {
			const aborted = vi.spyOn(process, "abort").mockImplementation(() => {
				throw new Error("the process aborted");
			});
			try {
				const streams = written(() => {
					expect(run).toThrow("the process aborted");
				});
				expect(streams).toStrictEqual({ output: "", errors: report(message) });
			} finally {
				aborted.mockRestore();
			}
		}
	});
});
