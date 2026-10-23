// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Blob } from "./part-000.ts";
import type { ContactAddress } from "./part-004.ts";
import type { AbortSignal } from "./part-008.ts";
import type { DOMRectReadOnly, FileSystemHandle } from "./part-013.ts";
import type { HTMLFormElement } from "./part-017.ts";
import type { Window } from "./part-020.ts";
import type { CaptureController } from "./part-027.ts";
import type { ReadableStream } from "./part-028.ts";
import type { URL, URLSearchParams } from "./part-029.ts";
import type { AudioBuffer } from "./part-031.ts";
import type { CryptoKey } from "./part-033.ts";
import type { FormData } from "./part-039.ts";
import type { AudioSelectionPreferenceEnum } from "./part-040.ts";
import type { BarcodeFormat, ChannelCountMode, ChannelInterpretation } from "./part-041.ts";
import type { FederatedCredentialInit, FederatedCredentialRequestOptions, FileSystemPermissionMode } from "./part-043.ts";
import type { IPAddressSpace, IdentityCredentialRequestOptions, ImageResource } from "./part-046.ts";
import type { MediaTrackConstraints, MonitorTypeSurfacesEnum } from "./part-048.ts";
import type { OTPCredentialRequestOptions, PasswordCredentialData } from "./part-049.ts";
import type { Point2D, PrivateToken, PublicKeyCredentialCreationOptions, PublicKeyCredentialRequestOptions } from "./part-050.ts";
import type { ReferrerPolicy, RequestCache, RequestCredentials, RequestDuplex, RequestMode, RequestPriority, RequestRedirect, SelfCapturePreferenceEnum } from "./part-052.ts";
import type { SurfaceSwitchingPreferenceEnum, SystemAudioPreferenceEnum } from "./part-053.ts";
import type { WellKnownDirectory, WindowAudioPreferenceEnum } from "./part-055.ts";

export interface ConstrainDoubleRange {
	max?: number;
	min?: number;
	exact?: number;
	ideal?: number;
}

export interface ConstrainPoint2DParameters {
	exact?: Iterable<Point2D>;
	ideal?: Iterable<Point2D>;
}

export interface ConstrainULongRange {
	max?: number;
	min?: number;
	exact?: number;
	ideal?: number;
}

export interface ContactInfo {
	address?: Iterable<ContactAddress>;
	email?: Iterable<string>;
	icon?: Iterable<Blob>;
	name?: Iterable<string>;
	tel?: Iterable<string>;
}

export type ContactProperty = "address" | "email" | "icon" | "name" | "tel";

export interface ContactsSelectOptions {
	multiple?: boolean;
}

export type ContentCategory = "" | "homepage" | "article" | "video" | "audio";

export interface ContentDescription {
	id: string;
	title: string;
	description: string;
	category?: ContentCategory;
	icons?: Iterable<ImageResource>;
	url: string;
}

export interface ContentIndexEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	id: string;
}

export interface ContentVisibilityAutoStateChangeEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	skipped?: boolean;
}

export interface ConvolverOptions {
	channelCount?: number;
	channelCountMode?: ChannelCountMode;
	channelInterpretation?: ChannelInterpretation;
	buffer?: AudioBuffer | null;
	disableNormalization?: boolean;
}

export interface CookieChangeEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	changed?: Iterable<CookieListItem>;
	deleted?: Iterable<CookieListItem>;
}

export interface CookieInit {
	name: string | URL;
	value: string | URL;
	expires?: number | null;
	domain?: string | URL | null;
	path?: string | URL;
	sameSite?: CookieSameSite;
	partitioned?: boolean;
	maxAge?: number | null;
}

export interface CookieListItem {
	name?: string;
	value?: string;
}

export type CookieSameSite = "strict" | "lax" | "none";

export interface CookieStoreDeleteOptions {
	name: string | URL;
	domain?: string | URL | null;
	path?: string | URL;
	partitioned?: boolean;
}

export interface CookieStoreGetOptions {
	name?: string;
	url?: string;
}

export interface CredentialCreationOptions {
	mediation?: CredentialMediationRequirement;
	signal?: AbortSignal;
	password?: PasswordCredentialData | HTMLFormElement;
	federated?: FederatedCredentialInit;
	digital?: DigitalCredentialCreationOptions;
	publicKey?: PublicKeyCredentialCreationOptions;
}

export type CredentialMediationRequirement = "silent" | "optional" | "conditional" | "required";

export interface CredentialPropertiesOutput {
	rk?: boolean;
}

export interface CredentialRequestOptions {
	mediation?: CredentialMediationRequirement;
	uiMode?: string;
	signal?: AbortSignal;
	password?: boolean;
	federated?: FederatedCredentialRequestOptions;
	digital?: DigitalCredentialRequestOptions;
	identity?: IdentityCredentialRequestOptions;
	otp?: OTPCredentialRequestOptions;
	publicKey?: PublicKeyCredentialRequestOptions;
}

export interface CryptoKeyPair {
	publicKey?: CryptoKey;
	privateKey?: CryptoKey;
}

export interface CurrentUserDetailsOptions {
	rpId: string;
	userId: string;
	name: string;
	displayName: string;
}

export interface CustomEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	detail?: unknown;
}

export interface DOMMatrix2DInit {
	a?: number;
	b?: number;
	c?: number;
	d?: number;
	e?: number;
	f?: number;
	m11?: number;
	m12?: number;
	m21?: number;
	m22?: number;
	m41?: number;
	m42?: number;
}

export interface DOMMatrixInit {
	a?: number;
	b?: number;
	c?: number;
	d?: number;
	e?: number;
	f?: number;
	m11?: number;
	m12?: number;
	m21?: number;
	m22?: number;
	m41?: number;
	m42?: number;
	m13?: number;
	m14?: number;
	m23?: number;
	m24?: number;
	m31?: number;
	m32?: number;
	m33?: number;
	m34?: number;
	m43?: number;
	m44?: number;
	is2D?: boolean;
}

export type DOMParserSupportedType = "text/html" | "text/xml" | "application/xml" | "application/xhtml+xml" | "image/svg+xml";

export interface DOMPointInit {
	x?: number;
	y?: number;
	z?: number;
	w?: number;
}

export interface DOMQuadInit {
	p1?: DOMPointInit;
	p2?: DOMPointInit;
	p3?: DOMPointInit;
	p4?: DOMPointInit;
}

export interface DOMRectInit {
	x?: number;
	y?: number;
	width?: number;
	height?: number;
}

export interface DeferredRequestInit {
	method?: string;
	headers?: Iterable<Iterable<string>> | Record<string, string>;
	body?: ReadableStream | Blob | ArrayBuffer | ArrayBufferView | FormData | URLSearchParams | string | URL | null;
	referrer?: string | URL;
	referrerPolicy?: ReferrerPolicy;
	mode?: RequestMode;
	credentials?: RequestCredentials;
	cache?: RequestCache;
	redirect?: RequestRedirect;
	integrity?: string;
	keepalive?: boolean;
	signal?: AbortSignal | null;
	duplex?: RequestDuplex;
	priority?: RequestPriority;
	window?: unknown;
	targetAddressSpace?: IPAddressSpace;
	privateToken?: PrivateToken;
	activateAfter?: number;
}

export interface DelayOptions {
	channelCount?: number;
	channelCountMode?: ChannelCountMode;
	channelInterpretation?: ChannelInterpretation;
	maxDelayTime?: number;
	delayTime?: number;
}

export interface DetectedBarcode {
	boundingBox: DOMRectReadOnly;
	rawValue: string;
	format: BarcodeFormat;
	cornerPoints: Iterable<Point2D>;
}

export interface DeviceMotionEventAccelerationInit {
	x?: number | null;
	y?: number | null;
	z?: number | null;
}

export interface DeviceMotionEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	acceleration?: DeviceMotionEventAccelerationInit;
	accelerationIncludingGravity?: DeviceMotionEventAccelerationInit;
	rotationRate?: DeviceMotionEventRotationRateInit;
	interval?: number;
}

export interface DeviceMotionEventRotationRateInit {
	alpha?: number | null;
	beta?: number | null;
	gamma?: number | null;
}

export interface DeviceOrientationEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	alpha?: number | null;
	beta?: number | null;
	gamma?: number | null;
	absolute?: boolean;
}

export type DevicePostureType = "continuous" | "folded";

export interface DigitalCredentialCreateRequest {
	protocol: string;
	data: unknown;
}

export interface DigitalCredentialCreationOptions {
	requests: Iterable<DigitalCredentialCreateRequest>;
}

export interface DigitalCredentialGetRequest {
	protocol: string;
	data: unknown;
}

export type DigitalCredentialIssuanceProtocol = "openid4vci-v1";

export type DigitalCredentialPresentationProtocol = "openid4vp-v1-unsigned" | "openid4vp-v1-signed" | "openid4vp-v1-multisigned" | "org-iso-mdoc";

export interface DigitalCredentialRequestOptions {
	requests: Iterable<DigitalCredentialGetRequest>;
}

export type DirectionSetting = "" | "rl" | "lr";

export interface DirectoryPickerOptions {
	id?: string;
	startIn?: WellKnownDirectory | FileSystemHandle;
	mode?: FileSystemPermissionMode;
}

export interface DisplayMediaStreamOptions {
	video?: boolean | MediaTrackConstraints;
	audio?: boolean | MediaTrackConstraints;
	controller?: CaptureController;
	selfBrowserSurface?: SelfCapturePreferenceEnum;
	systemAudio?: SystemAudioPreferenceEnum;
	windowAudio?: WindowAudioPreferenceEnum;
	surfaceSwitching?: SurfaceSwitchingPreferenceEnum;
	monitorTypeSurfaces?: MonitorTypeSurfacesEnum;
	audioSelection?: AudioSelectionPreferenceEnum;
}

export type DistanceModelType = "linear" | "inverse" | "exponential";

export interface DocumentPictureInPictureEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	window: Window;
}

export interface DocumentPictureInPictureOptions {
	width?: number;
	height?: number;
	disallowReturnToOpener?: boolean;
	preferInitialWindowPlacement?: boolean;
}

export type DocumentReadyState = "loading" | "interactive" | "complete";

export interface DocumentTimelineOptions {
	originTime?: number;
}

