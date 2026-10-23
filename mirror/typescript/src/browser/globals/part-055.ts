// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Blob } from "./part-000.ts";
import type { CSSKeywordValue, CSSNumericValue } from "./part-006.ts";
import type { EventTarget } from "./part-008.ts";
import type { Element } from "./part-010.ts";
import type { DOMPointReadOnly, DOMRect } from "./part-013.ts";
import type { Window } from "./part-020.ts";
import type { ImageBitmap } from "./part-021.ts";
import type { InputDeviceCapabilities, Worker } from "./part-022.ts";
import type { URL } from "./part-029.ts";
import type { WebTransportSendGroup, XRFrame, XRSession, XRSpace } from "./part-037.ts";
import type { XRInputSource, XRLayer, XRRay, XRRigidTransform } from "./part-038.ts";
import type { AlphaOption, BackgroundBlur } from "./part-040.ts";
import type { ChannelCountMode, ChannelInterpretation } from "./part-041.ts";
import type { DOMRectInit } from "./part-042.ts";
import type { OverSampleType } from "./part-049.ts";
import type { RTCRtpScriptTransformType } from "./part-051.ts";
import type { ReadableStreamType, RequestCredentials, ScrollAxis, Segment } from "./part-052.ts";
import type { XRTextureType } from "./part-056.ts";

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

export interface WebGLContextEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	statusMessage?: string;
}

export type WebGLPowerPreference = "default" | "low-power" | "high-performance";

export interface WebTransportCloseInfo {
	closeCode?: number;
	reason?: string;
}

export type WebTransportCongestionControl = "default" | "throughput" | "low-latency";

export interface WebTransportConnectionStats {
	bytesSent?: number;
	bytesSentOverhead?: number;
	bytesAcknowledged?: number;
	packetsSent?: number;
	bytesLost?: number;
	packetsLost?: number;
	bytesReceived?: number;
	packetsReceived?: number;
	smoothedRtt?: number;
	rttVariation?: number;
	minRtt?: number;
	datagrams: WebTransportDatagramStats;
	estimatedSendRate?: number | null;
	atSendCapacity?: boolean;
}

export interface WebTransportDatagramStats {
	droppedIncoming?: number;
	expiredIncoming?: number;
	expiredOutgoing?: number;
	lostOutgoing?: number;
}

export interface WebTransportErrorOptions {
	source?: WebTransportErrorSource;
	streamErrorCode?: number | null;
}

export type WebTransportErrorSource = "stream" | "session";

export interface WebTransportHash {
	algorithm: string;
	value: ArrayBuffer | ArrayBufferView;
}

export interface WebTransportOptions {
	allowPooling?: boolean;
	requireUnreliable?: boolean;
	headers?: Iterable<Iterable<string>> | Record<string, string>;
	serverCertificateHashes?: Iterable<WebTransportHash>;
	congestionControl?: WebTransportCongestionControl;
	anticipatedConcurrentIncomingUnidirectionalStreams?: number | null;
	anticipatedConcurrentIncomingBidirectionalStreams?: number | null;
	protocols?: Iterable<string>;
	datagramsReadableType?: ReadableStreamType;
}

export interface WebTransportReceiveStreamStats {
	bytesReceived?: number;
	bytesRead?: number;
}

export type WebTransportReliabilityMode = "pending" | "reliable-only" | "supports-unreliable";

export interface WebTransportSendOptions {
	sendGroup?: WebTransportSendGroup | null;
	sendOrder?: number;
}

export interface WebTransportSendStreamOptions {
	sendGroup?: WebTransportSendGroup | null;
	sendOrder?: number;
	waitUntilAvailable?: boolean;
}

export interface WebTransportSendStreamStats {
	bytesWritten?: number;
	bytesSent?: number;
	bytesAcknowledged?: number;
}

export type WellKnownDirectory = "desktop" | "documents" | "downloads" | "music" | "pictures" | "videos";

export interface WheelEventInit {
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
	deltaX?: number;
	deltaY?: number;
	deltaZ?: number;
	deltaMode?: number;
	momentum?: boolean;
}

export type WindowAudioPreferenceEnum = "system" | "window" | "exclude";

export interface WindowControlsOverlayGeometryChangeEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	titlebarAreaRect: DOMRect;
	visible?: boolean;
}

export interface WindowPostMessageOptions {
	transfer?: Iterable<unknown>;
	targetOrigin?: string | URL;
}

export interface WorkerAndParameters {
	worker: Worker;
	type?: RTCRtpScriptTransformType;
}

export interface WorkerOptions {
	name?: string;
	type?: WorkerType;
	credentials?: RequestCredentials;
}

export type WorkerType = "classic" | "module";

export interface WorkletOptions {
	credentials?: RequestCredentials;
}

export type WriteCommandType = "write" | "seek" | "truncate";

export interface WriteParams {
	type: WriteCommandType;
	size?: number | null;
	position?: number | null;
	data?: ArrayBuffer | ArrayBufferView | Blob | string | URL | null;
}

export type XMLHttpRequestResponseType = "" | "arraybuffer" | "blob" | "document" | "json" | "text";

export interface XRCubeLayerInit {
	space: XRSpace;
	textureType?: XRTextureType;
	colorFormat?: number;
	depthFormat?: number | null;
	mipLevels?: number;
	viewPixelWidth: number;
	viewPixelHeight: number;
	layout?: XRLayerLayout;
	isStatic?: boolean;
	clearOnAccess?: boolean;
	orientation?: DOMPointReadOnly | null;
}

export interface XRCylinderLayerInit {
	space: XRSpace;
	textureType?: XRTextureType;
	colorFormat?: number;
	depthFormat?: number | null;
	mipLevels?: number;
	viewPixelWidth: number;
	viewPixelHeight: number;
	layout?: XRLayerLayout;
	isStatic?: boolean;
	clearOnAccess?: boolean;
	transform?: XRRigidTransform | null;
	radius?: number;
	centralAngle?: number;
	aspectRatio?: number;
}

export interface XRDOMOverlayInit {
	root: Element;
}

export interface XRDOMOverlayState {
	type?: XRDOMOverlayType;
}

export type XRDOMOverlayType = "screen" | "floating" | "head-locked";

export type XRDepthDataFormat = "luminance-alpha" | "float32" | "unsigned-short";

export interface XRDepthStateInit {
	usagePreference: Iterable<XRDepthUsage>;
	dataFormatPreference: Iterable<XRDepthDataFormat>;
	depthTypeRequest?: Iterable<XRDepthType>;
	matchDepthView?: boolean;
}

export type XRDepthType = "raw" | "smooth";

export type XRDepthUsage = "cpu-optimized" | "gpu-optimized";

export type XREnvironmentBlendMode = "opaque" | "alpha-blend" | "additive";

export interface XREquirectLayerInit {
	space: XRSpace;
	textureType?: XRTextureType;
	colorFormat?: number;
	depthFormat?: number | null;
	mipLevels?: number;
	viewPixelWidth: number;
	viewPixelHeight: number;
	layout?: XRLayerLayout;
	isStatic?: boolean;
	clearOnAccess?: boolean;
	transform?: XRRigidTransform | null;
	radius?: number;
	centralHorizontalAngle?: number;
	upperVerticalAngle?: number;
	lowerVerticalAngle?: number;
}

export type XREye = "none" | "left" | "right";

export type XRHandJoint = "wrist" | "thumb-metacarpal" | "thumb-phalanx-proximal" | "thumb-phalanx-distal" | "thumb-tip" | "index-finger-metacarpal" | "index-finger-phalanx-proximal" | "index-finger-phalanx-intermediate" | "index-finger-phalanx-distal" | "index-finger-tip" | "middle-finger-metacarpal" | "middle-finger-phalanx-proximal" | "middle-finger-phalanx-intermediate" | "middle-finger-phalanx-distal" | "middle-finger-tip" | "ring-finger-metacarpal" | "ring-finger-phalanx-proximal" | "ring-finger-phalanx-intermediate" | "ring-finger-phalanx-distal" | "ring-finger-tip" | "pinky-finger-metacarpal" | "pinky-finger-phalanx-proximal" | "pinky-finger-phalanx-intermediate" | "pinky-finger-phalanx-distal" | "pinky-finger-tip";

export type XRHandedness = "none" | "left" | "right";

export interface XRHitTestOptionsInit {
	space: XRSpace;
	entityTypes?: Iterable<XRHitTestTrackableType>;
	offsetRay?: XRRay;
}

export type XRHitTestTrackableType = "point" | "plane" | "mesh";

export interface XRInputSourceEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	frame: XRFrame;
	inputSource: XRInputSource;
}

export interface XRInputSourcesChangeEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	session: XRSession;
	added: Iterable<XRInputSource>;
	removed: Iterable<XRInputSource>;
}

export type XRInteractionMode = "screen-space" | "world-space";

export interface XRLayerEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	layer: XRLayer;
}

export type XRLayerLayout = "default" | "mono" | "stereo" | "stereo-left-right" | "stereo-top-bottom";

