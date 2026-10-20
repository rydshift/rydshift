// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { ReadableStream, WritableStream } from "./part-003.ts";
import type { CSSRule, CSSStyleDeclaration } from "./part-008.ts";
import type { FormData } from "./part-014.ts";
import type { Blob } from "./part-016.ts";
import type { XRPose, XRSpace } from "./part-017.ts";
import type { SVGImageElement } from "./part-019.ts";
import type { AbortController, AbortSignal, Event, EventTarget, HTMLCollection } from "./part-021.ts";
import type { Element } from "./part-023.ts";
import type { DOMRectReadOnly } from "./part-024.ts";
import type { RadioNodeList } from "./part-028.ts";
import type { HTMLImageElement, HTMLVideoElement } from "./part-029.ts";
import type { HTMLCanvasElement } from "./part-031.ts";
import type { OffscreenCanvas } from "./part-032.ts";
import type { ImageBitmap } from "./part-034.ts";
import type { URL } from "./part-038.ts";
import type { URLSearchParams } from "./part-039.ts";
import type { AudioDataCopyToOptions, AudioDataInit, AudioEncoderConfig, AudioEncoderInit, AudioEncoderSupport, AudioSampleFormat } from "./part-040.ts";
import type { CodecState, CompressionFormat } from "./part-041.ts";
import type { EncodedAudioChunkInit, EncodedAudioChunkType, EncodedVideoChunkInit, EncodedVideoChunkType } from "./part-043.ts";
import type { IPAddressSpace } from "./part-045.ts";
import type { ImageDecodeOptions, ImageDecodeResult, ImageDecoderInit } from "./part-046.ts";
import type { PlaneLayout } from "./part-050.ts";
import type { ReferrerPolicy, RequestCache, RequestCredentials, RequestDestination, RequestDuplex, RequestInit, RequestMode, RequestRedirect, ResponseInit, ResponseType, SchedulerPostTaskOptions } from "./part-052.ts";
import type { TaskControllerInit, TaskPriority, TaskPriorityChangeEventInit, TaskSignalAnyInit } from "./part-053.ts";
import type { VideoColorPrimaries, VideoColorSpaceInit, VideoDecoderConfig, VideoDecoderInit, VideoDecoderSupport, VideoEncoderConfig, VideoEncoderEncodeOptions, VideoEncoderInit, VideoEncoderSupport, VideoFrameBufferInit, VideoFrameCopyToOptions, VideoFrameInit, VideoFrameMetadata, VideoMatrixCoefficients, VideoPixelFormat, VideoTransferCharacteristics } from "./part-054.ts";
import type { XRHandJoint } from "./part-055.ts";

export interface VideoDecoder extends EventTarget {
	readonly state: CodecState;
	readonly decodeQueueSize: number;
	ondequeue?: unknown;
	configure(config: VideoDecoderConfig): void;
	decode(chunk: EncodedVideoChunk): void;
	flush(): Promise<void>;
	reset(): void;
	close(): void;
}

export interface VideoDecoderConstructor extends Function {
	new (init: VideoDecoderInit): VideoDecoder;
	readonly prototype: VideoDecoder;
	isConfigSupported(config: VideoDecoderConfig): Promise<VideoDecoderSupport>;
}

export interface AudioEncoder extends EventTarget {
	readonly state: CodecState;
	readonly encodeQueueSize: number;
	ondequeue?: unknown;
	configure(config: AudioEncoderConfig): void;
	encode(data: AudioData): void;
	flush(): Promise<void>;
	reset(): void;
	close(): void;
}

export interface AudioEncoderConstructor extends Function {
	new (init: AudioEncoderInit): AudioEncoder;
	readonly prototype: AudioEncoder;
	isConfigSupported(config: AudioEncoderConfig): Promise<AudioEncoderSupport>;
}

export interface VideoEncoder extends EventTarget {
	readonly state: CodecState;
	readonly encodeQueueSize: number;
	ondequeue?: unknown;
	configure(config: VideoEncoderConfig): void;
	encode(frame: VideoFrame, options?: VideoEncoderEncodeOptions): void;
	flush(): Promise<void>;
	reset(): void;
	close(): void;
}

export interface VideoEncoderConstructor extends Function {
	new (init: VideoEncoderInit): VideoEncoder;
	readonly prototype: VideoEncoder;
	isConfigSupported(config: VideoEncoderConfig): Promise<VideoEncoderSupport>;
}

export interface EncodedAudioChunk {
	readonly type: EncodedAudioChunkType;
	readonly timestamp: number;
	readonly duration: number | null;
	readonly byteLength: number;
	copyTo(destination: ArrayBufferLike | ArrayBufferView): void;
}

export interface EncodedAudioChunkConstructor extends Function {
	new (init: EncodedAudioChunkInit): EncodedAudioChunk;
	readonly prototype: EncodedAudioChunk;
}

export interface EncodedVideoChunk {
	readonly type: EncodedVideoChunkType;
	readonly timestamp: number;
	readonly duration: number | null;
	readonly byteLength: number;
	copyTo(destination: ArrayBufferLike | ArrayBufferView): void;
}

export interface EncodedVideoChunkConstructor extends Function {
	new (init: EncodedVideoChunkInit): EncodedVideoChunk;
	readonly prototype: EncodedVideoChunk;
}

export interface AudioData {
	readonly format: AudioSampleFormat | null;
	readonly sampleRate: number;
	readonly numberOfFrames: number;
	readonly numberOfChannels: number;
	readonly duration: number;
	readonly timestamp: number;
	allocationSize(options: AudioDataCopyToOptions): number;
	copyTo(destination: ArrayBufferLike | ArrayBufferView, options: AudioDataCopyToOptions): void;
	clone(): AudioData;
	close(): void;
}

export interface AudioDataConstructor extends Function {
	new (init: AudioDataInit): AudioData;
	readonly prototype: AudioData;
}

export interface VideoFrame {
	readonly format: VideoPixelFormat | null;
	readonly codedWidth: number;
	readonly codedHeight: number;
	readonly codedRect: DOMRectReadOnly | null;
	readonly visibleRect: DOMRectReadOnly | null;
	readonly rotation?: number;
	readonly flip?: boolean;
	readonly displayWidth: number;
	readonly displayHeight: number;
	readonly duration: number | null;
	readonly timestamp: number;
	readonly colorSpace: VideoColorSpace;
	metadata?(): VideoFrameMetadata;
	allocationSize(options?: VideoFrameCopyToOptions): number;
	copyTo(destination: ArrayBufferLike | ArrayBufferView, options?: VideoFrameCopyToOptions): Promise<Iterable<PlaneLayout>>;
	clone(): VideoFrame;
	close(): void;
}

export interface VideoFrameConstructor extends Function {
	new (image: HTMLImageElement | SVGImageElement | HTMLVideoElement | HTMLCanvasElement | ImageBitmap | OffscreenCanvas | VideoFrame, init?: VideoFrameInit): VideoFrame;
	new (data: ArrayBufferLike | ArrayBufferView, init: VideoFrameBufferInit): VideoFrame;
	readonly prototype: VideoFrame;
}

export interface VideoColorSpace {
	readonly primaries: VideoColorPrimaries | null;
	readonly transfer: VideoTransferCharacteristics | null;
	readonly matrix: VideoMatrixCoefficients | null;
	readonly fullRange: boolean | null;
	toJSON(): VideoColorSpaceInit;
}

export interface VideoColorSpaceConstructor extends Function {
	new (init?: VideoColorSpaceInit): VideoColorSpace;
	readonly prototype: VideoColorSpace;
}

export interface ImageDecoder {
	readonly type: string;
	readonly complete: boolean;
	readonly completed: Promise<void>;
	readonly tracks: ImageTrackList;
	decode(options?: ImageDecodeOptions): Promise<ImageDecodeResult>;
	reset(): void;
	close(): void;
}

export interface ImageDecoderConstructor extends Function {
	new (init: ImageDecoderInit): ImageDecoder;
	readonly prototype: ImageDecoder;
	isTypeSupported(type: string): Promise<boolean>;
}

export interface ImageTrackList {
	readonly ready: Promise<void>;
	readonly length: number;
	readonly selectedIndex: number;
	readonly selectedTrack: ImageTrack | null;
}

export interface ImageTrackListConstructor extends Function {
	readonly prototype: ImageTrackList;
}

export interface ImageTrack {
	readonly animated: boolean;
	readonly frameCount: number;
	readonly repetitionCount: number;
	selected: boolean;
}

export interface ImageTrackConstructor extends Function {
	readonly prototype: ImageTrack;
}

export interface CSSNestedDeclarations extends CSSRule {
	readonly style: CSSStyleDeclaration;
}

export interface CSSNestedDeclarationsConstructor extends Function {
	readonly prototype: CSSNestedDeclarations;
}

export interface Headers {
	append(name: string, value: string): void;
	delete(name: string): void;
	get(name: string): string | null;
	getSetCookie(): Iterable<string>;
	has(name: string): boolean;
	set(name: string, value: string): void;
	entries(): IterableIterator<[string, string]>;
	keys(): IterableIterator<string>;
	values(): IterableIterator<string>;
}

export interface HeadersConstructor extends Function {
	new (init?: Iterable<Iterable<string>> | Record<string, string>): Headers;
	readonly prototype: Headers;
}

export interface Request {
	readonly method: string;
	readonly url: string;
	readonly headers: Headers;
	readonly destination: RequestDestination;
	readonly referrer: string;
	readonly referrerPolicy: ReferrerPolicy;
	readonly mode: RequestMode;
	readonly credentials: RequestCredentials;
	readonly cache: RequestCache;
	readonly redirect: RequestRedirect;
	readonly integrity: string;
	readonly keepalive?: boolean;
	readonly isReloadNavigation?: boolean;
	readonly isHistoryNavigation?: boolean;
	readonly signal: AbortSignal;
	readonly duplex?: RequestDuplex;
	clone(): Request;
	readonly targetAddressSpace?: IPAddressSpace;
	readonly body?: ReadableStream | null;
	readonly bodyUsed: boolean;
	arrayBuffer(): Promise<ArrayBuffer>;
	blob(): Promise<Blob>;
	bytes?(): Promise<Uint8Array>;
	formData?(): Promise<FormData>;
	json(): Promise<unknown>;
	text(): Promise<string>;
	textStream?(): ReadableStream;
}

export interface RequestConstructor extends Function {
	new (input: Request | string | URL, init?: RequestInit): Request;
	readonly prototype: Request;
}

export interface Response {
	readonly type: ResponseType;
	readonly url: string;
	readonly redirected: boolean;
	readonly status: number;
	readonly ok: boolean;
	readonly statusText: string;
	readonly headers: Headers;
	clone(): Response;
	readonly body: ReadableStream | null;
	readonly bodyUsed: boolean;
	arrayBuffer(): Promise<ArrayBuffer>;
	blob(): Promise<Blob>;
	bytes?(): Promise<Uint8Array>;
	formData?(): Promise<FormData>;
	json(): Promise<unknown>;
	text(): Promise<string>;
	textStream?(): ReadableStream;
}

export interface ResponseConstructor extends Function {
	new (body?: ReadableStream | Blob | ArrayBuffer | ArrayBufferView | FormData | URLSearchParams | string | URL | null, init?: ResponseInit): Response;
	readonly prototype: Response;
	error(): Response;
	redirect(url: string | URL, status?: number): Response;
	json(data: unknown, init?: ResponseInit): Response;
}

export interface FetchLaterResult {
	readonly activated: boolean;
}

export interface FetchLaterResultConstructor extends Function {
	readonly prototype: FetchLaterResult;
}

export interface Scheduler {
	postTask(callback: Function, options?: SchedulerPostTaskOptions): Promise<unknown>;
	yield?(): Promise<void>;
}

export interface SchedulerConstructor extends Function {
	readonly prototype: Scheduler;
}

export interface TaskPriorityChangeEvent extends Event {
	readonly previousPriority: TaskPriority;
}

export interface TaskPriorityChangeEventConstructor extends Function {
	new (type: string, priorityChangeEventInitDict: TaskPriorityChangeEventInit): TaskPriorityChangeEvent;
	readonly prototype: TaskPriorityChangeEvent;
}

export interface TaskController extends AbortController {
	setPriority(priority: TaskPriority): void;
}

export interface TaskControllerConstructor extends Function {
	new (init?: TaskControllerInit): TaskController;
	readonly prototype: TaskController;
}

export interface TaskSignal extends AbortSignal {
	readonly priority: TaskPriority;
	onprioritychange: unknown;
}

export interface TaskSignalConstructor extends Function {
	readonly prototype: TaskSignal;
	any?(signals: Iterable<AbortSignal>, init?: TaskSignalAnyInit): TaskSignal;
}

export interface XRHand {
	keys(): IterableIterator<XRHandJoint>;
	values(): IterableIterator<XRJointSpace>;
	readonly size: number;
	get(key: XRHandJoint): XRJointSpace;
}

export interface XRHandConstructor extends Function {
	readonly prototype: XRHand;
}

export interface XRJointSpace extends XRSpace {
	readonly jointName: XRHandJoint;
}

export interface XRJointSpaceConstructor extends Function {
	readonly prototype: XRJointSpace;
}

export interface XRJointPose extends XRPose {
	readonly radius: number;
}

export interface XRJointPoseConstructor extends Function {
	readonly prototype: XRJointPose;
}

export interface CompressionStream {
	readonly readable: ReadableStream;
	readonly writable: WritableStream;
}

export interface CompressionStreamConstructor extends Function {
	new (format: CompressionFormat): CompressionStream;
	readonly prototype: CompressionStream;
}

export interface DecompressionStream {
	readonly readable: ReadableStream;
	readonly writable: WritableStream;
}

export interface DecompressionStreamConstructor extends Function {
	new (format: CompressionFormat): DecompressionStream;
	readonly prototype: DecompressionStream;
}

export interface HTMLAllCollection {
	readonly length?: number;
	namedItem(name: string): HTMLCollection | Element | null;
	item(nameOrIndex?: string): HTMLCollection | Element | null;
}

export interface HTMLAllCollectionConstructor extends Function {
	readonly prototype: HTMLAllCollection;
}

export interface HTMLFormControlsCollection extends Omit<HTMLCollection, "namedItem"> {
	namedItem(name: string): RadioNodeList | Element | null;
}

export interface HTMLFormControlsCollectionConstructor extends Function {
	readonly prototype: HTMLFormControlsCollection;
}

