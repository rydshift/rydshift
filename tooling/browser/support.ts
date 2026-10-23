// Which engines ship each interface and member, from browser-compat-data: Baseline widely
// available is plain, what some engine ships is behind a feature's token, what none ships is not
// generated. Baseline is reckoned against the data's own timestamp, so the same data always
// gives the same answer.
import compatData from "npm:@mdn/browser-compat-data@8.1.5" with { type: "json" };
import { computeBaseline } from "npm:compute-baseline@0.5.0";
import type { Compat } from "npm:compute-baseline@0.5.0/browser-compat-data";

/** The engine each of the core browsers is. */
const ENGINES: ReadonlyMap<string, string> = new Map([
	["chrome", "Blink"],
	["chrome_android", "Blink"],
	["edge", "Blink"],
	["firefox", "Gecko"],
	["firefox_android", "Gecko"],
	["safari", "WebKit"],
	["safari_ios", "WebKit"],
]);

export type Support = {
	/** The browser-compat-data key. */
	readonly key: string;
	/** Baseline widely available: in every core browser for 30 months. */
	readonly widely: boolean;
	/** The engines that ship it. */
	readonly engines: readonly string[];
	/** The version of each core browser it shipped in, which two supports compare by. */
	readonly versions: string;
	/** The release each core browser shipped it in, by the browser's id: its place among the browser's releases. */
	readonly since: ReadonlyMap<string, number>;
};

/** The entry of browser-compat-data at `key`, which may have one. */
function entryAt(key: string): object | null {
	let current: unknown = compatData;
	for (const segment of key.split(".")) {
		if (typeof current !== "object" || current === null || !(segment in current)) return null;
		current = Reflect.get(current, segment);
	}
	return typeof current === "object" && current !== null ? current : null;
}

/** Whether browser-compat-data has an entry for `key`. */
function hasEntry(key: string): boolean {
	const entry = entryAt(key);
	return entry !== null && "__compat" in entry;
}

export class SupportTable {
	private readonly cache = new Map<string, Support | null>();

	constructor(private readonly compat: Compat) {}

	/** The support of `key`, its ancestors' limits included, or `null` without an entry. */
	of(key: string): Support | null {
		const known = this.cache.get(key);
		if (known !== undefined) return known;
		const support = hasEntry(key) ? this.computed(key) : null;
		this.cache.set(key, support);
		return support;
	}

	private computed(key: string): Support {
		const details = computeBaseline({ compatKeys: [key], checkAncestors: true }, this.compat);
		const engines = new Set<string>();
		const versions: string[] = [];
		const since = new Map<string, number>();
		for (const [browser, initial] of details.support) {
			const engine = ENGINES.get(browser.id);
			if (initial === undefined || engine === undefined) continue;
			engines.add(engine);
			versions.push(`${browser.id}:${initial.text}`);
			since.set(browser.id, initial.release.releaseIndex);
		}
		return { key, widely: details.baseline === "high", engines: [...engines].sort(), versions: versions.sort().join(","), since };
	}

	/** The keys of the subfeatures under `key`. */
	children(key: string): string[] {
		const entry = entryAt(key);
		return entry === null ? [] : Object.keys(entry).filter((name) => name !== "__compat").map((name) => `${key}.${name}`);
	}

	/** The first key of `keys` browser-compat-data has. */
	first(keys: readonly string[]): Support | null {
		for (const key of keys) {
			const support = this.of(key);
			if (support !== null) return support;
		}
		return null;
	}
}

/** The mixins of event handlers, whose handlers browser-compat-data files under the events. */
const HANDLER_MIXINS: ReadonlyMap<string, string> = new Map([
	["GlobalEventHandlers", "Element"],
	["WindowEventHandlers", "Window"],
	["DocumentAndElementEventHandlers", "Element"],
]);

/** Where an interface's member is, for the keys browser-compat-data may file it under. */
export type MemberPlace = {
	readonly interfaceName: string;
	readonly member: string;
	readonly isStatic: boolean;
	/** The interface is a global scope, whose mixins' members are filed under their own name. */
	readonly globalScope: boolean;
	/** The interfaces it inherits from, nearest first. */
	readonly ancestors: readonly string[];
	/** The interface or mixin that declares it. */
	readonly owner: string;
	/** It is an event handler attribute, `onclick`, which is filed under its event. */
	readonly handler: boolean;
};

/** The keys browser-compat-data may file an interface's member under, most specific first. */
export function memberKeys(place: MemberPlace): string[] {
	const keys = [`api.${place.interfaceName}.${place.member}`];
	if (place.isStatic) keys.unshift(`api.${place.interfaceName}.${place.member}_static`);
	if (place.handler && place.member.startsWith("on")) {
		const event = `${place.member.slice(2)}_event`;
		for (const holder of [place.interfaceName, ...place.ancestors]) keys.push(`api.${holder}.${event}`);
		const filed = HANDLER_MIXINS.get(place.owner);
		if (filed !== undefined) keys.push(`api.${filed}.${event}`);
	}
	if (place.globalScope) keys.push(`api.${place.member}`);
	// A member an interface declares again is filed under the interface that first does.
	if (!place.isStatic) for (const ancestor of place.ancestors) keys.push(`api.${ancestor}.${place.member}`);
	return keys;
}
