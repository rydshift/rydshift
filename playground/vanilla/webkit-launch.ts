import { dirname, join } from "node:path";
import process from "node:process";
import { type LaunchOptions, webkit } from "@playwright/test";

/** The environment variable naming a directory of the libraries WebKit needs and the host lacks. */
const LIBRARIES_VARIABLE = "WEBKIT_LIBRARY_PATH";

/**
 * How headless WebKit starts where `WEBKIT_LIBRARY_PATH` names libraries the host lacks, such as
 * a pixi environment's: the bundle's own wrapper replaces the library path it is handed, so the
 * bundle's browser is started as that wrapper starts it, with those libraries after its own.
 * Without the variable it starts as Playwright starts it.
 */
export function webkitLaunch(): LaunchOptions {
	const libraries = process.env[LIBRARIES_VARIABLE];
	if (libraries === undefined) return {};
	const bundle = join(dirname(webkit.executablePath()), "minibrowser-wpe");
	return {
		executablePath: join(bundle, "bin", "MiniBrowser"),
		env: {
			...process.env,
			WEBKIT_EXEC_PATH: join(bundle, "bin"),
			WEBKIT_INJECTED_BUNDLE_PATH: join(bundle, "lib"),
			WEBKIT_INSPECTOR_RESOURCES_PATH: join(bundle, "share"),
			WEBKIT_FORCE_COMPLEX_TEXT: "1",
			LD_LIBRARY_PATH: [join(bundle, "lib"), join(bundle, "sys", "lib"), libraries].join(":"),
		},
	};
}
