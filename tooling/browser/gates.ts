// What only some engines take of an operation's arguments: a member of a dictionary, or a value
// of an enumeration, which browser-compat-data files under the operation. Each is found in the
// arguments, and given the probe that detects it: the operation called with values that stop it
// before it runs, which needs something read after the place to stop at.
import type { Argument, IdlType } from "./idl.ts";
import type { Model } from "./model.ts";
import { codeUnitOrder } from "../bindings/order.ts";

/** A dictionary on the way to a place: the member gone through, and the dictionary declaring it. */
export type Step = { readonly member: string; readonly dictionary: string; readonly owner: string };

/** A member or a value only some engines take, where an operation's arguments hold it. */
export type Place = {
	/** The browser-compat-data key. */
	readonly key: string;
	readonly argument: number;
	readonly route: readonly Step[];
	/** The enumeration's value, for a value. */
	readonly value: { readonly enumeration: string; readonly value: string } | null;
};

/** The name a place is gated by: the dictionary member's, or the enumeration value's. */
export function placeName(place: Place): string {
	if (place.value !== null) return `${place.value.enumeration}.${place.value.value}`;
	const last = place.route.at(-1);
	return last === undefined ? "" : `${last.owner}.${last.member}`;
}

/** What a probe calls, as the compiler reads it. */
export type ProbedCall = { readonly Constructor: { readonly interface: string } } | { readonly Static: { readonly interface: string; readonly member: string } } | { readonly Method: { readonly member: string } };

/** A value a probe hands, as the compiler reads it. */
export type ProbeValue = "Undefined" | "Null" | "False" | "Zero" | "Sequence" | "Function" | { readonly Text: string } | { readonly Object: readonly (readonly [string, ProbeValue])[] };

/** A probe, as the compiler reads it from `detect_argument`. */
export type Probe = {
	readonly call: ProbedCall;
	readonly leading: readonly ProbeValue[];
	readonly route: readonly { readonly member: string; readonly before: readonly (readonly [string, ProbeValue])[] }[];
	readonly value: string | null;
	readonly trailing: number;
};

/** How deep a made dictionary goes: the platform's dictionaries hold few others. */
const DEPTH = 4;

export class Gates {
	constructor(private readonly model: Model) {}

	/** `type` with its typedefs seen through. */
	private resolved(type: IdlType): IdlType {
		const typedef = type.name === null ? undefined : this.model.typedefs.get(type.name);
		return typedef === undefined ? type : this.resolved({ ...typedef, nullable: typedef.nullable || type.nullable });
	}

	/** What `type` may be: its union's members, each with its typedefs seen through. */
	private alternatives(type: IdlType): IdlType[] {
		const plain = this.resolved(type);
		return plain.union ? plain.parts.flatMap((part) => this.alternatives(part)) : [plain];
	}

	/** A dictionary's members in the order the platform reads them: inherited first, each by name. */
	readOrder(name: string): { readonly field: { readonly name: string; readonly type: IdlType; readonly required: boolean }; readonly owner: string }[] {
		const chain: string[] = [];
		for (let current: string | null = name; current !== null; current = this.model.dictionaries.get(current)?.inherits ?? null) chain.unshift(current);
		return chain.flatMap((owner) =>
			[...(this.model.dictionaries.get(owner)?.fields ?? [])].sort((left, right) => codeUnitOrder(left.name, right.name)).map((field) => ({ field, owner })),
		);
	}

	/** The places `segment` names in an argument of `type` at `route`. */
	private within(type: IdlType, segment: string, argument: number, route: readonly Step[], key: string): Place[] {
		const found: Place[] = [];
		for (const part of this.alternatives(type)) {
			const name = part.name ?? "";
			if (this.model.dictionaries.has(name)) {
				for (const { field, owner } of this.readOrder(name)) {
					if (field.name === segment || `${field.name}_parameter` === segment) found.push({ key, argument, route: [...route, { member: field.name, dictionary: name, owner }], value: null });
				}
			}
			for (const value of this.model.enums.get(name)?.values ?? []) {
				if ([value, `${value}_option`, `${value}_value`].includes(segment)) found.push({ key, argument, route, value: { enumeration: name, value } });
			}
		}
		return found;
	}

	/** The type at the end of `route` in `taken`'s argument. */
	private typeAt(taken: readonly Argument[], argument: number, route: readonly Step[]): IdlType | undefined {
		return route.reduce<IdlType | undefined>((type, step) => (type === undefined ? undefined : this.readOrder(step.dictionary).find((entry) => entry.field.name === step.member)?.field.type), taken[argument]?.type);
	}

	/**
	 * The places of an operation taking `taken` that browser-compat-data files under `key`, by
	 * `children`: an argument (`options_parameter`), a member folded into one
	 * (`options_mode_parameter`), or a member or a value named where it is.
	 */
	places(taken: readonly Argument[], key: string, children: (key: string) => readonly string[]): Place[] {
		const found: Place[] = [];
		const walk = (parent: string, context: { argument: number; route: readonly Step[] } | null) => {
			for (const child of children(parent)) {
				const segment = child.slice(parent.length + 1);
				const whole = taken.findIndex((argument) => segment === `${argument.name}_parameter`);
				if (context === null && whole >= 0) {
					walk(child, { argument: whole, route: [] });
					continue;
				}
				const folded = context === null ? taken.findIndex((argument) => segment.startsWith(`${argument.name}_`) && segment.endsWith("_parameter")) : -1;
				const foldedArgument = taken[folded];
				let candidates: Place[];
				if (foldedArgument !== undefined) {
					candidates = this.within(foldedArgument.type, segment.slice(foldedArgument.name.length + 1, -"_parameter".length), folded, [], child);
				} else if (context !== null) {
					const type = this.typeAt(taken, context.argument, context.route);
					candidates = type === undefined ? [] : this.within(type, segment, context.argument, context.route, child);
				} else {
					candidates = taken.flatMap((argument, index) => this.within(argument.type, segment, index, [], child));
				}
				// What names one place is a member or a value; anything else is a behaviour.
				const [only, ...more] = candidates;
				if (only === undefined || more.length > 0) continue;
				found.push(only);
				if (only.value === null) walk(child, { argument: only.argument, route: only.route });
			}
		};
		walk(key, null);
		return found;
	}

	/** A value of `type` every engine converts without running anything, if one can be made. */
	made(type: IdlType, depth = 0): ProbeValue | null {
		if (type.nullable) return "Null";
		for (const part of this.alternatives(type)) {
			if (part.nullable) return "Null";
			if (part.generic === "sequence" || part.generic === "FrozenArray") return "Sequence";
			if (part.generic === "record") return { Object: [] };
			if (part.generic !== "") continue;
			const name = part.name ?? "";
			if (["DOMString", "USVString", "ByteString", "CSSOMString"].includes(name)) return { Text: "" };
			if (name === "boolean") return "False";
			if (name === "any" || name === "undefined") return "Undefined";
			if (name === "object") return { Object: [] };
			if (/^(unsigned )?(long long|long|short)$|^(unrestricted )?(double|float)$|^(byte|octet)$/.test(name)) return "Zero";
			const values = this.model.enums.get(name)?.values;
			if (values !== undefined && values[0] !== undefined) return { Text: values[0] };
			if (this.model.callbacks.has(name) || this.model.interfaces.get(name)?.kind === "callback interface") return "Function";
			if (this.model.dictionaries.has(name) && depth < DEPTH) {
				const members: (readonly [string, ProbeValue])[] = [];
				let complete = true;
				for (const { field } of this.readOrder(name)) {
					if (!field.required) continue;
					const value = this.made(field.type, depth + 1);
					if (value === null) complete = false;
					else members.push([field.name, value]);
				}
				if (complete) return { Object: members };
			}
		}
		return null;
	}

	/** Whether converting an object of the probe's to `type` reads it, which stops the call. */
	private readsWhat(type: IdlType): boolean {
		const parts = this.alternatives(type);
		const reading = (part: IdlType) => part.generic !== "" || ["DOMString", "USVString", "ByteString", "CSSOMString"].includes(part.name ?? "") || /long|short|byte|octet|double|float/.test(part.name ?? "") || this.model.enums.has(part.name ?? "") || this.model.dictionaries.has(part.name ?? "");
		// An alternative that takes any object takes the probe's without reading it.
		return parts.some(reading) && !parts.some((part) => part.name === "any" || part.name === "object");
	}

	/** Whether converting an object of the probe's to `type` throws or reads it: no operation runs past it. */
	private haltsAt(type: IdlType): boolean {
		return this.alternatives(type).every((part) => part.name !== "boolean" && part.name !== "any");
	}

	/**
	 * The probe of `place` in a call of `call` taking `taken`, or `null` where none is safe: what
	 * is read before the place cannot be made, or nothing after it stops the call. A member read
	 * after it is a stop wherever it is not itself only some engines' (`gated`).
	 */
	probe(call: ProbedCall, taken: readonly Argument[], place: Place, gated: ReadonlySet<string>): Probe | null {
		const leading: ProbeValue[] = [];
		for (const argument of taken.slice(0, place.argument)) {
			const value = argument.optional ? "Undefined" : this.made(argument.type);
			if (value === null) return null;
			leading.push(value);
		}
		let laterMember = false;
		const route: { member: string; before: (readonly [string, ProbeValue])[] }[] = [];
		for (const step of place.route) {
			const order = this.readOrder(step.dictionary);
			const index = order.findIndex((entry) => entry.field.name === step.member);
			const before: (readonly [string, ProbeValue])[] = [];
			for (const { field } of order.slice(0, index)) {
				const value = field.required ? this.made(field.type) : "Undefined";
				if (value === null) return null;
				before.push([field.name, value]);
			}
			if (order.slice(index + 1).some(({ field, owner }) => !gated.has(`${owner}.${field.name}`))) laterMember = true;
			route.push({ member: step.member, before });
		}
		const later = taken.slice(place.argument + 1);
		// A value is taken where the call goes on past it to something the probe reads; a member
		// is known where it is read, and the call stops at anything after it that throws.
		const firstHalting = later.find((argument) => this.haltsAt(argument.type));
		const stops = laterMember || (place.value !== null ? firstHalting !== undefined && this.readsWhat(firstHalting.type) : firstHalting !== undefined);
		if (!stops) return null;
		return { call, leading, route, value: place.value?.value ?? null, trailing: later.length };
	}
}
