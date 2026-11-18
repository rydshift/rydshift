// Every test runs with the standard library's panic locations placed, as a program's root module
// places them, every one at the tests' own location.
import { setStdPlacement } from "../src/lang/std-site.ts";
import { TEST_LOCATION } from "./std-locations-table.ts";

setStdPlacement(() => TEST_LOCATION);
