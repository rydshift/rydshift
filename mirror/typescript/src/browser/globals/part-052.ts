// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Blob } from "./part-000.ts";
import type { AbortSignal } from "./part-008.ts";
import type { Element } from "./part-010.ts";
import type { FileSystemHandle } from "./part-013.ts";
import type { MediaStream, MediaStreamTrack } from "./part-024.ts";
import type { ReadableStream, WritableStream } from "./part-028.ts";
import type { URL, URLSearchParams } from "./part-029.ts";
import type { URLPattern } from "./part-030.ts";
import type { DOMException } from "./part-035.ts";
import type { RTCRtpReceiver, RTCRtpTransceiver } from "./part-036.ts";
import type { FormData } from "./part-039.ts";
import type { BluetoothLEScanFilterInit } from "./part-041.ts";
import type { DOMRectInit } from "./part-042.ts";
import type { FilePickerAcceptType, FlowControlType } from "./part-043.ts";
import type { IPAddressSpace } from "./part-046.ts";
import type { ParityType } from "./part-049.ts";
import type { Point2D, PrivateToken } from "./part-050.ts";
import type { ServiceWorkerUpdateViaCache, TaskPriority } from "./part-053.ts";
import type { URLPatternInit } from "./part-054.ts";
import type { WellKnownDirectory, WorkerType } from "./part-055.ts";

export type RTCSctpTransportState = "connecting" | "connected" | "closed";

export type RTCSdpType = "offer" | "pranswer" | "answer" | "rollback";

export interface RTCSessionDescriptionInit {
	type: RTCSdpType;
	sdp?: string;
}

export interface RTCSetParameterOptions {

}

export type RTCSignalingState = "stable" | "have-local-offer" | "have-remote-offer" | "have-local-pranswer" | "have-remote-pranswer" | "closed";

export interface RTCTrackEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	receiver: RTCRtpReceiver;
	track: MediaStreamTrack;
	streams?: Iterable<MediaStream>;
	transceiver: RTCRtpTransceiver;
}

export interface ReadableStreamBYOBReaderReadOptions {
	min?: number;
}

export interface ReadableStreamGetReaderOptions {
	mode?: ReadableStreamReaderMode;
}

export interface ReadableStreamReadResult {
	value?: unknown;
	done?: boolean;
}

export type ReadableStreamReaderMode = "byob";

export type ReadableStreamType = "bytes";

export interface ReadableWritablePair {
	readable: ReadableStream;
	writable: WritableStream;
}

export type ReadyState = "closed" | "open" | "ended";

export type RecordingState = "inactive" | "recording" | "paused";

export type RedEyeReduction = "never" | "always" | "controllable";

export type ReferrerPolicy = "" | "no-referrer" | "no-referrer-when-downgrade" | "same-origin" | "origin" | "strict-origin" | "origin-when-cross-origin" | "strict-origin-when-cross-origin" | "unsafe-url";

export type RefreshPolicy = "none" | "refresh";

export interface RegistrationOptions {
	scope?: string | URL;
	type?: WorkerType;
	updateViaCache?: ServiceWorkerUpdateViaCache;
}

export interface RelatedApplication {
	platform: string;
	url?: string;
	id?: string;
	version?: string;
}

export type RemotePlaybackState = "connecting" | "connected" | "disconnected";

export type RenderBlockingStatusType = "blocking" | "non-blocking";

export interface Report {
	type?: string;
	url?: string;
	body?: ReportBody | null;
}

export interface ReportBody {

}

export interface ReportingObserverOptions {
	types?: Iterable<string>;
	buffered?: boolean;
}

export type RequestCache = "default" | "no-store" | "reload" | "no-cache" | "force-cache" | "only-if-cached";

export type RequestCredentials = "omit" | "same-origin" | "include";

export type RequestDestination = "" | "audio" | "audioworklet" | "document" | "embed" | "font" | "frame" | "iframe" | "image" | "json" | "manifest" | "object" | "paintworklet" | "report" | "script" | "sharedworker" | "style" | "text" | "track" | "video" | "worker" | "xslt";

export interface RequestDeviceOptions {
	filters?: Iterable<BluetoothLEScanFilterInit>;
	exclusionFilters?: Iterable<BluetoothLEScanFilterInit>;
	optionalServices?: Iterable<string | number>;
	optionalManufacturerData?: Iterable<number>;
	acceptAllDevices?: boolean;
}

export type RequestDuplex = "half";

export interface RequestInit {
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
}

export type RequestMode = "navigate" | "same-origin" | "no-cors" | "cors";

export type RequestPriority = "high" | "low" | "auto";

export type RequestRedirect = "follow" | "error" | "manual";

export type ResizeObserverBoxOptions = "border-box" | "content-box" | "device-pixel-content-box";

export interface ResizeObserverOptions {
	box?: ResizeObserverBoxOptions;
}

export type ResizeQuality = "pixelated" | "low" | "medium" | "high";

export interface ResponseInit {
	status?: number;
	statusText?: string;
	headers?: Iterable<Iterable<string>> | Record<string, string>;
}

export type ResponseType = "basic" | "cors" | "default" | "error" | "opaque" | "opaqueredirect";

export interface RouterCondition {
	urlPattern?: string | URL | URLPatternInit | URLPattern;
	requestMethod?: string;
	requestMode?: RequestMode;
	requestDestination?: RequestDestination;
	runningStatus?: RunningStatus;
	or?: Iterable<RouterCondition>;
	not?: RouterCondition;
}

export interface RouterRule {
	condition: RouterCondition;
	source: RouterSourceDict | RouterSourceEnum;
}

export interface RouterSourceDict {
	cacheName?: string;
}

export type RouterSourceEnum = "cache" | "fetch-event" | "network" | "race-network-and-fetch-handler";

export interface RsaOtherPrimesInfo {
	r?: string;
	d?: string;
	t?: string;
}

export type RunningStatus = "running" | "not-running";

export type SameSiteCookiesType = "all" | "none";

export interface SanitizerAttributeNamespace {
	name: string;
	namespace?: string | null;
}

export interface SanitizerConfig {
	elements?: Iterable<unknown>;
	removeElements?: Iterable<unknown>;
	replaceWithChildrenElements?: Iterable<unknown>;
	processingInstructions?: Iterable<unknown>;
	removeProcessingInstructions?: Iterable<unknown>;
	attributes?: Iterable<unknown>;
	removeAttributes?: Iterable<unknown>;
	comments?: boolean;
	dataAttributes?: boolean;
	javascriptURLs?: boolean;
}

export interface SanitizerElementNamespace {
	name: string;
	namespace?: string | null;
}

export interface SanitizerElementNamespaceWithAttributes {
	name: string;
	namespace?: string | null;
	attributes?: Iterable<unknown>;
	removeAttributes?: Iterable<unknown>;
}

export type SanitizerPresets = "default";

export interface SanitizerProcessingInstruction {
	target: string;
}

export interface SaveFilePickerOptions {
	types?: Iterable<FilePickerAcceptType>;
	excludeAcceptAllOption?: boolean;
	id?: string;
	startIn?: WellKnownDirectory | FileSystemHandle;
	suggestedName?: string | URL | null;
}

export interface SchedulerPostTaskOptions {
	signal?: AbortSignal;
	priority?: TaskPriority;
	delay?: number;
}

export type ScreenIdleState = "locked" | "unlocked";

export type ScriptInvokerType = "classic-script" | "module-script" | "event-listener" | "user-callback" | "resolve-promise" | "reject-promise";

export type ScriptWindowAttribution = "self" | "descendant" | "ancestor" | "same-page" | "other";

export type ScrollAxis = "block" | "inline" | "x" | "y";

export type ScrollBehavior = "auto" | "instant" | "smooth";

export type ScrollIntoViewContainer = "all" | "nearest";

export interface ScrollIntoViewOptions {
	behavior?: ScrollBehavior;
	block?: ScrollLogicalPosition;
	inline?: ScrollLogicalPosition;
	container?: ScrollIntoViewContainer;
}

export type ScrollLogicalPosition = "start" | "center" | "end" | "nearest";

export type ScrollRestoration = "auto" | "manual";

export type ScrollSetting = "" | "up";

export interface ScrollTimelineOptions {
	source?: Element | null;
	axis?: ScrollAxis;
}

export interface ScrollToOptions {
	behavior?: ScrollBehavior;
	left?: number;
	top?: number;
}

export type SecurePaymentConfirmationAvailability = "available" | "unavailable-unknown-reason" | "unavailable-feature-not-enabled" | "unavailable-no-permission-policy" | "unavailable-no-user-verifying-platform-authenticator";

export type SecurityPolicyViolationEventDisposition = "enforce" | "report";

export interface SecurityPolicyViolationEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	documentURI?: string | URL;
	referrer?: string | URL;
	blockedURI?: string | URL;
	violatedDirective?: string;
	effectiveDirective?: string;
	originalPolicy?: string;
	sourceFile?: string | URL;
	sample?: string;
	disposition?: SecurityPolicyViolationEventDisposition;
	statusCode?: number;
	lineNumber?: number;
	columnNumber?: number;
}

export interface Segment {
	type: SegmentType;
	id: number;
	partOf?: number;
	probability: number;
	centerPoint?: Point2D;
	boundingBox?: DOMRectInit;
}

export type SegmentType = "human-face" | "left-eye" | "right-eye" | "eye" | "mouth";

export type SelectionMode = "select" | "start" | "end" | "preserve";

export type SelfCapturePreferenceEnum = "include" | "exclude";

export interface SensorErrorEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	error: DOMException;
}

export interface SerialInputSignals {
	dataCarrierDetect: boolean;
	clearToSend: boolean;
	ringIndicator: boolean;
	dataSetReady: boolean;
}

export interface SerialOptions {
	baudRate: number;
	dataBits?: number;
	stopBits?: number;
	parity?: ParityType;
	bufferSize?: number;
	flowControl?: FlowControlType;
}

