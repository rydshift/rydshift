// The availability tokens: one for each place a binding newer than the runtime's baseline is,
// which the binding takes. A token says where it proves the platform has what it proves: each
// platform's version, the baseline's where the baseline has it, and nothing of one that never does.
import type { Version } from "./graph.ts";
import { PLATFORMS, type Platform } from "./inputs.ts";
import type { Availability, Since } from "./model.ts";

/** The oldest version of each platform the runtime supports. */
export const BASELINE: Readonly<Record<Platform, Version>> = {
	macos: { major: 15, minor: 0 },
	ios: { major: 18, minor: 0 },
	catalyst: { major: 18, minor: 0 },
};

/** How a platform is named where availability is written. */
const DOMAIN: Readonly<Record<Platform, string>> = { macos: "macOS", ios: "iOS", catalyst: "macCatalyst" };

/** How a platform is named in a token's name. */
const NAMED: Readonly<Record<Platform, string>> = { macos: "Macos", ios: "Ios", catalyst: "Catalyst" };

function newer(version: Version, than: Version): boolean {
	return version.major > than.major || (version.major === than.major && version.minor > than.minor);
}

/** What a platform has of `since` as the runtime sees it: nothing, or since a version that is
 * the baseline's where the baseline has it. */
export function onBaseline(since: Since, platform: Platform): Version | null {
	switch (since.kind) {
		case "never":
			return null;
		case "always":
			return BASELINE[platform];
		case "version":
			return newer(since.version, BASELINE[platform]) ? since.version : BASELINE[platform];
	}
}

/** Whether `platform` has what has `since` only since a version newer than its baseline. */
export function newerThanBaseline(since: Since, platform: Platform): boolean {
	return since.kind === "version" && newer(since.version, BASELINE[platform]);
}

/** Whether what has `availability` is newer than the baseline somewhere, so needs a token. */
export function needsToken(availability: Availability): boolean {
	return PLATFORMS.some((platform) => newerThanBaseline(availability[platform], platform));
}

/** Whether no platform has what has `availability`. */
export function nowhere(availability: Availability): boolean {
	return PLATFORMS.every((platform) => availability[platform].kind === "never");
}

/** Whether what has `availability` is wherever its module is. */
export function everywhere(availability: Availability, platforms: readonly Platform[] = PLATFORMS): boolean {
	return platforms.every((platform) => availability[platform].kind !== "never") && !needsToken(availability);
}

function written(version: Version): string {
	return `${version.major}.${version.minor}`;
}

/** The text of an attribute's `available`: each platform that has it, since when. */
export function availableText(availability: Availability): string {
	return PLATFORMS.flatMap((platform) => {
		const version = onBaseline(availability[platform], platform);
		return version === null ? [] : [`${DOMAIN[platform]} ${written(version)}`];
	}).join(", ");
}

/** The text a Swift `@available` writes for `availability`, Swift's other platforms after. */
export function swiftAvailable(availability: Availability): string {
	const said = PLATFORMS.flatMap((platform) => {
		const version = onBaseline(availability[platform], platform);
		return version === null ? [] : [`${DOMAIN[platform]} ${written(version)}`];
	});
	return [...said, "*"].join(", ");
}

/** A token's name: `Since26_0` where every platform has it since one version, and otherwise
 * each platform that has it with its version, `SinceMacos15_4Ios18_4Catalyst18_4`. */
export function tokenName(availability: Availability): string {
	const versions = PLATFORMS.map((platform) => onBaseline(availability[platform], platform));
	const first = versions[0];
	const part = (version: Version) => `${version.major}_${version.minor}`;
	if (first !== null && first !== undefined && versions.every((version) => version !== null && version.major === first.major && version.minor === first.minor)) {
		return `Since${part(first)}`;
	}
	return `Since${PLATFORMS.map((platform, index) => {
		const version = versions[index];
		return version === null || version === undefined ? "" : `${NAMED[platform]}${part(version)}`;
	}).join("")}`;
}
