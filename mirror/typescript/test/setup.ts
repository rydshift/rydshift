// Every test runs with the standard library's panic locations set, as a program's root module sets them.
import { setStdLocations } from "../src/lang/std-locations.ts";
import { TEST_STD_LOCATIONS } from "./std-locations-table.ts";

setStdLocations(TEST_STD_LOCATIONS);
