// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { USBDevice } from "./part-005.ts";
import type { CSSTransition } from "./part-007.ts";
import type { CSSKeywordValue, CSSNumericValue } from "./part-013.ts";
import type { AbortSignal, InputDeviceCapabilities } from "./part-021.ts";
import type { Element } from "./part-023.ts";
import type { Window } from "./part-033.ts";
import type { ImageBitmap } from "./part-034.ts";
import type { AlphaOption } from "./part-039.ts";
import type { AvcEncoderConfig, BackgroundBlur } from "./part-040.ts";
import type { ChannelCountMode, ChannelInterpretation, ColorGamut } from "./part-041.ts";
import type { DOMRectInit } from "./part-042.ts";
import type { HardwareAcceleration, HdrMetadataType, HevcEncoderConfig } from "./part-045.ts";
import type { LatencyMode } from "./part-046.ts";
import type { NavigatorUABrandVersion } from "./part-048.ts";
import type { OverSampleType } from "./part-049.ts";
import type { PlaneLayout, PredefinedColorSpace } from "./part-050.ts";
import type { ScrollAxis, Segment } from "./part-052.ts";
import type { TransferFunction } from "./part-053.ts";
import type { WebGLPowerPreference } from "./part-055.ts";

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
	which?: number;
	sourceCapabilities?: InputDeviceCapabilities | null;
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
	hevc?: HevcEncoderConfig;
	avc?: AvcEncoderConfig;
}

export interface VideoEncoderEncodeOptions {
	keyFrame?: boolean;
	hevc?: VideoEncoderEncodeOptionsForHevc;
	av1?: VideoEncoderEncodeOptionsForAv1;
	avc?: VideoEncoderEncodeOptionsForAvc;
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

export interface VideoFrameInit {
	duration?: number;
	timestamp?: number;
	alpha?: AlphaOption;
	visibleRect?: DOMRectInit;
	rotation?: number;
	flip?: boolean;
	displayWidth?: number;
	displayHeight?: number;
	metadata?: VideoFrameMetadata;
}

export interface VideoFrameMetadata {
	segments?: Iterable<Segment>;
	backgroundBlur?: BackgroundBlur;
	backgroundSegmentationMask?: ImageBitmap;
}

export type VideoMatrixCoefficients = "rgb" | "bt709" | "bt470bg" | "smpte170m" | "bt2020-ncl";

export type VideoPixelFormat = "I420" | "I420P10" | "I420P12" | "I420A" | "I420AP10" | "I420AP12" | "I422" | "I422P10" | "I422P12" | "I422A" | "I422AP10" | "I422AP12" | "I444" | "I444P10" | "I444P12" | "I444A" | "I444AP10" | "I444AP12" | "NV12" | "RGBA" | "RGBX" | "BGRA" | "BGRX";

export type VideoTransferCharacteristics = "bt709" | "smpte170m" | "iec61966-2-1" | "linear" | "pq" | "hlg";

export interface ViewTimelineOptions {
	subject: Element;
	axis?: ScrollAxis;
	inset?: string | Iterable<CSSNumericValue | CSSKeywordValue>;
}

export type WakeLockType = "screen";

export interface WaveShaperOptions {
	channelCount?: number;
	channelCountMode?: ChannelCountMode;
	channelInterpretation?: ChannelInterpretation;
	curve?: Iterable<number>;
	oversample?: OverSampleType;
}

export interface WebGLContextAttributes {
	alpha?: boolean;
	depth?: boolean;
	stencil?: boolean;
	antialias?: boolean;
	premultipliedAlpha?: boolean;
	preserveDrawingBuffer?: boolean;
	powerPreference?: WebGLPowerPreference;
	failIfMajorPerformanceCaveat?: boolean;
	desynchronized?: boolean;
	xrCompatible?: boolean;
}

