// Detection of a member of a dictionary an operation reads, or a value of an enumeration it
// takes. The platform converts every argument before an operation runs, and reads a dictionary's
// members in order, inherited ones first and each dictionary's by name: a probe hands objects
// that report what is read and stop the call at whatever is read after the probed place, so the
// operation never runs.
import { raised } from "./boundary.ts";

/** What a probe calls. */
export type ProbedCall =
	| { readonly kind: "constructor"; readonly interface: string }
	| { readonly kind: "static"; readonly interface: string; readonly member: string }
	| { readonly kind: "method"; readonly member: string };

/** A dictionary on the probe's route: the member it goes on through, and every member read before it with what it holds. */
export type ProbeLevel = { readonly member: string; readonly before: readonly (readonly [string, unknown])[] };

/**
 * A call of `call`: `leading` arguments, then the probed one, down `route` to the member probed
 * or, with `value`, to the enumeration's value it is given (the argument itself, with no route),
 * then `trailing` arguments that each stop the call when converted.
 */
export type ArgumentProbe = {
	readonly call: ProbedCall;
	readonly leading: readonly unknown[];
	readonly route: readonly ProbeLevel[];
	readonly value: string | undefined;
	readonly trailing: number;
};

/**
 * Whether `target` has a feature every probe finds: the scope for a constructor or a static
 * operation, the object for a method.
 */
export function detectArguments(target: object, probes: readonly ArgumentProbe[]): boolean {
	return probes.every((probe) => probed(target, probe));
}

/** The function the probe calls and the `this` it calls it with, where `target` has it. */
function callee(target: object, call: ProbedCall): { readonly run: Function; readonly self: unknown } | undefined {
	const owner: unknown = call.kind === "method" ? target : Reflect.get(target, call.interface);
	if (typeof owner !== "object" && typeof owner !== "function") return undefined;
	if (owner === null) return undefined;
	const run: unknown = call.kind === "constructor" ? owner : Reflect.get(owner, call.member);
	return typeof run === "function" ? { run, self: owner } : undefined;
}

/** Whether `target`'s operation reads the probed member, or takes the probed value there. */
function probed(target: object, { call, leading, route, value, trailing }: ArgumentProbe): boolean {
	const operation = callee(target, call);
	if (operation === undefined) return false;
	const stop = new Error("the probe stops the call");
	let reached = route.length === 0;
	let passed = false;
	/** Stops the call at a read after the probed place. */
	const stopping = (): never => {
		if (reached) passed = true;
		throw stop;
	};
	const level = (index: number): object => {
		const current = route[index];
		const before = new Map(current?.before ?? []);
		return new Proxy(
			{},
			{
				get(_target, key) {
					if (current === undefined || typeof key !== "string") return stopping();
					if (key === current.member) {
						if (index + 1 < route.length) return level(index + 1);
						reached = true;
						if (value === undefined) throw stop;
						return value;
					}
					if (before.has(key)) return before.get(key);
					return stopping();
				},
			},
		);
	};
	const stopper = new Proxy({}, { get: stopping });
	const argument = route.length === 0 ? value : level(0);
	const handed = [...leading, argument, ...Array.from({ length: trailing }, () => stopper)];
	// What stops the call is the probe's own: an enumeration that rejects the value throws a
	// `TypeError`. Anything else is the platform doing what its specification says it does not.
	const expected = (thrown: unknown) => thrown === stop || thrown instanceof TypeError;
	try {
		const result: unknown = call.kind === "constructor" ? Reflect.construct(operation.run, handed) : Reflect.apply(operation.run, operation.self, handed);
		// An operation that gives a promise rejects it with what stopped it.
		if (result instanceof Promise) {
			result.then(undefined, (reason: unknown) => {
				if (!expected(reason)) throw raised(reason);
			});
		}
	} catch (thrown) {
		if (!expected(thrown)) throw raised(thrown);
	}
	return value === undefined ? reached : passed;
}
