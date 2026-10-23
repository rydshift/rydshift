// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { AbortSignal, EventTarget } from "./part-008.ts";
import type { Element } from "./part-010.ts";
import type { NavigationDestination, NavigationHistoryEntry, Window } from "./part-020.ts";
import type { MessagePort } from "./part-021.ts";
import type { InputDeviceCapabilities } from "./part-022.ts";
import type { URL } from "./part-029.ts";
import type { FormData } from "./part-039.ts";
import type { NavigationScrollBehavior, NavigationType } from "./part-049.ts";
import type { Point2D } from "./part-050.ts";

export interface MediaTrackConstraintSet {
	width?: unknown;
	height?: unknown;
	aspectRatio?: unknown;
	frameRate?: unknown;
	facingMode?: unknown;
	resizeMode?: unknown;
	sampleRate?: unknown;
	sampleSize?: unknown;
	echoCancellation?: unknown;
	autoGainControl?: unknown;
	noiseSuppression?: unknown;
	latency?: unknown;
	channelCount?: unknown;
	deviceId?: unknown;
	groupId?: unknown;
	backgroundBlur?: unknown;
	whiteBalanceMode?: unknown;
	exposureMode?: unknown;
	focusMode?: unknown;
	pointsOfInterest?: unknown;
	exposureCompensation?: unknown;
	exposureTime?: unknown;
	colorTemperature?: unknown;
	iso?: unknown;
	brightness?: unknown;
	contrast?: unknown;
	saturation?: unknown;
	sharpness?: unknown;
	focusDistance?: unknown;
	pan?: unknown;
	tilt?: unknown;
	zoom?: unknown;
	torch?: unknown;
	gestureReactions?: unknown;
	faceFraming?: unknown;
	eyeGazeCorrection?: unknown;
	voiceIsolation?: unknown;
	humanFaceDetectionMode?: unknown;
	backgroundSegmentationMask?: unknown;
	displaySurface?: unknown;
	logicalSurface?: unknown;
	cursor?: unknown;
	restrictOwnAudio?: unknown;
	suppressLocalAudioPlayback?: unknown;
}

export interface MediaTrackConstraints {
	width?: unknown;
	height?: unknown;
	aspectRatio?: unknown;
	frameRate?: unknown;
	facingMode?: unknown;
	resizeMode?: unknown;
	sampleRate?: unknown;
	sampleSize?: unknown;
	echoCancellation?: unknown;
	autoGainControl?: unknown;
	noiseSuppression?: unknown;
	latency?: unknown;
	channelCount?: unknown;
	deviceId?: unknown;
	groupId?: unknown;
	backgroundBlur?: unknown;
	whiteBalanceMode?: unknown;
	exposureMode?: unknown;
	focusMode?: unknown;
	pointsOfInterest?: unknown;
	exposureCompensation?: unknown;
	exposureTime?: unknown;
	colorTemperature?: unknown;
	iso?: unknown;
	brightness?: unknown;
	contrast?: unknown;
	saturation?: unknown;
	sharpness?: unknown;
	focusDistance?: unknown;
	pan?: unknown;
	tilt?: unknown;
	zoom?: unknown;
	torch?: unknown;
	gestureReactions?: unknown;
	faceFraming?: unknown;
	eyeGazeCorrection?: unknown;
	voiceIsolation?: unknown;
	humanFaceDetectionMode?: unknown;
	backgroundSegmentationMask?: unknown;
	displaySurface?: unknown;
	logicalSurface?: unknown;
	cursor?: unknown;
	restrictOwnAudio?: unknown;
	suppressLocalAudioPlayback?: unknown;
	advanced?: Iterable<MediaTrackConstraintSet>;
}

export interface MediaTrackSettings {
	width?: number;
	height?: number;
	aspectRatio?: number;
	frameRate?: number;
	facingMode?: string;
	resizeMode?: string;
	sampleRate?: number;
	sampleSize?: number;
	echoCancellation?: boolean | string;
	autoGainControl?: boolean;
	noiseSuppression?: boolean;
	latency?: number;
	channelCount?: number;
	deviceId?: string;
	groupId?: string;
	backgroundBlur?: boolean;
	whiteBalanceMode?: string;
	exposureMode?: string;
	focusMode?: string;
	pointsOfInterest?: Iterable<Point2D>;
	exposureCompensation?: number;
	exposureTime?: number;
	colorTemperature?: number;
	iso?: number;
	brightness?: number;
	contrast?: number;
	saturation?: number;
	sharpness?: number;
	focusDistance?: number;
	pan?: number;
	tilt?: number;
	zoom?: number;
	torch?: boolean;
	powerEfficient?: boolean;
	powerEfficientPixelFormat?: boolean;
	gestureReactions?: boolean;
	faceFraming?: boolean;
	eyeGazeCorrection?: boolean;
	voiceIsolation?: boolean;
	humanFaceDetectionMode?: string;
	backgroundSegmentationMask?: boolean;
	displaySurface?: string;
	logicalSurface?: boolean;
	cursor?: string;
	restrictOwnAudio?: boolean;
	suppressLocalAudioPlayback?: boolean;
	screenPixelRatio?: number;
}

export interface MediaTrackSupportedConstraints {
	width?: boolean;
	height?: boolean;
	aspectRatio?: boolean;
	frameRate?: boolean;
	facingMode?: boolean;
	resizeMode?: boolean;
	sampleRate?: boolean;
	sampleSize?: boolean;
	echoCancellation?: boolean;
	autoGainControl?: boolean;
	noiseSuppression?: boolean;
	latency?: boolean;
	channelCount?: boolean;
	deviceId?: boolean;
	groupId?: boolean;
	backgroundBlur?: boolean;
	whiteBalanceMode?: boolean;
	exposureMode?: boolean;
	focusMode?: boolean;
	pointsOfInterest?: boolean;
	exposureCompensation?: boolean;
	exposureTime?: boolean;
	colorTemperature?: boolean;
	iso?: boolean;
	brightness?: boolean;
	contrast?: boolean;
	pan?: boolean;
	saturation?: boolean;
	sharpness?: boolean;
	focusDistance?: boolean;
	tilt?: boolean;
	zoom?: boolean;
	torch?: boolean;
	powerEfficient?: boolean;
	powerEfficientPixelFormat?: boolean;
	gestureReactions?: boolean;
	faceFraming?: boolean;
	eyeGazeCorrection?: boolean;
	voiceIsolation?: boolean;
	humanFaceDetectionMode?: boolean;
	backgroundSegmentationMask?: boolean;
	displaySurface?: boolean;
	logicalSurface?: boolean;
	cursor?: boolean;
	restrictOwnAudio?: boolean;
	suppressLocalAudioPlayback?: boolean;
}

export interface MemoryAttribution {
	url?: string;
	container?: MemoryAttributionContainer;
	scope?: string;
}

export interface MemoryAttributionContainer {
	id?: string;
	src?: string;
}

export interface MemoryBreakdownEntry {
	bytes?: number;
	attribution?: Iterable<MemoryAttribution>;
	types?: Iterable<string>;
}

export interface MemoryMeasurement {
	bytes?: number;
	breakdown?: Iterable<MemoryBreakdownEntry>;
}

export interface MessageEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	data?: unknown;
	origin?: string | URL;
	lastEventId?: string;
	ports?: Iterable<MessagePort>;
}

export type MonitorTypeSurfacesEnum = "include" | "exclude";

export interface MouseEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	view?: Window | null;
	detail?: number;
	sourceCapabilities?: InputDeviceCapabilities | null;
	which?: number;
	ctrlKey?: boolean;
	shiftKey?: boolean;
	altKey?: boolean;
	metaKey?: boolean;
	modifierAltGraph?: boolean;
	modifierCapsLock?: boolean;
	modifierFn?: boolean;
	modifierFnLock?: boolean;
	modifierHyper?: boolean;
	modifierNumLock?: boolean;
	modifierScrollLock?: boolean;
	modifierSuper?: boolean;
	modifierSymbol?: boolean;
	modifierSymbolLock?: boolean;
	screenX?: number;
	screenY?: number;
	clientX?: number;
	clientY?: number;
	button?: number;
	buttons?: number;
	relatedTarget?: EventTarget | null;
	movementX?: number;
	movementY?: number;
}

export interface MultiCacheQueryOptions {
	ignoreSearch?: boolean;
	ignoreMethod?: boolean;
	ignoreVary?: boolean;
	cacheName?: string;
}

export interface MutationObserverInit {
	childList?: boolean;
	attributes?: boolean;
	characterData?: boolean;
	subtree?: boolean;
	attributeOldValue?: boolean;
	characterDataOldValue?: boolean;
	attributeFilter?: Iterable<string>;
}

export interface NDEFMakeReadOnlyOptions {
	signal?: AbortSignal | null;
}

export interface NDEFMessageInit {
	records: Iterable<NDEFRecordInit>;
}

export interface NDEFReadingEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	serialNumber?: string | null;
	message: NDEFMessageInit;
}

export interface NDEFRecordInit {
	recordType: string | URL;
	mediaType?: string | URL;
	id?: string | URL;
	encoding?: string | URL;
	lang?: string | URL;
	data?: unknown;
}

export interface NDEFScanOptions {
	signal?: AbortSignal;
}

export interface NDEFWriteOptions {
	overwrite?: boolean;
	signal?: AbortSignal | null;
}

export interface NavigateEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	navigationType?: NavigationType;
	destination: NavigationDestination;
	canIntercept?: boolean;
	userInitiated?: boolean;
	hashChange?: boolean;
	signal: AbortSignal;
	formData?: FormData | null;
	downloadRequest?: string | null;
	info?: unknown;
	hasUAVisualTransition?: boolean;
	sourceElement?: Element | null;
}

export interface NavigationCurrentEntryChangeEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	navigationType?: NavigationType | null;
	from: NavigationHistoryEntry;
}

export type NavigationFocusReset = "after-transition" | "manual";

export type NavigationHistoryBehavior = "auto" | "push" | "replace";

export interface NavigationInterceptOptions {
	precommitHandler?: Function;
	handler?: Function;
	focusReset?: NavigationFocusReset;
	scroll?: NavigationScrollBehavior;
}

export interface NavigationNavigateOptions {
	info?: unknown;
	state?: unknown;
	history?: NavigationHistoryBehavior;
}

export interface NavigationOptions {
	info?: unknown;
}

export interface NavigationPreloadState {
	enabled?: boolean;
	headerValue?: string;
}

export interface NavigationReloadOptions {
	info?: unknown;
	state?: unknown;
}

