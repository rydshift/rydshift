// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { BackgroundFetchRegistration, CSSNumericValue } from "./part-013.ts";
import type { CSSAnimation } from "./part-017.ts";
import type { AudioBuffer } from "./part-036.ts";
import type { AacEncoderConfig } from "./part-039.ts";
import type { BitrateMode, BrowserBoundSignature, ChannelCountMode, ChannelInterpretation } from "./part-041.ts";
import type { CredentialPropertiesOutput } from "./part-042.ts";
import type { FlacEncoderConfig } from "./part-043.ts";
import type { HMACGetSecretInput, HMACGetSecretOutput } from "./part-045.ts";
import type { ImageResource } from "./part-046.ts";
import type { OpusEncoderConfig, PaymentCredentialInstrument, PaymentCurrencyAmount, PaymentEntityLogo } from "./part-049.ts";
import type { PublicKeyCredentialParameters } from "./part-050.ts";

export interface AnimationEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	animationName?: string;
	elapsedTime?: number;
	pseudoElement?: string;
	animation?: CSSAnimation | null;
}

export type AnimationPlayState = "idle" | "running" | "paused" | "finished";

export interface AnimationPlaybackEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	currentTime?: number | CSSNumericValue | null;
	timelineTime?: number | CSSNumericValue | null;
}

export type AnimationReplaceState = "active" | "removed" | "persisted";

export type AppBannerPromptOutcome = "accepted" | "dismissed";

export type AppendMode = "segments" | "sequence";

export interface AriaNotificationOptions {
	priority?: AriaNotifyPriority;
}

export type AriaNotifyPriority = "normal" | "high";

export interface AssignedNodesOptions {
	flatten?: boolean;
}

export interface AudioBufferOptions {
	numberOfChannels?: number;
	length: number;
	sampleRate: number;
}

export interface AudioBufferSourceOptions {
	buffer?: AudioBuffer | null;
	detune?: number;
	loop?: boolean;
	loopEnd?: number;
	loopStart?: number;
	playbackRate?: number;
}

export interface AudioConfiguration {
	contentType: string;
	channels?: string;
	bitrate?: number;
	samplerate?: number;
	spatialRendering?: boolean;
}

export type AudioContextLatencyCategory = "balanced" | "interactive" | "playback";

export interface AudioContextOptions {
	latencyHint?: AudioContextLatencyCategory | number;
	sampleRate?: number;
	sinkId?: string | AudioSinkOptions;
	renderSizeHint?: AudioContextRenderSizeCategory | number;
}

export type AudioContextRenderSizeCategory = "default" | "hardware";

export type AudioContextState = "suspended" | "running" | "closed" | "interrupted";

export interface AudioDataCopyToOptions {
	planeIndex: number;
	frameOffset?: number;
	frameCount?: number;
	format?: AudioSampleFormat;
}

export interface AudioDataInit {
	format: AudioSampleFormat;
	sampleRate: number;
	numberOfFrames: number;
	numberOfChannels: number;
	timestamp: number;
	data: ArrayBufferLike | ArrayBufferView;
	transfer?: Iterable<unknown>;
}

export interface AudioDecoderConfig {
	codec: string;
	sampleRate: number;
	numberOfChannels: number;
	description?: ArrayBufferLike | ArrayBufferView;
}

export interface AudioDecoderInit {
	output: Function;
	error: Function;
}

export interface AudioDecoderSupport {
	supported?: boolean;
	config?: AudioDecoderConfig;
}

export interface AudioEncoderConfig {
	codec: string;
	sampleRate: number;
	numberOfChannels: number;
	bitrate?: number;
	bitrateMode?: BitrateMode;
	aac?: AacEncoderConfig;
	flac?: FlacEncoderConfig;
	opus?: OpusEncoderConfig;
}

export interface AudioEncoderInit {
	output: Function;
	error: Function;
}

export interface AudioEncoderSupport {
	supported?: boolean;
	config?: AudioEncoderConfig;
}

export interface AudioNodeOptions {
	channelCount?: number;
	channelCountMode?: ChannelCountMode;
	channelInterpretation?: ChannelInterpretation;
}

export interface AudioOutputOptions {
	deviceId?: string;
}

export interface AudioProcessingEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	playbackTime: number;
	inputBuffer: AudioBuffer;
	outputBuffer: AudioBuffer;
}

export type AudioSampleFormat = "u8" | "s16" | "s32" | "f32" | "u8-planar" | "s16-planar" | "s32-planar" | "f32-planar";

export type AudioSelectionPreferenceEnum = "preferred";

export type AudioSessionType = "auto" | "playback" | "transient" | "transient-solo" | "ambient" | "play-and-record";

export interface AudioSinkOptions {
	type: AudioSinkType;
}

export type AudioSinkType = "none";

export interface AudioTimestamp {
	contextTime?: number;
	performanceTime?: number;
}

export interface AudioWorkletNodeOptions {
	channelCount?: number;
	channelCountMode?: ChannelCountMode;
	channelInterpretation?: ChannelInterpretation;
	numberOfInputs?: number;
	numberOfOutputs?: number;
	outputChannelCount?: Iterable<number>;
	parameterData?: Record<string, number>;
	processorOptions?: unknown;
}

export interface AuthenticationExtensionsClientInputs {
	appid?: string;
	appidExclude?: string;
	credProps?: boolean;
	prf?: AuthenticationExtensionsPRFInputs;
	largeBlob?: AuthenticationExtensionsLargeBlobInputs;
	remoteClientDataJSON?: string;
	payment?: AuthenticationExtensionsPaymentInputs;
	credentialProtectionPolicy?: string;
	enforceCredentialProtectionPolicy?: boolean;
	credBlob?: ArrayBuffer;
	getCredBlob?: boolean;
	minPinLength?: boolean;
	pinComplexityPolicy?: boolean;
	hmacCreateSecret?: boolean;
	hmacGetSecret?: HMACGetSecretInput;
}

export interface AuthenticationExtensionsClientInputsJSON {
	appid?: string;
	appidExclude?: string;
	credProps?: boolean;
	prf?: AuthenticationExtensionsPRFInputsJSON;
	largeBlob?: AuthenticationExtensionsLargeBlobInputsJSON;
	remoteClientDataJSON?: string;
}

export interface AuthenticationExtensionsClientOutputs {
	appid?: boolean;
	appidExclude?: boolean;
	credProps?: CredentialPropertiesOutput;
	prf?: AuthenticationExtensionsPRFOutputs;
	largeBlob?: AuthenticationExtensionsLargeBlobOutputs;
	remoteClientDataJSON?: boolean;
	payment?: AuthenticationExtensionsPaymentOutputs;
	credBlob?: boolean;
	getCredBlob?: ArrayBuffer;
	hmacCreateSecret?: boolean;
	hmacGetSecret?: HMACGetSecretOutput;
}

export interface AuthenticationExtensionsLargeBlobInputs {
	support?: string;
	read?: boolean;
	write?: ArrayBuffer | ArrayBufferView;
}

export interface AuthenticationExtensionsLargeBlobInputsJSON {
	support?: string;
	read?: boolean;
	write?: string;
}

export interface AuthenticationExtensionsLargeBlobOutputs {
	supported?: boolean;
	blob?: ArrayBuffer;
	written?: boolean;
}

export interface AuthenticationExtensionsPRFInputs {
	eval?: AuthenticationExtensionsPRFValues;
	evalByCredential?: Record<string, AuthenticationExtensionsPRFValues>;
}

export interface AuthenticationExtensionsPRFInputsJSON {
	eval?: AuthenticationExtensionsPRFValuesJSON;
	evalByCredential?: Record<string, AuthenticationExtensionsPRFValuesJSON>;
}

export interface AuthenticationExtensionsPRFOutputs {
	enabled?: boolean;
	results?: AuthenticationExtensionsPRFValues;
}

export interface AuthenticationExtensionsPRFValues {
	first: ArrayBuffer | ArrayBufferView;
	second?: ArrayBuffer | ArrayBufferView;
}

export interface AuthenticationExtensionsPRFValuesJSON {
	first: string;
	second?: string;
}

export interface AuthenticationExtensionsPaymentInputs {
	isPayment?: boolean;
	browserBoundPubKeyCredParams?: Iterable<PublicKeyCredentialParameters>;
	rpId?: string;
	topOrigin?: string;
	payeeName?: string;
	payeeOrigin?: string;
	paymentEntitiesLogos?: Iterable<PaymentEntityLogo>;
	total?: PaymentCurrencyAmount;
	instrument?: PaymentCredentialInstrument;
}

export interface AuthenticationExtensionsPaymentOutputs {
	browserBoundSignature?: BrowserBoundSignature;
}

export interface AuthenticatorSelectionCriteria {
	authenticatorAttachment?: string;
	residentKey?: string;
	requireResidentKey?: boolean;
	userVerification?: string;
}

export type AutoKeyword = "auto";

export type AutomationRate = "a-rate" | "k-rate";

export type AutoplayPolicy = "allowed" | "allowed-muted" | "disallowed";

export type AutoplayPolicyMediaType = "mediaelement" | "audiocontext";

export type Availability = "unavailable" | "downloadable" | "downloading" | "available";

export type AvailabilityStatus = "unavailable" | "downloadable" | "downloading" | "available";

export type AvcBitstreamFormat = "annexb" | "avc";

export interface AvcEncoderConfig {
	format?: AvcBitstreamFormat;
}

export interface BackgroundBlur {
	enabled: boolean;
}

export interface BackgroundFetchEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	registration: BackgroundFetchRegistration;
}

export type BackgroundFetchFailureReason = "" | "aborted" | "bad-status" | "fetch-error" | "quota-exceeded" | "download-total-exceeded";

export interface BackgroundFetchOptions {
	icons?: Iterable<ImageResource>;
	title?: string;
	downloadTotal?: number;
}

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

