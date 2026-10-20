// What the engines were seen to do where neither the specifications nor browser-compat-data say.
// The vanilla playground's `e2e/observed.spec.ts` checks every entry in each engine Playwright ships.

/** The engines, by the names browser-compat-data's browsers map to. */
export type Engine = "Blink" | "Gecko" | "WebKit";

/**
 * Members a dictionary the platform gives requires, and the engines that leave them out: they are
 * optional, as what every engine gives.
 */
export const OMITTED_FIELDS: ReadonlyMap<string, readonly Engine[]> = new Map([
	["MediaCapabilitiesDecodingInfo.configuration", ["Blink", "Gecko"]],
	["MediaCapabilitiesEncodingInfo.configuration", ["Blink", "Gecko"]],
]);
