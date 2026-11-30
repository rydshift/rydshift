import { describe, expect, it } from "vitest";
import { Formatter, toString as toStringFormatter, writeStrFormatter } from "../src/fmt/fmt.ts";
import { continued, continueUnwinding, panic, panicking, RustPanic, unwinding, withCleanup } from "../src/lang/panic.ts";
import type { Debug, Display } from "../src/lang/traits.ts";
import type { ResultType } from "../src/result/index.ts";
import { dropEach } from "../src/vec/element.ts";
import {
	DebugMutex,
	DebugPoisonError,
	DebugRwLock,
	DebugTryLockError,
	DisplayPoisonError,
	DisplayTryLockError,
	dropMutexGuard,
	dropRwLockReadGuard,
	dropRwLockWriteGuard,
	getMut,
	getMutRef,
	intoInner,
	intoInnerPoisonError,
	lock,
	type Mutex,
	newMutex,
	newRwLock,
	read,
	type RwLock,
	tryLock,
	write,
} from "../src/sync/sync.ts";

const numberDebug: Debug<number> = {
	fmt: (value, formatter) => writeStrFormatter(formatter, String(value)),
};

const listDebug: Debug<number[]> = {
	fmt: (values, formatter) => writeStrFormatter(formatter, `[${values.join(", ")}]`),
};

const panickingDebug: Debug<number> = { fmt: () => panic("fmt") };

function rendered<T>(value: T, record: Debug<T> | Display<T>): string {
	const formatter = new Formatter();
	record.fmt(value, formatter);
	return toStringFormatter(formatter);
}

function okValue<T, E>(result: ResultType<T, E>): T {
	if (!result.ok) throw new Error("expected Ok");
	return result.value;
}

function errValue<T, E>(result: ResultType<T, E>): E {
	if (result.ok) throw new Error("expected Err");
	return result.error;
}

/** Runs `cleanup` as the destructors of a scope a panic unwinds through. */
function unwindingThrough(cleanup: () => void): void {
	expect(() => withCleanup(() => panic("boom"), cleanup)).toThrow(new RustPanic("boom"));
}

/** Poisons `mutex`: a guard taken where no panic unwinds, dropped as one does. */
function poisonMutex<T>(mutex: Mutex<T>): void {
	const guard = okValue(lock(mutex));
	unwindingThrough(() => dropMutexGuard(guard));
}

/** Poisons `lockValue`: a write guard taken where no panic unwinds, dropped as one does. */
function poisonRwLock<T>(lockValue: RwLock<T>): void {
	const writer = okValue(write(lockValue));
	unwindingThrough(() => dropRwLockWriteGuard(writer));
}

describe("whether a panic is unwinding", () => {
	it("is so only inside the destructors a panic runs", () => {
		const seen: boolean[] = [];
		seen.push(panicking());
		unwindingThrough(() => seen.push(panicking()));
		seen.push(panicking());
		expect(seen).toEqual([false, true, false]);
	});

	it("is not so while a suspended future is dropped", () => {
		const seen: boolean[] = [];
		unwinding(new Error("a suspended future, dropped"), () => seen.push(panicking()));
		expect(seen).toEqual([false]);
	});

	it("is so for the drops after one that panicked, until the panic goes on", () => {
		const seen: boolean[] = [];
		const drops = [() => panic("first"), () => seen.push(panicking()), () => seen.push(panicking())];
		let failure: unknown;
		for (const drop of drops) {
			try {
				drop();
			} catch (error) {
				failure = continued(failure, error);
			}
		}
		expect(seen).toEqual([true, true]);
		expect(continueUnwinding(failure)).toEqual(new RustPanic("first"));
		expect(panicking()).toBe(false);
	});

	it("is so for the elements dropped after one that panicked", () => {
		const seen: boolean[] = [];
		expect(() =>
			dropEach([1, 2, 3], (value) => {
				if (value === 1) panic("first");
				seen.push(panicking());
			}),
		).toThrow(new RustPanic("first"));
		expect(seen).toEqual([true, true]);
		expect(panicking()).toBe(false);
	});
});

describe("a poisoned Mutex", () => {
	it("is poisoned by a guard dropped as a panic unwinds", () => {
		const mutex = newMutex(4);
		const guard = okValue(lock(mutex));
		const seen: string[] = [];
		unwindingThrough(() => {
			dropMutexGuard(guard);
			seen.push(`drop sees ${panicking()} ${rendered(mutex, DebugMutex(numberDebug))}`);
		});
		expect(seen).toEqual(["drop sees true Mutex { data: 4, poisoned: true, .. }"]);
		expect(rendered(mutex, DebugMutex(numberDebug))).toBe("Mutex { data: 4, poisoned: true, .. }");
	});

	it("is not poisoned by a guard taken while a panic unwinds", () => {
		const mutex = newMutex(1);
		unwindingThrough(() => dropMutexGuard(okValue(lock(mutex))));
		expect(rendered(mutex, DebugMutex(numberDebug))).toBe("Mutex { data: 1, poisoned: false, .. }");
		expect(intoInner(mutex)).toEqual({ ok: true, value: 1 });
	});

	it("is not poisoned by a guard dropped where no panic unwinds", () => {
		const mutex = newMutex(1);
		dropMutexGuard(okValue(lock(mutex)));
		expect(rendered(mutex, DebugMutex(numberDebug))).toBe("Mutex { data: 1, poisoned: false, .. }");
	});

	it("is locked by the guard its error holds, and unlocked when that guard drops", () => {
		const mutex = newMutex(4);
		poisonMutex(mutex);
		const poisoned = errValue(lock(mutex));
		expect(rendered(poisoned, DebugPoisonError)).toBe("PoisonError { .. }");
		expect(rendered(poisoned, DisplayPoisonError)).toBe("poisoned lock: another task failed inside");
		const held = intoInnerPoisonError(poisoned);
		held.v += 1;
		expect(errValue(tryLock(mutex))).toEqual({ tag: "WouldBlock" });
		expect(rendered(mutex, DebugMutex(numberDebug))).toBe('Mutex { data: "<locked>", poisoned: true, .. }');
		dropMutexGuard(held);
		const tried = errValue(tryLock(mutex));
		expect(tried.tag).toBe("Poisoned");
		expect(rendered(tried, DebugTryLockError)).toBe('"Poisoned(..)"');
		expect(rendered(tried, DisplayTryLockError)).toBe("poisoned lock: another task failed inside");
		if (tried.tag === "Poisoned") dropMutexGuard(intoInnerPoisonError(tried[0]));
		expect(rendered(mutex, DebugMutex(numberDebug))).toBe("Mutex { data: 5, poisoned: true, .. }");
	});

	it("gives what it holds in an error", () => {
		const mutex = newMutex(4);
		poisonMutex(mutex);
		expect(errValue(intoInner(mutex)).value).toBe(4);
		const place = errValue(getMutRef(mutex)).value;
		place.v = 9;
		expect(errValue(intoInner(mutex)).value).toBe(9);
		const values = newMutex([1, 2]);
		expect(rendered(values, DebugMutex(listDebug))).toBe("Mutex { data: [1, 2], poisoned: false, .. }");
		expect(okValue(getMut(values))).toEqual([1, 2]);
		poisonMutex(values);
		expect(errValue(getMut(values)).value).toEqual([1, 2]);
		expect(rendered(values, DebugMutex(listDebug))).toBe("Mutex { data: [1, 2], poisoned: true, .. }");
	});

	it("is poisoned by a panic of what it holds as it is formatted", () => {
		const mutex = newMutex(3);
		expect(() => rendered(mutex, DebugMutex(panickingDebug))).toThrow(new RustPanic("fmt"));
		expect(rendered(mutex, DebugMutex(numberDebug))).toBe("Mutex { data: 3, poisoned: true, .. }");
	});

	it("formats a try_lock that would block as std does", () => {
		const mutex = newMutex(0);
		const guard = okValue(lock(mutex));
		const blocked = errValue(tryLock(mutex));
		expect(rendered(blocked, DebugTryLockError)).toBe('"WouldBlock"');
		expect(rendered(blocked, DisplayTryLockError)).toBe("try_lock failed because the operation would block");
		dropMutexGuard(guard);
	});
});

describe("a poisoned RwLock", () => {
	it("is poisoned by a write guard dropped as a panic unwinds, and never by a read guard", () => {
		const lockValue = newRwLock(7);
		const reader = okValue(read(lockValue));
		unwindingThrough(() => dropRwLockReadGuard(reader));
		expect(rendered(lockValue, DebugRwLock(numberDebug))).toBe("RwLock { data: 7, poisoned: false, .. }");
		poisonRwLock(lockValue);
		expect(rendered(lockValue, DebugRwLock(numberDebug))).toBe("RwLock { data: 7, poisoned: true, .. }");
	});

	it("is not poisoned by a write guard taken while a panic unwinds", () => {
		const lockValue = newRwLock(7);
		unwindingThrough(() => dropRwLockWriteGuard(okValue(write(lockValue))));
		expect(rendered(lockValue, DebugRwLock(numberDebug))).toBe("RwLock { data: 7, poisoned: false, .. }");
	});

	it("gives its guards in errors, which give the lock back when they drop", () => {
		const lockValue = newRwLock(7);
		poisonRwLock(lockValue);
		const writer = intoInnerPoisonError(errValue(write(lockValue)));
		writer.v = 8;
		expect(rendered(lockValue, DebugRwLock(numberDebug))).toBe("RwLock { data: <locked>, poisoned: true, .. }");
		dropRwLockWriteGuard(writer);
		dropRwLockReadGuard(intoInnerPoisonError(errValue(read(lockValue))));
		dropRwLockWriteGuard(intoInnerPoisonError(errValue(write(lockValue))));
		expect(rendered(lockValue, DebugRwLock(numberDebug))).toBe("RwLock { data: 8, poisoned: true, .. }");
	});

	it("is not poisoned by a panic of what it holds as it is formatted", () => {
		const lockValue = newRwLock(3);
		expect(() => rendered(lockValue, DebugRwLock(panickingDebug))).toThrow(new RustPanic("fmt"));
		expect(rendered(lockValue, DebugRwLock(numberDebug))).toBe("RwLock { data: 3, poisoned: false, .. }");
		dropRwLockWriteGuard(okValue(write(lockValue)));
	});
});
