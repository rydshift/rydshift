// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { ReadableStream, WritableStream } from "./part-003.ts";
import type { XRSpace } from "./part-017.ts";
import type { WebGLObject } from "./part-020.ts";
import type { Event, EventTarget } from "./part-021.ts";
import type { DOMPointReadOnly, DOMRect } from "./part-024.ts";
import type { Window } from "./part-033.ts";
import type { Worker } from "./part-035.ts";
import type { DocumentPictureInPictureEventInit } from "./part-042.ts";
import type { EncodedVideoChunkType } from "./part-043.ts";
import type { NDEFMakeReadOnlyOptions, NDEFMessageInit, NDEFReadingEventInit, NDEFRecordInit, NDEFScanOptions, NDEFWriteOptions } from "./part-048.ts";
import type { RTCEncodedAudioFrameMetadata, RTCEncodedAudioFrameOptions, RTCEncodedVideoFrameMetadata, RTCEncodedVideoFrameOptions } from "./part-051.ts";
import type { WindowControlsOverlayGeometryChangeEventInit, WorkerAndParameters, XRPlaneOrientation } from "./part-055.ts";

export interface DocumentPictureInPictureEvent extends Event {
	readonly window: Window;
}

export interface DocumentPictureInPictureEventConstructor extends Function {
	new (type: string, eventInitDict: DocumentPictureInPictureEventInit): DocumentPictureInPictureEvent;
	readonly prototype: DocumentPictureInPictureEvent;
}

export interface NDEFMessage {
	readonly records: Iterable<NDEFRecord>;
}

export interface NDEFMessageConstructor extends Function {
	new (messageInit: NDEFMessageInit): NDEFMessage;
	readonly prototype: NDEFMessage;
}

export interface NDEFRecord {
	readonly recordType: string;
	readonly mediaType: string | null;
	readonly id: string | null;
	readonly data: DataView | null;
	readonly encoding: string | null;
	readonly lang: string | null;
	toRecords(): Iterable<NDEFRecord> | null;
}

export interface NDEFRecordConstructor extends Function {
	new (recordInit: NDEFRecordInit): NDEFRecord;
	readonly prototype: NDEFRecord;
}

export interface NDEFReader extends EventTarget {
	onreading: unknown;
	onreadingerror: unknown;
	scan(options?: NDEFScanOptions): Promise<void>;
	write(message: string | ArrayBuffer | ArrayBufferView | NDEFMessageInit, options?: NDEFWriteOptions): Promise<void>;
	makeReadOnly?(options?: NDEFMakeReadOnlyOptions): Promise<void>;
}

export interface NDEFReaderConstructor extends Function {
	new (): NDEFReader;
	readonly prototype: NDEFReader;
}

export interface NDEFReadingEvent extends Event {
	readonly serialNumber: string;
	readonly message: NDEFMessage;
}

export interface NDEFReadingEventConstructor extends Function {
	new (type: string, readingEventInitDict: NDEFReadingEventInit): NDEFReadingEvent;
	readonly prototype: NDEFReadingEvent;
}

export interface WEBGL_compressed_texture_s3tc {

}

export interface WEBGL_compressed_texture_s3tcConstructor extends Function {
	readonly prototype: WEBGL_compressed_texture_s3tc;
}

export interface WindowControlsOverlay extends EventTarget {
	readonly visible: boolean;
	getTitlebarAreaRect(): DOMRect;
	ongeometrychange: unknown;
}

export interface WindowControlsOverlayConstructor extends Function {
	readonly prototype: WindowControlsOverlay;
}

export interface WindowControlsOverlayGeometryChangeEvent extends Event {
	readonly titlebarAreaRect: DOMRect;
	readonly visible: boolean;
}

export interface WindowControlsOverlayGeometryChangeEventConstructor extends Function {
	new (type: string, eventInitDict: WindowControlsOverlayGeometryChangeEventInit): WindowControlsOverlayGeometryChangeEvent;
	readonly prototype: WindowControlsOverlayGeometryChangeEvent;
}

export interface XRPlane {
	readonly planeSpace: XRSpace;
	readonly polygon: Iterable<DOMPointReadOnly>;
	readonly orientation: XRPlaneOrientation | null;
	readonly lastChangedTime: number;
	readonly semanticLabel: string | null;
}

export interface XRPlaneConstructor extends Function {
	readonly prototype: XRPlane;
}

export interface XRPlaneSet {
	readonly size: number;
	has(value: XRPlane): boolean;
	values(): IterableIterator<XRPlane>;
}

export interface XRPlaneSetConstructor extends Function {
	readonly prototype: XRPlaneSet;
}

export interface EXT_float_blend {

}

export interface EXT_float_blendConstructor extends Function {
	readonly prototype: EXT_float_blend;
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

export interface WebGLQuery extends WebGLObject {

}

export interface WebGLQueryConstructor extends Function {
	readonly prototype: WebGLQuery;
}

export interface WebGLSampler extends WebGLObject {

}

export interface WebGLSamplerConstructor extends Function {
	readonly prototype: WebGLSampler;
}

export interface WebGLSync extends WebGLObject {

}

export interface WebGLSyncConstructor extends Function {
	readonly prototype: WebGLSync;
}

export interface WebGLTransformFeedback extends WebGLObject {

}

export interface WebGLTransformFeedbackConstructor extends Function {
	readonly prototype: WebGLTransformFeedback;
}

export interface WebGLVertexArrayObject extends WebGLObject {

}

export interface WebGLVertexArrayObjectConstructor extends Function {
	readonly prototype: WebGLVertexArrayObject;
}

