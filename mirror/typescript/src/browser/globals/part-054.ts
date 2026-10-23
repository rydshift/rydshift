// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { CSSTransition } from "./part-006.ts";
import type { AbortSignal, EventTarget } from "./part-008.ts";
import type { AudioTrack, TextTrack, VideoTrack } from "./part-016.ts";
import type { Window } from "./part-020.ts";
import type { InputDeviceCapabilities } from "./part-022.ts";
import type { Touch } from "./part-029.ts";
import type { USBDevice } from "./part-030.ts";
import type { AlphaOption, AvcEncoderConfig } from "./part-040.ts";
import type { ColorGamut } from "./part-041.ts";
import type { DOMRectInit } from "./part-042.ts";
import type { HardwareAcceleration, HdrMetadataType, HevcEncoderConfig } from "./part-045.ts";
import type { LatencyMode } from "./part-047.ts";
import type { NavigatorUABrandVersion } from "./part-049.ts";
import type { PlaneLayout, PredefinedColorSpace } from "./part-050.ts";
import type { VideoFrameMetadata, VideoMatrixCoefficients, VideoPixelFormat, VideoTransferCharacteristics } from "./part-055.ts";

export interface TouchEventInit {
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
	touches?: Iterable<Touch>;
	targetTouches?: Iterable<Touch>;
	changedTouches?: Iterable<Touch>;
}

export interface TouchInit {
	identifier: number;
	target: EventTarget;
	clientX?: number;
	clientY?: number;
	screenX?: number;
	screenY?: number;
	pageX?: number;
	pageY?: number;
	radiusX?: number;
	radiusY?: number;
	rotationAngle?: number;
	force?: number;
	altitudeAngle?: number;
	azimuthAngle?: number;
	touchType?: TouchType;
}

export type TouchType = "direct" | "stylus";

export interface TrackEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	track?: VideoTrack | AudioTrack | TextTrack | null;
}

export type TransferFunction = "srgb" | "pq" | "hlg";

export interface TransitionEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	propertyName?: string;
	elapsedTime?: number;
	pseudoElement?: string;
	animation?: CSSTransition | null;
}

export interface TranslatorCreateCoreOptions {
	sourceLanguage: string;
	targetLanguage: string;
}

export interface TranslatorCreateOptions {
	sourceLanguage: string;
	targetLanguage: string;
	signal?: AbortSignal;
	monitor?: Function;
}

export interface TranslatorTranslateOptions {
	signal?: AbortSignal;
}

export interface TrustedTypePolicyOptions {
	createHTML?: Function;
	createScript?: Function;
	createScriptURL?: Function;
}

export interface UADataValues {
	architecture?: string;
	bitness?: string;
	brands?: Iterable<NavigatorUABrandVersion>;
	formFactors?: Iterable<string>;
	fullVersionList?: Iterable<NavigatorUABrandVersion>;
	model?: string;
	mobile?: boolean;
	platform?: string;
	platformVersion?: string;
	uaFullVersion?: string;
	wow64?: boolean;
}

export interface UALowEntropyJSON {
	brands?: Iterable<NavigatorUABrandVersion>;
	mobile?: boolean;
	platform?: string;
}

export interface UIEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	view?: Window | null;
	detail?: number;
	sourceCapabilities?: InputDeviceCapabilities | null;
	which?: number;
}

export interface ULongRange {
	max?: number;
	min?: number;
}

export interface URLPatternComponentResult {
	input?: string;
	groups?: Record<string, string | undefined>;
}

export interface URLPatternInit {
	protocol?: string;
	username?: string;
	password?: string;
	hostname?: string;
	port?: string;
	pathname?: string;
	search?: string;
	hash?: string;
	baseURL?: string;
}

export interface URLPatternOptions {
	ignoreCase?: boolean;
}

export interface URLPatternResult {
	inputs?: Iterable<unknown>;
	protocol?: URLPatternComponentResult;
	username?: URLPatternComponentResult;
	password?: URLPatternComponentResult;
	hostname?: URLPatternComponentResult;
	port?: URLPatternComponentResult;
	pathname?: URLPatternComponentResult;
	search?: URLPatternComponentResult;
	hash?: URLPatternComponentResult;
}

export interface USBConnectionEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	device: USBDevice;
}

export interface USBControlTransferParameters {
	requestType: USBRequestType;
	recipient: USBRecipient;
	request: number;
	value: number;
	index: number;
}

export interface USBDeviceFilter {
	vendorId?: number;
	productId?: number;
	classCode?: number;
	subclassCode?: number;
	protocolCode?: number;
	serialNumber?: string;
}

export interface USBDeviceRequestOptions {
	filters: Iterable<USBDeviceFilter>;
	exclusionFilters?: Iterable<USBDeviceFilter>;
}

export type USBDirection = "in" | "out";

export type USBEndpointType = "bulk" | "interrupt" | "isochronous";

export type USBRecipient = "device" | "interface" | "endpoint" | "other";

export type USBRequestType = "standard" | "class" | "vendor";

export type USBTransferStatus = "ok" | "stall" | "babble";

export type UnderlineStyle = "none" | "solid" | "dotted" | "dashed" | "wavy";

export type UnderlineThickness = "none" | "thin" | "thick";

export interface UnknownCredentialOptions {
	rpId: string;
	credentialId: string;
}

export type UserIdleState = "active" | "idle";

export interface ValidityStateFlags {
	valueMissing?: boolean;
	typeMismatch?: boolean;
	patternMismatch?: boolean;
	tooLong?: boolean;
	tooShort?: boolean;
	rangeUnderflow?: boolean;
	rangeOverflow?: boolean;
	stepMismatch?: boolean;
	badInput?: boolean;
	customError?: boolean;
}

export type VideoColorPrimaries = "bt709" | "bt470bg" | "smpte170m" | "bt2020" | "smpte432";

export interface VideoColorSpaceInit {
	primaries?: VideoColorPrimaries | null;
	transfer?: VideoTransferCharacteristics | null;
	matrix?: VideoMatrixCoefficients | null;
	fullRange?: boolean | null;
}

export interface VideoConfiguration {
	contentType: string;
	width: number;
	height: number;
	bitrate: number;
	framerate: number;
	hasAlphaChannel?: boolean;
	hdrMetadataType?: HdrMetadataType;
	colorGamut?: ColorGamut;
	transferFunction?: TransferFunction;
	scalabilityMode?: string;
	spatialScalability?: boolean;
}

export interface VideoDecoderConfig {
	codec: string;
	description?: ArrayBufferLike | ArrayBufferView;
	codedWidth?: number;
	codedHeight?: number;
	displayAspectWidth?: number;
	displayAspectHeight?: number;
	colorSpace?: VideoColorSpaceInit;
	hardwareAcceleration?: HardwareAcceleration;
	optimizeForLatency?: boolean;
	rotation?: number;
	flip?: boolean;
}

export interface VideoDecoderInit {
	output: Function;
	error: Function;
}

export interface VideoDecoderSupport {
	supported?: boolean;
	config?: VideoDecoderConfig;
}

export type VideoEncoderBitrateMode = "constant" | "variable" | "quantizer";

export interface VideoEncoderConfig {
	codec: string;
	width: number;
	height: number;
	displayWidth?: number;
	displayHeight?: number;
	bitrate?: number;
	framerate?: number;
	hardwareAcceleration?: HardwareAcceleration;
	alpha?: AlphaOption;
	scalabilityMode?: string;
	bitrateMode?: VideoEncoderBitrateMode;
	latencyMode?: LatencyMode;
	contentHint?: string;
	avc?: AvcEncoderConfig;
	hevc?: HevcEncoderConfig;
}

export interface VideoEncoderEncodeOptions {
	keyFrame?: boolean;
	av1?: VideoEncoderEncodeOptionsForAv1;
	avc?: VideoEncoderEncodeOptionsForAvc;
	hevc?: VideoEncoderEncodeOptionsForHevc;
	vp9?: VideoEncoderEncodeOptionsForVp9;
}

export interface VideoEncoderEncodeOptionsForAv1 {
	quantizer?: number | null;
}

export interface VideoEncoderEncodeOptionsForAvc {
	quantizer?: number | null;
}

export interface VideoEncoderEncodeOptionsForHevc {
	quantizer?: number | null;
}

export interface VideoEncoderEncodeOptionsForVp9 {
	quantizer?: number | null;
}

export interface VideoEncoderInit {
	output: Function;
	error: Function;
}

export interface VideoEncoderSupport {
	supported?: boolean;
	config?: VideoEncoderConfig;
}

export interface VideoFrameBufferInit {
	format: VideoPixelFormat;
	codedWidth: number;
	codedHeight: number;
	timestamp: number;
	duration?: number;
	layout?: Iterable<PlaneLayout>;
	visibleRect?: DOMRectInit;
	rotation?: number;
	flip?: boolean;
	displayWidth?: number;
	displayHeight?: number;
	colorSpace?: VideoColorSpaceInit;
	transfer?: Iterable<unknown>;
	metadata?: VideoFrameMetadata;
}

export interface VideoFrameCopyToOptions {
	rect?: DOMRectInit;
	layout?: Iterable<PlaneLayout>;
	format?: VideoPixelFormat;
	colorSpace?: PredefinedColorSpace;
}

