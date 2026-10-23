// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { AnimationTrigger } from "./part-003.ts";
import type { CSSKeywordValue, CSSNumericValue } from "./part-006.ts";
import type { AbortSignal } from "./part-008.ts";
import type { Document } from "./part-009.ts";
import type { Element, StaticRange } from "./part-010.ts";
import type { CustomElementRegistry, DataTransfer } from "./part-019.ts";
import type { Window } from "./part-020.ts";
import type { InputDeviceCapabilities } from "./part-022.ts";
import type { ReadableStream } from "./part-028.ts";
import type { URL } from "./part-029.ts";
import type { AnimationTimeline } from "./part-030.ts";
import type { VideoFrame } from "./part-032.ts";
import type { ChannelCountMode, ChannelInterpretation, ColorSpaceConversion, CompositeOperation } from "./part-041.ts";
import type { DOMRectInit } from "./part-042.ts";
import type { FillMode } from "./part-043.ts";
import type { LanguageModelMessageRole, LanguageModelMessageType, LanguageModelSamplingMode, LanguageModelToolDeclaration } from "./part-047.ts";
import type { PlaybackDirection, PredefinedColorSpace, PremultiplyAlpha } from "./part-050.ts";
import type { ResizeQuality, RsaOtherPrimesInfo } from "./part-052.ts";
import type { TimelineRangeOffset } from "./part-053.ts";

export interface IDBVersionChangeEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	oldVersion?: number;
	newVersion?: number | null;
}

export interface IIRFilterOptions {
	channelCount?: number;
	channelCountMode?: ChannelCountMode;
	channelInterpretation?: ChannelInterpretation;
	feedforward: Iterable<number>;
	feedback: Iterable<number>;
}

export type IPAddressSpace = "public" | "local" | "loopback";

export interface IdentityCredentialDisconnectOptions {
	configURL: string | URL;
	clientId: string | URL;
	accountHint: string | URL;
}

export interface IdentityCredentialErrorInit {
	error?: string;
	url?: string | URL;
}

export interface IdentityCredentialRequestOptions {
	providers: Iterable<IdentityProviderRequestOptions>;
	context?: IdentityCredentialRequestOptionsContext;
	mode?: IdentityCredentialRequestOptionsMode;
}

export type IdentityCredentialRequestOptionsContext = "signin" | "signup" | "use" | "continue";

export type IdentityCredentialRequestOptionsMode = "active" | "passive";

export interface IdentityProviderConfig {
	configURL: string | URL;
	clientId: string | URL;
}

export interface IdentityProviderRequestOptions {
	configURL: string | URL;
	clientId: string | URL;
	loginHint?: string;
	domainHint?: string;
	fields?: Iterable<string | URL>;
	params?: unknown;
}

export interface IdentityResolveOptions {
	accountId?: string | URL;
}

export interface IdentityUserInfo {
	email?: string;
	name?: string;
	givenName?: string;
	picture?: string;
}

export interface IdleOptions {
	threshold?: number;
	signal?: AbortSignal;
}

export interface IdleRequestOptions {
	timeout?: number;
}

export interface ImageBitmapOptions {
	imageOrientation?: ImageOrientation;
	premultiplyAlpha?: PremultiplyAlpha;
	colorSpaceConversion?: ColorSpaceConversion;
	resizeWidth?: number;
	resizeHeight?: number;
	resizeQuality?: ResizeQuality;
}

export type ImageDataPixelFormat = "rgba-unorm8" | "rgba-float16";

export interface ImageDataSettings {
	colorSpace?: PredefinedColorSpace;
	pixelFormat?: ImageDataPixelFormat;
}

export interface ImageDecodeOptions {
	frameIndex?: number;
	completeFramesOnly?: boolean;
}

export interface ImageDecodeResult {
	image: VideoFrame;
	complete: boolean;
}

export interface ImageDecoderInit {
	type: string;
	data: ArrayBufferLike | ArrayBufferView | ReadableStream;
	colorSpaceConversion?: ColorSpaceConversion;
	desiredWidth?: number;
	desiredHeight?: number;
	preferAnimation?: boolean;
	transfer?: Iterable<unknown>;
}

export interface ImageEncodeOptions {
	type?: string;
	quality?: number;
}

export type ImageOrientation = "from-image" | "flipY";

export interface ImageResource {
	src: string;
	sizes?: string;
	type?: string;
	label?: string;
}

export type ImageSmoothingQuality = "low" | "medium" | "high";

export interface ImportNodeOptions {
	customElementRegistry?: CustomElementRegistry;
	selfOnly?: boolean;
}

export interface InkPresenterParam {
	presentationArea?: Element | null;
}

export interface InkTrailStyle {
	color: string;
	diameter: number;
}

export interface InputDeviceCapabilitiesInit {
	firesTouchEvents?: boolean;
	pointerMovementScrolls?: boolean;
}

export interface InputEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	view?: Window | null;
	detail?: number;
	sourceCapabilities?: InputDeviceCapabilities | null;
	which?: number;
	data?: string | null;
	isComposing?: boolean;
	inputType?: string;
	dataTransfer?: DataTransfer | null;
	targetRanges?: Iterable<StaticRange>;
}

export interface IntersectionObserverEntryInit {
	time: number;
	rootBounds: DOMRectInit | null;
	boundingClientRect: DOMRectInit;
	intersectionRect: DOMRectInit;
	isIntersecting: boolean;
	isVisible: boolean;
	intersectionRatio: number;
	target: Element;
}

export interface IntersectionObserverInit {
	root?: Element | Document | null;
	rootMargin?: string;
	scrollMargin?: string;
	threshold?: number | Iterable<number>;
	delay?: number;
	trackVisibility?: boolean;
}

export interface IsInputPendingOptions {
	includeContinuous?: boolean;
}

export type IterationCompositeOperation = "replace" | "accumulate";

export interface JsonWebKey {
	kty?: string;
	use?: string;
	key_ops?: Iterable<string>;
	alg?: string;
	ext?: boolean;
	crv?: string;
	x?: string;
	y?: string;
	d?: string;
	n?: string;
	e?: string;
	p?: string;
	q?: string;
	dp?: string;
	dq?: string;
	qi?: string;
	oth?: Iterable<RsaOtherPrimesInfo>;
	k?: string;
	pub?: string;
	priv?: string;
}

export type KeyFormat = "raw-public" | "raw-private" | "raw-seed" | "raw-secret" | "raw" | "spki" | "pkcs8" | "jwk";

export interface KeySystemTrackConfiguration {
	robustness?: string;
	encryptionScheme?: string | null;
}

export type KeyType = "public" | "private" | "secret";

export type KeyUsage = "encrypt" | "decrypt" | "sign" | "verify" | "deriveKey" | "deriveBits" | "wrapKey" | "unwrapKey" | "encapsulateKey" | "encapsulateBits" | "decapsulateKey" | "decapsulateBits";

export interface KeyboardEventInit {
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
	key?: string;
	code?: string;
	location?: number;
	repeat?: boolean;
	isComposing?: boolean;
	charCode?: number;
	keyCode?: number;
}

export interface KeyframeAnimationOptions {
	fill?: FillMode;
	iterationStart?: number;
	iterations?: number;
	direction?: PlaybackDirection;
	easing?: string;
	delay?: number;
	endDelay?: number;
	playbackRate?: number;
	duration?: number | CSSNumericValue | string;
	composite?: CompositeOperation;
	pseudoElement?: string | null;
	iterationComposite?: IterationCompositeOperation;
	id?: string;
	timeline?: AnimationTimeline | null;
	rangeStart?: TimelineRangeOffset | CSSNumericValue | CSSKeywordValue | string;
	rangeEnd?: TimelineRangeOffset | CSSNumericValue | CSSKeywordValue | string;
	trigger?: AnimationTrigger | null;
}

export interface KeyframeEffectOptions {
	fill?: FillMode;
	iterationStart?: number;
	iterations?: number;
	direction?: PlaybackDirection;
	easing?: string;
	delay?: number;
	endDelay?: number;
	playbackRate?: number;
	duration?: number | CSSNumericValue | string;
	composite?: CompositeOperation;
	pseudoElement?: string | null;
	iterationComposite?: IterationCompositeOperation;
}

export interface LanguageDetectionResult {
	detectedLanguage?: string;
	confidence?: number;
}

export interface LanguageDetectorCreateCoreOptions {
	expectedInputLanguages?: Iterable<string>;
}

export interface LanguageDetectorCreateOptions {
	expectedInputLanguages?: Iterable<string>;
	signal?: AbortSignal;
	monitor?: Function;
}

export interface LanguageDetectorDetectOptions {
	signal?: AbortSignal;
}

export interface LanguageModelAppendOptions {
	signal?: AbortSignal;
}

export interface LanguageModelCloneOptions {
	signal?: AbortSignal;
}

export interface LanguageModelCreateCoreOptions {
	topK?: number;
	temperature?: number;
	samplingMode?: LanguageModelSamplingMode;
	expectedInputs?: Iterable<LanguageModelExpected>;
	expectedOutputs?: Iterable<LanguageModelExpected>;
	tools?: Iterable<LanguageModelToolDeclaration>;
}

export interface LanguageModelCreateOptions {
	topK?: number;
	temperature?: number;
	samplingMode?: LanguageModelSamplingMode;
	expectedInputs?: Iterable<LanguageModelExpected>;
	expectedOutputs?: Iterable<LanguageModelExpected>;
	tools?: Iterable<LanguageModelToolDeclaration>;
	signal?: AbortSignal;
	monitor?: Function;
	initialPrompts?: Iterable<LanguageModelMessage>;
}

export interface LanguageModelExpected {
	type: LanguageModelMessageType;
	languages?: Iterable<string>;
}

export interface LanguageModelMessage {
	role: LanguageModelMessageRole;
	content: string | Iterable<LanguageModelMessageContent>;
	prefix?: boolean;
}

export interface LanguageModelMessageContent {
	type: LanguageModelMessageType;
}

