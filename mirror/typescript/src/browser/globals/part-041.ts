// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Blob } from "./part-000.ts";
import type { CSSNumericValue } from "./part-006.ts";
import type { MediaList } from "./part-007.ts";
import type { AbortSignal } from "./part-008.ts";
import type { ShadowRoot } from "./part-009.ts";
import type { Element } from "./part-010.ts";
import type { TimeRanges } from "./part-016.ts";
import type { DataTransfer } from "./part-019.ts";
import type { Window } from "./part-020.ts";
import type { InputDeviceCapabilities } from "./part-022.ts";
import type { URL } from "./part-029.ts";
import type { EndingType, FillMode } from "./part-043.ts";
import type { ImageResource } from "./part-046.ts";
import type { MediaImage } from "./part-047.ts";
import type { PlaybackDirection, PredefinedColorSpace, PresentationStyle } from "./part-050.ts";

export type BackgroundFetchResult = "" | "success" | "failure";

export interface BackgroundFetchUIOptions {
	icons?: Iterable<ImageResource>;
	title?: string;
}

export interface BackgroundSyncOptions {
	minInterval?: number;
}

export interface BarcodeDetectorOptions {
	formats?: Iterable<BarcodeFormat>;
}

export type BarcodeFormat = "aztec" | "code_128" | "code_39" | "code_93" | "codabar" | "data_matrix" | "ean_13" | "ean_8" | "itf" | "pdf417" | "qr_code" | "unknown" | "upc_a" | "upc_e";

export type BinaryType = "blob" | "arraybuffer";

export interface BiquadFilterOptions {
	channelCount?: number;
	channelCountMode?: ChannelCountMode;
	channelInterpretation?: ChannelInterpretation;
	type?: BiquadFilterType;
	Q?: number;
	detune?: number;
	frequency?: number;
	gain?: number;
}

export type BiquadFilterType = "lowpass" | "highpass" | "bandpass" | "lowshelf" | "highshelf" | "peaking" | "notch" | "allpass";

export type BitrateMode = "constant" | "variable";

export interface BlobEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	data: Blob;
	timecode?: number;
}

export interface BlobPropertyBag {
	type?: string;
	endings?: EndingType;
}

export interface BluetoothLEScanFilterInit {
	services?: Iterable<string | number>;
	name?: string;
	namePrefix?: string;
	manufacturerData?: Iterable<BluetoothManufacturerDataFilterInit>;
	serviceData?: Iterable<BluetoothServiceDataFilterInit>;
}

export interface BluetoothManufacturerDataFilterInit {
	dataPrefix?: ArrayBuffer | ArrayBufferView;
	mask?: ArrayBuffer | ArrayBufferView;
	companyIdentifier: number;
}

export interface BluetoothServiceDataFilterInit {
	dataPrefix?: ArrayBuffer | ArrayBufferView;
	mask?: ArrayBuffer | ArrayBufferView;
	service: string | number;
}

export interface BrowserBoundSignature {
	signature: ArrayBuffer;
}

export interface BufferedChangeEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	addedRanges?: TimeRanges;
	removedRanges?: TimeRanges;
}

export interface CSSContainerCondition {
	name: string;
	query: string;
}

export type CSSMathOperator = "sum" | "product" | "negate" | "invert" | "min" | "max" | "clamp";

export interface CSSMatrixComponentOptions {
	is2D?: boolean;
}

export type CSSNumericBaseType = "length" | "angle" | "time" | "frequency" | "resolution" | "flex" | "percent";

export interface CSSNumericType {
	length?: number;
	angle?: number;
	time?: number;
	frequency?: number;
	resolution?: number;
	flex?: number;
	percent?: number;
	percentHint?: CSSNumericBaseType;
}

export interface CSSStyleSheetInit {
	baseURL?: string | null;
	media?: MediaList | string;
	disabled?: boolean;
}

export interface CacheQueryOptions {
	ignoreSearch?: boolean;
	ignoreMethod?: boolean;
	ignoreVary?: boolean;
}

export type CanPlayTypeResult = "" | "maybe" | "probably";

export type CanvasColorType = "unorm8" | "float16";

export type CanvasDirection = "ltr" | "rtl" | "inherit";

export type CanvasFillRule = "nonzero" | "evenodd";

export type CanvasFontKerning = "auto" | "normal" | "none";

export type CanvasFontStretch = "ultra-condensed" | "extra-condensed" | "condensed" | "semi-condensed" | "normal" | "semi-expanded" | "expanded" | "extra-expanded" | "ultra-expanded";

export type CanvasFontVariantCaps = "normal" | "small-caps" | "all-small-caps" | "petite-caps" | "all-petite-caps" | "unicase" | "titling-caps";

export type CanvasLineCap = "butt" | "round" | "square";

export type CanvasLineJoin = "round" | "bevel" | "miter";

export interface CanvasRenderingContext2DSettings {
	alpha?: boolean;
	desynchronized?: boolean;
	colorSpace?: PredefinedColorSpace;
	colorType?: CanvasColorType;
	willReadFrequently?: boolean;
}

export type CanvasTextAlign = "start" | "end" | "left" | "right" | "center";

export type CanvasTextBaseline = "top" | "hanging" | "middle" | "alphabetic" | "ideographic" | "bottom";

export type CanvasTextRendering = "auto" | "optimizeSpeed" | "optimizeLegibility" | "geometricPrecision";

export interface CaptureHandle {
	origin?: string;
	handle?: string;
}

export interface CaptureHandleConfig {
	exposeOrigin?: boolean;
	handle?: string;
	permittedOrigins?: Iterable<string>;
}

export type CaptureStartFocusBehavior = "focus-capturing-application" | "focus-captured-surface" | "no-focus-change";

export interface CaretPositionFromPointOptions {
	shadowRoots?: Iterable<ShadowRoot>;
}

export type ChannelCountMode = "max" | "clamped-max" | "explicit";

export type ChannelInterpretation = "speakers" | "discrete";

export interface ChannelMergerOptions {
	channelCount?: number;
	channelCountMode?: ChannelCountMode;
	channelInterpretation?: ChannelInterpretation;
	numberOfInputs?: number;
}

export interface ChannelSplitterOptions {
	channelCount?: number;
	channelCountMode?: ChannelCountMode;
	channelInterpretation?: ChannelInterpretation;
	numberOfOutputs?: number;
}

export interface ChapterInformationInit {
	title?: string;
	startTime?: number;
	artwork?: Iterable<MediaImage>;
}

export interface CharacterBoundsUpdateEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	rangeStart?: number;
	rangeEnd?: number;
}

export interface CheckVisibilityOptions {
	checkOpacity?: boolean;
	checkVisibilityCSS?: boolean;
	contentVisibilityAuto?: boolean;
	opacityProperty?: boolean;
	visibilityProperty?: boolean;
}

export interface ClientQueryOptions {
	includeUncontrolled?: boolean;
	type?: ClientType;
}

export type ClientType = "window" | "worker" | "sharedworker" | "all";

export interface ClipboardChangeEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	types?: Iterable<string>;
	changeId?: unknown;
}

export interface ClipboardEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	clipboardData?: DataTransfer | null;
}

export interface ClipboardItemOptions {
	presentationStyle?: PresentationStyle;
}

export interface ClipboardUnsanitizedFormats {
	unsanitized?: Iterable<string>;
}

export interface CloseEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	wasClean?: boolean;
	code?: number;
	reason?: string | URL;
}

export interface CloseWatcherOptions {
	signal?: AbortSignal;
}

export type CodecState = "unconfigured" | "configured" | "closed";

export type ColorGamut = "srgb" | "p3" | "rec2020";

export interface ColorSelectionOptions {
	signal?: AbortSignal;
}

export interface ColorSelectionResult {
	sRGBHex?: string;
}

export type ColorSpaceConversion = "none" | "default";

export interface CommandEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	source?: Element | null;
	command?: string;
}

export type CompositeOperation = "replace" | "add" | "accumulate";

export interface CompositionEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	view?: Window | null;
	detail?: number;
	sourceCapabilities?: InputDeviceCapabilities | null;
	which?: number;
	data?: string;
}

export type CompressionFormat = "brotli" | "deflate" | "deflate-raw" | "gzip";

export interface ComputedEffectTiming {
	fill?: FillMode;
	iterationStart?: number;
	iterations?: number;
	direction?: PlaybackDirection;
	easing?: string;
	delay?: number;
	endDelay?: number;
	playbackRate?: number;
	duration?: number | CSSNumericValue | string;
	progress?: number | null;
	currentIteration?: number | null;
	startTime?: number | CSSNumericValue;
	endTime?: number | CSSNumericValue;
	activeDuration?: number | CSSNumericValue;
	localTime?: number | CSSNumericValue | null;
}

export type ConnectionType = "bluetooth" | "cellular" | "ethernet" | "mixed" | "none" | "other" | "unknown" | "wifi" | "wimax";

export interface ConstantSourceOptions {
	offset?: number;
}

export interface ConstrainBooleanOrDOMStringParameters {
	exact?: boolean | string;
	ideal?: boolean | string;
}

export interface ConstrainBooleanParameters {
	exact?: boolean;
	ideal?: boolean;
}

export interface ConstrainDOMStringParameters {
	exact?: string | Iterable<string>;
	ideal?: string | Iterable<string>;
}

