import type { Duration as DurationObject, TryFromFloatSecsError as TryFromFloatSecsErrorObject } from "./duration.ts";
import type {
	Instant as InstantObject,
	SystemTime as SystemTimeObject,
	SystemTimeError as SystemTimeErrorObject,
} from "./points.ts";

export * as Duration from "./namespaces/duration.ts";
export type Duration = DurationObject;
export * as TryFromFloatSecsError from "./namespaces/try-from-float-secs-error.ts";
export type TryFromFloatSecsError = TryFromFloatSecsErrorObject;
export * as Instant from "./namespaces/instant.ts";
export type Instant = InstantObject;
export * as SystemTime from "./namespaces/system-time.ts";
export type SystemTime = SystemTimeObject;
export * as SystemTimeError from "./namespaces/system-time-error.ts";
export type SystemTimeError = SystemTimeErrorObject;
