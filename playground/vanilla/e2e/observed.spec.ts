/**
 * What the bindings generator was told the engines do where neither the specifications nor
 * browser-compat-data say (`tooling/browser/observed.ts`), checked in each engine.
 */
import { expect, test } from "@playwright/test";
import { type Engine, OMITTED_FIELDS } from "../../../tooling/browser/observed.ts";

const ENGINES: ReadonlyMap<string, Engine> = new Map([
	["chromium", "Blink"],
	["firefox", "Gecko"],
	["webkit", "WebKit"],
]);

/** Whether the engine gives the dictionary's member, by a call that gives the dictionary. */
const PROBES: ReadonlyMap<string, () => Promise<boolean>> = new Map([
	[
		"MediaCapabilitiesDecodingInfo.configuration",
		async () => {
			const video = { contentType: 'video/webm; codecs="vp8"', width: 640, height: 480, bitrate: 10000, framerate: 30 };
			return "configuration" in (await navigator.mediaCapabilities.decodingInfo({ type: "file", video }));
		},
	],
	[
		"MediaCapabilitiesEncodingInfo.configuration",
		async () => {
			// Each engine takes only some of the types of encoding: the first it takes answers.
			const kinds: [MediaEncodingType, string][] = [
				["webrtc", "video/VP8"],
				["record", 'video/webm; codecs="vp8"'],
			];
			for (const [type, contentType] of kinds) {
				try {
					const info = await navigator.mediaCapabilities.encodingInfo({ type, video: { contentType, width: 640, height: 480, bitrate: 10000, framerate: 30 } });
					return "configuration" in info;
				} catch (error) {
					if (!(error instanceof TypeError)) throw error;
				}
			}
			throw new Error("the engine takes no type of encoding the probe knows");
		},
	],
]);

test("a member an engine is said to leave out is left out there, and given elsewhere", async ({ page, browserName }) => {
	const engine = ENGINES.get(browserName);
	if (engine === undefined) throw new Error(`no engine is known for ${browserName}`);
	expect([...PROBES.keys()].sort()).toEqual([...OMITTED_FIELDS.keys()].sort());
	await page.goto("/");
	for (const [member, probe] of PROBES) {
		const omittedBy = OMITTED_FIELDS.get(member) ?? [];
		expect(await page.evaluate(probe), member).toBe(!omittedBy.includes(engine));
	}
});
