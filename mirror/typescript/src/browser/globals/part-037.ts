// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Blob } from "./part-000.ts";
import type { XRAnchor, XRAnchorSet } from "./part-003.ts";
import type { Event, EventTarget } from "./part-008.ts";
import type { DocumentFragment } from "./part-009.ts";
import type { DOMPointReadOnly } from "./part-013.ts";
import type { TextTrackCue } from "./part-016.ts";
import type { Worker } from "./part-022.ts";
import type { XRCamera } from "./part-026.ts";
import type { ReadableStream, WritableStream } from "./part-028.ts";
import type { URL } from "./part-029.ts";
import type { DOMException } from "./part-035.ts";
import type { XRCPUDepthInformation, XRHitTestResult, XRHitTestSource, XRInputSourceArray, XRJointPose, XRJointSpace, XRLayer, XRLightEstimate, XRLightProbe, XRPlaneSet, XRPose, XRRigidTransform, XRTransientInputHitTestResult, XRTransientInputHitTestSource, XRViewerPose, XRWebGLLayer } from "./part-038.ts";
import type { AlignSetting } from "./part-039.ts";
import type { BinaryType, CloseEventInit } from "./part-041.ts";
import type { DirectionSetting } from "./part-042.ts";
import type { EncodedVideoChunkType } from "./part-043.ts";
import type { LineAlignSetting } from "./part-047.ts";
import type { PositionAlignSetting } from "./part-050.ts";
import type { RTCEncodedAudioFrameMetadata, RTCEncodedAudioFrameOptions, RTCEncodedVideoFrameMetadata, RTCEncodedVideoFrameOptions, RTCErrorDetailType, RTCErrorEventInit, RTCErrorInit } from "./part-051.ts";
import type { ScrollSetting } from "./part-052.ts";
import type { WebTransportCloseInfo, WebTransportCongestionControl, WebTransportConnectionStats, WebTransportErrorOptions, WebTransportErrorSource, WebTransportOptions, WebTransportReceiveStreamStats, WebTransportReliabilityMode, WebTransportSendOptions, WebTransportSendStreamOptions, WebTransportSendStreamStats, WorkerAndParameters, XRDOMOverlayState, XRDepthDataFormat, XRDepthType, XRDepthUsage, XREnvironmentBlendMode, XREye, XRHitTestOptionsInit, XRInteractionMode } from "./part-055.ts";
import type { XRLightProbeInit, XRReferenceSpaceType, XRReflectionFormat, XRRenderStateInit, XRSessionInit, XRSessionMode, XRTransientInputHitTestOptionsInit, XRVisibilityState } from "./part-056.ts";

export interface RTCStatsReport {
	readonly size: number;
	get(key: string): unknown;
	has(key: string): boolean;
	entries(): IterableIterator<[string, unknown]>;
	keys(): IterableIterator<string>;
	values(): IterableIterator<unknown>;
}

export interface RTCStatsReportConstructor extends Function {
	readonly prototype: RTCStatsReport;
}

export interface RTCError extends DOMException {
	readonly errorDetail: RTCErrorDetailType;
	readonly sdpLineNumber: number | null;
	readonly sctpCauseCode: number | null;
	readonly receivedAlert: number | null;
	readonly sentAlert: number | null;
	readonly httpRequestStatusCode?: number | null;
}

export interface RTCErrorConstructor extends Function {
	new (init: RTCErrorInit, message?: string): RTCError;
	readonly prototype: RTCError;
}

export interface RTCErrorEvent extends Event {
	readonly error: RTCError;
}

export interface RTCErrorEventConstructor extends Function {
	new (type: string, eventInitDict: RTCErrorEventInit): RTCErrorEvent;
	readonly prototype: RTCErrorEvent;
}

export interface RTCEncodedVideoFrame {
	readonly type: EncodedVideoChunkType;
	data: ArrayBuffer;
	getMetadata(): RTCEncodedVideoFrameMetadata;
}

export interface RTCEncodedVideoFrameConstructor extends Function {
	new (originalFrame: RTCEncodedVideoFrame, options?: RTCEncodedVideoFrameOptions): RTCEncodedVideoFrame;
	readonly prototype: RTCEncodedVideoFrame;
}

export interface RTCEncodedAudioFrame {
	data: ArrayBuffer;
	getMetadata(): RTCEncodedAudioFrameMetadata;
}

export interface RTCEncodedAudioFrameConstructor extends Function {
	new (originalFrame: RTCEncodedAudioFrame, options?: RTCEncodedAudioFrameOptions): RTCEncodedAudioFrame;
	readonly prototype: RTCEncodedAudioFrame;
}

export interface RTCRtpScriptTransform {

}

export interface RTCRtpScriptTransformConstructor extends Function {
	new (workerOrWorkerAndParameters: Worker | WorkerAndParameters, options?: unknown, transfer?: Iterable<unknown>): RTCRtpScriptTransform;
	readonly prototype: RTCRtpScriptTransform;
}

export interface RTCRtpScriptTransformer extends EventTarget {
	readonly readable: ReadableStream;
	generateKeyFrame?(rid?: string): Promise<void>;
	sendKeyFrameRequest(): Promise<void>;
	readonly writable: WritableStream;
	readonly options: unknown;
}

export interface RTCRtpScriptTransformerConstructor extends Function {
	readonly prototype: RTCRtpScriptTransformer;
}

export interface RTCTransformEvent extends Event {
	readonly transformer: RTCRtpScriptTransformer;
}

export interface RTCTransformEventConstructor extends Function {
	readonly prototype: RTCTransformEvent;
}

export interface WebSocket extends EventTarget {
	readonly url: string;
	readonly readyState: number;
	readonly bufferedAmount: number;
	onopen: unknown;
	onerror: unknown;
	onclose: unknown;
	readonly extensions: string;
	readonly protocol: string;
	close(code?: number, reason?: string | URL): void;
	onmessage: unknown;
	binaryType: BinaryType;
	send(data: ArrayBuffer | ArrayBufferView | Blob | string | URL): void;
}

export interface WebSocketConstructor extends Function {
	new (url: string | URL, protocols?: string | Iterable<string>): WebSocket;
	readonly prototype: WebSocket;
}

export interface CloseEvent extends Event {
	readonly wasClean: boolean;
	readonly code: number;
	readonly reason: string;
}

export interface CloseEventConstructor extends Function {
	new (type: string, eventInitDict?: CloseEventInit): CloseEvent;
	readonly prototype: CloseEvent;
}

export interface WebTransportDatagramsWritable extends WritableStream {
	sendGroup: WebTransportSendGroup | null;
	sendOrder: number;
}

export interface WebTransportDatagramsWritableConstructor extends Function {
	readonly prototype: WebTransportDatagramsWritable;
}

export interface WebTransportDatagramDuplexStream {
	createWritable?(options?: WebTransportSendOptions): WebTransportDatagramsWritable;
	readonly readable: ReadableStream;
	readonly maxDatagramSize: number;
	incomingMaxAge: number | null;
	outgoingMaxAge: number | null;
	incomingMaxBufferedDatagrams?: number;
	outgoingMaxBufferedDatagrams?: number;
}

export interface WebTransportDatagramDuplexStreamConstructor extends Function {
	readonly prototype: WebTransportDatagramDuplexStream;
}

export interface WebTransport {
	getStats?(): Promise<WebTransportConnectionStats>;
	exportKeyingMaterial?(label: ArrayBuffer | ArrayBufferView, context: ArrayBuffer | ArrayBufferView, outputLength: number): Promise<Uint8Array>;
	readonly ready: Promise<void>;
	readonly reliability?: WebTransportReliabilityMode;
	readonly congestionControl?: WebTransportCongestionControl;
	anticipatedConcurrentIncomingUnidirectionalStreams?: number | null;
	anticipatedConcurrentIncomingBidirectionalStreams?: number | null;
	readonly protocol?: string;
	readonly closed: Promise<WebTransportCloseInfo>;
	readonly draining?: Promise<void>;
	close(closeInfo?: WebTransportCloseInfo): void;
	readonly datagrams: WebTransportDatagramDuplexStream;
	createBidirectionalStream(options?: WebTransportSendStreamOptions): Promise<WebTransportBidirectionalStream>;
	readonly incomingBidirectionalStreams: ReadableStream;
	createUnidirectionalStream?(options?: WebTransportSendStreamOptions): Promise<WritableStream>;
	readonly incomingUnidirectionalStreams: ReadableStream;
	createSendGroup?(): WebTransportSendGroup;
}

export interface WebTransportConstructor extends Function {
	new (url: string | URL, options?: WebTransportOptions): WebTransport;
	readonly prototype: WebTransport;
	readonly supportsReliableOnly?: boolean;
}

export interface WebTransportSendStream extends WritableStream {
	sendGroup?: WebTransportSendGroup | null;
	sendOrder?: number;
	getStats(): Promise<WebTransportSendStreamStats>;
}

export interface WebTransportSendStreamConstructor extends Function {
	readonly prototype: WebTransportSendStream;
}

export interface WebTransportSendGroup {
	getStats(): Promise<WebTransportSendStreamStats>;
}

export interface WebTransportSendGroupConstructor extends Function {
	readonly prototype: WebTransportSendGroup;
}

export interface WebTransportReceiveStream extends ReadableStream {
	getStats(): Promise<WebTransportReceiveStreamStats>;
}

export interface WebTransportReceiveStreamConstructor extends Function {
	readonly prototype: WebTransportReceiveStream;
}

export interface WebTransportBidirectionalStream {
	readonly readable: ReadableStream;
	readonly writable: WritableStream;
}

export interface WebTransportBidirectionalStreamConstructor extends Function {
	readonly prototype: WebTransportBidirectionalStream;
}

export interface WebTransportError extends DOMException {
	readonly source: WebTransportErrorSource;
	readonly streamErrorCode: number | null;
}

export interface WebTransportErrorConstructor extends Function {
	new (message?: string, options?: WebTransportErrorOptions): WebTransportError;
	readonly prototype: WebTransportError;
}

export interface VTTCue extends TextTrackCue {
	region?: VTTRegion | null;
	vertical: DirectionSetting;
	snapToLines: boolean;
	line: unknown;
	lineAlign?: LineAlignSetting;
	position: unknown;
	positionAlign?: PositionAlignSetting;
	size: number;
	align: AlignSetting;
	text: string;
	getCueAsHTML(): DocumentFragment;
}

export interface VTTCueConstructor extends Function {
	new (startTime: number, endTime: number, text: string): VTTCue;
	readonly prototype: VTTCue;
}

export interface VTTRegion {
	id: string;
	width: number;
	lines?: number;
	regionAnchorX: number;
	regionAnchorY: number;
	viewportAnchorX: number;
	viewportAnchorY: number;
	scroll: ScrollSetting;
}

export interface VTTRegionConstructor extends Function {
	new (): VTTRegion;
	readonly prototype: VTTRegion;
}

export interface XRSystem extends EventTarget {
	isSessionSupported(mode: XRSessionMode): Promise<boolean>;
	requestSession(mode: XRSessionMode, options?: XRSessionInit): Promise<XRSession>;
	ondevicechange: unknown;
}

export interface XRSystemConstructor extends Function {
	readonly prototype: XRSystem;
}

export interface XRSession extends EventTarget {
	readonly visibilityState: XRVisibilityState;
	readonly renderState: XRRenderState;
	readonly inputSources: XRInputSourceArray;
	readonly enabledFeatures?: Iterable<string>;
	updateRenderState(state?: XRRenderStateInit): void;
	requestReferenceSpace(type: XRReferenceSpaceType): Promise<XRReferenceSpace>;
	requestAnimationFrame(callback: Function): number;
	cancelAnimationFrame(handle: number): void;
	end(): Promise<void>;
	onend: unknown;
	oninputsourceschange: unknown;
	onselect: unknown;
	onselectstart: unknown;
	onselectend: unknown;
	onsqueeze?: unknown;
	onsqueezestart?: unknown;
	onsqueezeend?: unknown;
	onvisibilitychange: unknown;
	readonly environmentBlendMode?: XREnvironmentBlendMode;
	readonly interactionMode?: XRInteractionMode;
	readonly depthUsage?: XRDepthUsage;
	readonly depthDataFormat?: XRDepthDataFormat;
	readonly depthType?: XRDepthType | null;
	readonly depthActive?: boolean | null;
	pauseDepthSensing?(): void;
	resumeDepthSensing?(): void;
	readonly domOverlayState?: XRDOMOverlayState | null;
	requestHitTestSource?(options: XRHitTestOptionsInit): Promise<XRHitTestSource>;
	requestHitTestSourceForTransientInput?(options: XRTransientInputHitTestOptionsInit): Promise<XRTransientInputHitTestSource>;
	requestLightProbe?(options?: XRLightProbeInit): Promise<XRLightProbe>;
	readonly preferredReflectionFormat?: XRReflectionFormat;
	initiateRoomCapture?(): Promise<void>;
	readonly maxRenderLayers?: number;
}

export interface XRSessionConstructor extends Function {
	readonly prototype: XRSession;
}

export interface XRRenderState {
	readonly depthNear: number;
	readonly depthFar: number;
	readonly inlineVerticalFieldOfView: number | null;
	readonly baseLayer: XRWebGLLayer | null;
	readonly layers?: Iterable<XRLayer>;
}

export interface XRRenderStateConstructor extends Function {
	readonly prototype: XRRenderState;
}

export interface XRFrame {
	readonly session: XRSession;
	getViewerPose(referenceSpace: XRReferenceSpace): XRViewerPose | null;
	getPose(space: XRSpace, baseSpace: XRSpace): XRPose | null;
	createAnchor?(pose: XRRigidTransform, space: XRSpace): Promise<XRAnchor>;
	readonly trackedAnchors?: XRAnchorSet;
	getDepthInformation?(view: XRView): XRCPUDepthInformation | null;
	getJointPose?(joint: XRJointSpace, baseSpace: XRSpace): XRJointPose | null;
	fillJointRadii?(jointSpaces: Iterable<XRJointSpace>, radii: unknown): boolean;
	fillPoses?(spaces: Iterable<XRSpace>, baseSpace: XRSpace, transforms: unknown): boolean;
	getHitTestResults?(hitTestSource: XRHitTestSource): Iterable<XRHitTestResult>;
	getHitTestResultsForTransientInput?(hitTestSource: XRTransientInputHitTestSource): Iterable<XRTransientInputHitTestResult>;
	getLightEstimate?(lightProbe: XRLightProbe): XRLightEstimate | null;
	readonly detectedPlanes?: XRPlaneSet;
}

export interface XRFrameConstructor extends Function {
	readonly prototype: XRFrame;
}

export interface XRSpace extends EventTarget {

}

export interface XRSpaceConstructor extends Function {
	readonly prototype: XRSpace;
}

export interface XRReferenceSpace extends XRSpace {
	getOffsetReferenceSpace(originOffset: XRRigidTransform): XRReferenceSpace;
	onreset: unknown;
}

export interface XRReferenceSpaceConstructor extends Function {
	readonly prototype: XRReferenceSpace;
}

export interface XRBoundedReferenceSpace extends XRReferenceSpace {
	readonly boundsGeometry: Iterable<DOMPointReadOnly>;
}

export interface XRBoundedReferenceSpaceConstructor extends Function {
	readonly prototype: XRBoundedReferenceSpace;
}

export interface XRView {
	readonly eye: XREye;
	readonly index?: number;
	readonly recommendedViewportScale?: number | null;
	requestViewportScale?(scale: number | null): void;
	readonly camera?: XRCamera | null;
	readonly isFirstPersonObserver?: boolean;
	readonly projectionMatrix: unknown;
	readonly transform: XRRigidTransform;
}

export interface XRViewConstructor extends Function {
	readonly prototype: XRView;
}

