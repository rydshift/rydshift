// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { EventTarget } from "./part-008.ts";
import type { Window } from "./part-020.ts";
import type { InputDeviceCapabilities } from "./part-022.ts";
import type { Notification, PictureInPictureWindow, PointerEvent } from "./part-025.ts";
import type { PresentationConnection, PushSubscription } from "./part-026.ts";
import type { URL } from "./part-029.ts";
import type { AppBannerPromptOutcome, AuthenticationExtensionsClientInputs, AuthenticationExtensionsClientInputsJSON, AuthenticatorSelectionCriteria } from "./part-040.ts";
import type { FillLightMode } from "./part-043.ts";
import type { MediaSettingsRange } from "./part-047.ts";
import type { OperationType } from "./part-049.ts";
import type { PushSubscriptionKeys } from "./part-051.ts";
import type { RedEyeReduction, RefreshPolicy } from "./part-052.ts";
import type { TokenVersion } from "./part-053.ts";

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

export interface PhotoCapabilities {
	redEyeReduction?: RedEyeReduction;
	imageHeight?: MediaSettingsRange;
	imageWidth?: MediaSettingsRange;
	fillLightMode?: Iterable<FillLightMode>;
}

export interface PhotoSettings {
	fillLightMode?: FillLightMode;
	imageHeight?: number;
	imageWidth?: number;
	redEyeReduction?: boolean;
}

export interface PictureInPictureEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	pictureInPictureWindow: PictureInPictureWindow;
}

export interface PlaneLayout {
	offset: number;
	stride: number;
}

export type PlaybackDirection = "normal" | "reverse" | "alternate" | "alternate-reverse";

export interface Point2D {
	x?: number;
	y?: number;
}

export interface PointerEventInit {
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
	pointerId?: number;
	width?: number;
	height?: number;
	pressure?: number;
	tangentialPressure?: number;
	tiltX?: number;
	tiltY?: number;
	twist?: number;
	altitudeAngle?: number;
	azimuthAngle?: number;
	pointerType?: string;
	isPrimary?: boolean;
	persistentDeviceId?: number;
	coalescedEvents?: Iterable<PointerEvent>;
	predictedEvents?: Iterable<PointerEvent>;
}

export interface PointerLockOptions {
	unadjustedMovement?: boolean;
}

export interface PopStateEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	state?: unknown;
	hasUAVisualTransition?: boolean;
}

export type PositionAlignSetting = "line-left" | "center" | "line-right" | "auto";

export interface PositionOptions {
	enableHighAccuracy?: boolean;
	timeout?: number;
	maximumAge?: number;
}

export type PredefinedColorSpace = "srgb" | "srgb-linear" | "display-p3" | "display-p3-linear";

export type PremultiplyAlpha = "none" | "premultiply" | "default";

export interface PresentationConnectionAvailableEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	connection: PresentationConnection;
}

export interface PresentationConnectionCloseEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	reason: PresentationConnectionCloseReason;
	message?: string;
}

export type PresentationConnectionCloseReason = "error" | "closed" | "wentaway";

export type PresentationConnectionState = "connecting" | "connected" | "closed" | "terminated";

export type PresentationStyle = "unspecified" | "inline" | "attachment";

export interface PressureObserverOptions {
	sampleInterval?: number;
}

export type PressureSource = "cpu";

export type PressureState = "nominal" | "fair" | "serious" | "critical";

export interface PrivateToken {
	version: TokenVersion;
	operation: OperationType;
	refreshPolicy?: RefreshPolicy;
	issuers?: Iterable<string | URL>;
}

export interface ProfilerFrame {
	name: string;
	resourceId?: number;
	line?: number;
	column?: number;
}

export interface ProfilerInitOptions {
	sampleInterval: number;
	maxBufferSize: number;
}

export interface ProfilerSample {
	timestamp: number;
	stackId?: number;
}

export interface ProfilerStack {
	parentId?: number;
	frameId: number;
}

export interface ProfilerTrace {
	resources: Iterable<string>;
	frames: Iterable<ProfilerFrame>;
	stacks: Iterable<ProfilerStack>;
	samples: Iterable<ProfilerSample>;
}

export interface ProgressEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	lengthComputable?: boolean;
	loaded?: number;
	total?: number;
}

export interface PromiseRejectionEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	promise: unknown;
	reason?: unknown;
}

export interface PromptResponseObject {
	userChoice?: AppBannerPromptOutcome;
}

export interface PropertyDefinition {
	name: string;
	syntax?: string;
	inherits?: boolean;
	initialValue?: string;
}

export interface PublicKeyCredentialCreationOptions {
	rp: PublicKeyCredentialRpEntity;
	user: PublicKeyCredentialUserEntity;
	challenge: ArrayBuffer | ArrayBufferView;
	pubKeyCredParams: Iterable<PublicKeyCredentialParameters>;
	timeout?: number;
	excludeCredentials?: Iterable<PublicKeyCredentialDescriptor>;
	authenticatorSelection?: AuthenticatorSelectionCriteria;
	hints?: Iterable<string>;
	attestation?: string;
	attestationFormats?: Iterable<string>;
	extensions?: AuthenticationExtensionsClientInputs;
}

export interface PublicKeyCredentialCreationOptionsJSON {
	rp: PublicKeyCredentialRpEntity;
	user: PublicKeyCredentialUserEntityJSON;
	challenge: string;
	pubKeyCredParams: Iterable<PublicKeyCredentialParameters>;
	timeout?: number;
	excludeCredentials?: Iterable<PublicKeyCredentialDescriptorJSON>;
	authenticatorSelection?: AuthenticatorSelectionCriteria;
	hints?: Iterable<string>;
	attestation?: string;
	attestationFormats?: Iterable<string>;
	extensions?: AuthenticationExtensionsClientInputsJSON;
}

export interface PublicKeyCredentialDescriptor {
	type: string;
	id: ArrayBuffer | ArrayBufferView;
	transports?: Iterable<string>;
}

export interface PublicKeyCredentialDescriptorJSON {
	type: string;
	id: string;
	transports?: Iterable<string>;
}

export interface PublicKeyCredentialEntity {
	name: string;
}

export interface PublicKeyCredentialParameters {
	type: string;
	alg: number;
}

export interface PublicKeyCredentialRequestOptions {
	challenge: ArrayBuffer | ArrayBufferView;
	timeout?: number;
	rpId?: string;
	allowCredentials?: Iterable<PublicKeyCredentialDescriptor>;
	userVerification?: string;
	hints?: Iterable<string>;
	extensions?: AuthenticationExtensionsClientInputs;
}

export interface PublicKeyCredentialRequestOptionsJSON {
	challenge: string;
	timeout?: number;
	rpId?: string;
	allowCredentials?: Iterable<PublicKeyCredentialDescriptorJSON>;
	userVerification?: string;
	hints?: Iterable<string>;
	extensions?: AuthenticationExtensionsClientInputsJSON;
}

export interface PublicKeyCredentialRpEntity {
	name: string;
	id?: string;
}

export interface PublicKeyCredentialUserEntity {
	name: string;
	id: ArrayBuffer | ArrayBufferView;
	displayName: string;
}

export interface PublicKeyCredentialUserEntityJSON {
	id: string;
	name: string;
	displayName: string;
}

export type PushEncryptionKeyName = "p256dh" | "auth";

export interface PushEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	data?: ArrayBuffer | ArrayBufferView | string | URL | null;
	notification?: Notification | null;
}

export interface PushSubscriptionChangeEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	newSubscription?: PushSubscription;
	oldSubscription?: PushSubscription;
}

export interface PushSubscriptionJSON {
	endpoint?: string;
	expirationTime?: number | null;
	keys?: PushSubscriptionKeys;
}

