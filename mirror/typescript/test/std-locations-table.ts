import { at, type Location } from "../src/lang/location.ts";

/** Where every standard-library site of the runtime's tests is. */
export const TEST_LOCATION: Location = at("test.rs", 1, 1);
