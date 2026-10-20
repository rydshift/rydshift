// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { FileSystemHandle } from "./part-001.ts";
import type { ViewTransition } from "./part-024.ts";
import type { NavigationActivation } from "./part-033.ts";
import type { Sanitizer } from "./part-034.ts";
import type { AudioBuffer, PeriodicWave } from "./part-036.ts";
import type { URL } from "./part-038.ts";
import type { AddressErrors } from "./part-039.ts";
import type { AudioContextRenderSizeCategory } from "./part-040.ts";
import type { ChannelCountMode, ChannelInterpretation } from "./part-041.ts";
import type { DistanceModelType } from "./part-042.ts";
import type { FilePickerAcceptType, FillMode } from "./part-043.ts";
import type { NotificationAction, NotificationDirection } from "./part-048.ts";
import type { PlaybackDirection } from "./part-050.ts";
import type { SanitizerConfig, SanitizerPresets } from "./part-052.ts";
import type { WellKnownDirectory } from "./part-055.ts";

export interface NotificationOptions {
	dir?: NotificationDirection;
	lang?: string;
	body?: string;
	navigate?: string | URL;
	tag?: string;
	image?: string | URL;
	icon?: string | URL;
	badge?: string | URL;
	vibrate?: number | Iterable<number>;
	timestamp?: number;
	renotify?: boolean;
	silent?: boolean | null;
	requireInteraction?: boolean;
	data?: unknown;
	actions?: Iterable<NotificationAction>;
}

export type NotificationPermission = "default" | "denied" | "granted";

export interface OTPCredentialRequestOptions {
	transport?: Iterable<OTPCredentialTransportType>;
}

export type OTPCredentialTransportType = "sms";

export interface ObservableEventListenerOptions {
	capture?: boolean;
	passive?: boolean;
}

export interface ObservableInspector {
	next?: Function;
	error?: Function;
	complete?: Function;
	subscribe?: Function;
	abort?: Function;
}

export interface OfflineAudioCompletionEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	renderedBuffer: AudioBuffer;
}

export interface OfflineAudioContextOptions {
	numberOfChannels?: number;
	length?: number | null;
	sampleRate: number;
	renderSizeHint?: AudioContextRenderSizeCategory | number;
}

export type OffscreenRenderingContextId = "2d" | "bitmaprenderer" | "webgl" | "webgl2" | "webgpu";

export interface OpenFilePickerOptions {
	types?: Iterable<FilePickerAcceptType>;
	excludeAcceptAllOption?: boolean;
	id?: string;
	startIn?: WellKnownDirectory | FileSystemHandle;
	multiple?: boolean;
}

export type OperationType = "token-request" | "send-redemption-record" | "token-redemption";

export interface OptionalEffectTiming {
	delay?: number;
	endDelay?: number;
	fill?: FillMode;
	iterationStart?: number;
	iterations?: number;
	duration?: number | string;
	direction?: PlaybackDirection;
	easing?: string;
	playbackRate?: number;
}

export type OpusApplication = "voip" | "audio" | "lowdelay";

export type OpusBitstreamFormat = "opus" | "ogg";

export interface OpusEncoderConfig {
	format?: OpusBitstreamFormat;
	signal?: OpusSignal;
	application?: OpusApplication;
	frameDuration?: number;
	complexity?: number;
	packetlossperc?: number;
	useinbandfec?: boolean;
	usedtx?: boolean;
}

export type OpusSignal = "auto" | "music" | "voice";

export type OrientationLockType = "any" | "natural" | "landscape" | "portrait" | "portrait-primary" | "portrait-secondary" | "landscape-primary" | "landscape-secondary";

export type OrientationSensorLocalCoordinateSystem = "device" | "screen";

export interface OrientationSensorOptions {
	frequency?: number;
	referenceFrame?: OrientationSensorLocalCoordinateSystem;
}

export type OrientationType = "portrait-primary" | "portrait-secondary" | "landscape-primary" | "landscape-secondary";

export interface OscillatorOptions {
	channelCount?: number;
	channelCountMode?: ChannelCountMode;
	channelInterpretation?: ChannelInterpretation;
	type?: OscillatorType;
	frequency?: number;
	detune?: number;
	periodicWave?: PeriodicWave;
}

export type OscillatorType = "sine" | "square" | "sawtooth" | "triangle" | "custom";

export type OverSampleType = "none" | "2x" | "4x";

export interface PageRevealEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	viewTransition?: ViewTransition | null;
}

export interface PageSwapEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	activation?: NavigationActivation | null;
	viewTransition?: ViewTransition | null;
}

export interface PageTransitionEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	persisted?: boolean;
}

export interface PannerOptions {
	channelCount?: number;
	channelCountMode?: ChannelCountMode;
	channelInterpretation?: ChannelInterpretation;
	panningModel?: PanningModelType;
	distanceModel?: DistanceModelType;
	positionX?: number;
	positionY?: number;
	positionZ?: number;
	orientationX?: number;
	orientationY?: number;
	orientationZ?: number;
	refDistance?: number;
	maxDistance?: number;
	rolloffFactor?: number;
	coneInnerAngle?: number;
	coneOuterAngle?: number;
	coneOuterGain?: number;
}

export type PanningModelType = "equalpower" | "HRTF";

export type ParityType = "none" | "even" | "odd";

export interface ParseHTMLUnsafeOptions {
	sanitizer?: Sanitizer | SanitizerConfig | SanitizerPresets;
}

export interface PasswordCredentialData {
	id: string | URL;
	name?: string | URL;
	iconURL?: string | URL;
	origin: string | URL;
	password: string | URL;
}

export interface PayerErrors {
	email?: string;
	name?: string;
	phone?: string;
}

export type PaymentComplete = "fail" | "success" | "unknown";

export interface PaymentCompleteDetails {
	data?: unknown;
}

export interface PaymentCredentialInstrument {
	displayName: string;
	icon: string;
	iconMustBeShown?: boolean;
	details?: string;
}

export interface PaymentCurrencyAmount {
	currency: string;
	value: string;
}

export type PaymentDelegation = "shippingAddress" | "payerName" | "payerPhone" | "payerEmail";

export interface PaymentDetailsInit {
	displayItems?: Iterable<PaymentItem>;
	shippingOptions?: Iterable<PaymentShippingOption>;
	modifiers?: Iterable<PaymentDetailsModifier>;
	id?: string;
	total: PaymentItem;
}

export interface PaymentDetailsModifier {
	supportedMethods: string;
	total?: PaymentItem;
	additionalDisplayItems?: Iterable<PaymentItem>;
	data?: unknown;
}

export interface PaymentEntityLogo {
	url: string;
	label: string;
}

export interface PaymentItem {
	label: string;
	amount: PaymentCurrencyAmount;
	pending?: boolean;
}

export interface PaymentMethodChangeEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	methodName?: string;
	methodDetails?: unknown;
}

export interface PaymentMethodData {
	supportedMethods: string;
	data?: unknown;
}

export interface PaymentOptions {
	requestPayerName?: boolean;
	requestBillingAddress?: boolean;
	requestPayerEmail?: boolean;
	requestPayerPhone?: boolean;
	requestShipping?: boolean;
	shippingType?: PaymentShippingType;
}

export interface PaymentRequestDetailsUpdate {
	error?: string;
	total?: PaymentCurrencyAmount;
	modifiers?: Iterable<PaymentDetailsModifier>;
	shippingOptions?: Iterable<PaymentShippingOption>;
	paymentMethodErrors?: unknown;
	shippingAddressErrors?: AddressErrors;
}

export interface PaymentRequestEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	topOrigin?: string | URL;
	paymentRequestOrigin?: string | URL;
	paymentRequestId?: string;
	methodData?: Iterable<PaymentMethodData>;
	total?: PaymentCurrencyAmount;
	modifiers?: Iterable<PaymentDetailsModifier>;
	paymentOptions?: PaymentOptions;
	shippingOptions?: Iterable<PaymentShippingOption>;
}

export interface PaymentRequestUpdateEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
}

export interface PaymentShippingOption {
	id: string;
	label: string;
	amount: PaymentCurrencyAmount;
	selected?: boolean;
}

export type PaymentShippingType = "shipping" | "delivery" | "pickup";

export interface PaymentValidationErrors {
	payer?: PayerErrors;
	shippingAddress?: AddressErrors;
	error?: string;
	paymentMethod?: unknown;
}

export interface PerformanceMarkOptions {
	detail?: unknown;
	startTime?: number;
}

export interface PerformanceMeasureOptions {
	detail?: unknown;
	start?: string | number;
	duration?: number;
	end?: string | number;
}

export interface PerformanceObserverInit {
	entryTypes?: Iterable<string>;
	type?: string;
	buffered?: boolean;
	durationThreshold?: number;
}

export type PerformancePreference = "auto" | "speed" | "capability";

export type PerformanceTimingConfidenceValue = "high" | "low";

export interface PeriodicSyncEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	tag: string;
}

export interface PeriodicWaveConstraints {
	disableNormalization?: boolean;
}

export interface PeriodicWaveOptions {
	disableNormalization?: boolean;
	real?: Iterable<number>;
	imag?: Iterable<number>;
}

export type PermissionState = "granted" | "denied" | "prompt";

