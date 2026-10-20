// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { IDBFactory } from "./part-000.ts";
import type { FileSystemDirectoryHandle, LockManager } from "./part-001.ts";
import type { PerformanceServerTiming } from "./part-007.ts";
import type { CSSStyleDeclaration } from "./part-008.ts";
import type { PointerEvent } from "./part-011.ts";
import type { MediaSource } from "./part-012.ts";
import type { PerformanceEntry, StylePropertyMap } from "./part-013.ts";
import type { Blob } from "./part-016.ts";
import type { SVGImageElement } from "./part-019.ts";
import type { AbortSignal, Event, EventTarget } from "./part-021.ts";
import type { Element } from "./part-023.ts";
import type { DOMRect } from "./part-024.ts";
import type { CacheStorage } from "./part-025.ts";
import type { EncodedAudioChunk, VideoFrame } from "./part-027.ts";
import type { DOMStringMap, HTMLElement } from "./part-028.ts";
import type { HTMLImageElement, HTMLVideoElement } from "./part-029.ts";
import type { HTMLCanvasElement } from "./part-031.ts";
import type { OffscreenCanvas } from "./part-032.ts";
import type { BroadcastChannel, ImageBitmap, ImageData } from "./part-034.ts";
import type { SharedWorker, Storage } from "./part-035.ts";
import type { GeolocationPosition, GeolocationPositionError } from "./part-037.ts";
import type { URL } from "./part-038.ts";
import type { ActivationBlockersMixinBlockerReason, MediaStream } from "./part-039.ts";
import type { AudioDecoderConfig, AudioDecoderInit, AudioDecoderSupport, BarcodeDetectorOptions, BarcodeFormat } from "./part-040.ts";
import type { BitrateMode, BlobEventInit, CharacterBoundsUpdateEventInit, CodecState } from "./part-041.ts";
import type { DetectedBarcode } from "./part-042.ts";
import type { EditContextInit, EventInit, FocusOptions } from "./part-043.ts";
import type { InkPresenterParam, InkTrailStyle } from "./part-046.ts";
import type { MediaRecorderOptions } from "./part-047.ts";
import type { ObservableInspector, PermissionState } from "./part-049.ts";
import type { PromptResponseObject } from "./part-050.ts";
import type { RecordingState, RenderBlockingStatusType } from "./part-052.ts";
import type { SharedWorkerOptions, StorageBucketOptions, StorageEstimate, SubscribeOptions, SubscriptionObserver, TextFormatInit, TextFormatUpdateEventInit, TextUpdateEventInit } from "./part-053.ts";
import type { UnderlineStyle, UnderlineThickness } from "./part-054.ts";

export interface Subscriber {
	next(value: unknown): void;
	error(error: unknown): void;
	complete(): void;
	addTeardown(teardown: Function): void;
	readonly active: boolean;
	readonly signal: AbortSignal;
}

export interface SubscriberConstructor extends Function {
	readonly prototype: Subscriber;
}

export interface Observable {
	subscribe(observer?: Function | SubscriptionObserver, options?: SubscribeOptions): void;
	takeUntil(value: unknown): Observable;
	map(mapper: Function): Observable;
	filter(predicate: Function): Observable;
	take(amount: number): Observable;
	drop(amount: number): Observable;
	flatMap(mapper: Function): Observable;
	switchMap(mapper: Function): Observable;
	inspect(inspectorUnion?: Function | ObservableInspector): Observable;
	catch(callback: Function): Observable;
	finally(callback: Function): Observable;
	toArray(options?: SubscribeOptions): Promise<Iterable<unknown>>;
	forEach(callback: Function, options?: SubscribeOptions): Promise<void>;
	every(predicate: Function, options?: SubscribeOptions): Promise<boolean>;
	first(options?: SubscribeOptions): Promise<unknown>;
	last(options?: SubscribeOptions): Promise<unknown>;
	find(predicate: Function, options?: SubscribeOptions): Promise<unknown>;
	some(predicate: Function, options?: SubscribeOptions): Promise<boolean>;
	reduce(reducer: Function, initialValue?: unknown, options?: SubscribeOptions): Promise<unknown>;
}

export interface ObservableConstructor extends Function {
	new (callback: Function): Observable;
	readonly prototype: Observable;
	from(value: unknown): Observable;
}

export interface Ink {
	requestPresenter(param?: InkPresenterParam): Promise<DelegatedInkTrailPresenter>;
}

export interface InkConstructor extends Function {
	readonly prototype: Ink;
}

export interface DelegatedInkTrailPresenter {
	readonly presentationArea: Element | null;
	updateInkTrailStartPoint(event: PointerEvent, style: InkTrailStyle): void;
}

export interface DelegatedInkTrailPresenterConstructor extends Function {
	readonly prototype: DelegatedInkTrailPresenter;
}

export interface EditContext extends EventTarget {
	updateText(rangeStart: number, rangeEnd: number, text: string): void;
	updateSelection(start: number, end: number): void;
	updateControlBounds(controlBounds: DOMRect): void;
	updateSelectionBounds(selectionBounds: DOMRect): void;
	updateCharacterBounds(rangeStart: number, characterBounds: Iterable<DOMRect>): void;
	attachedElements(): Iterable<HTMLElement>;
	readonly text: string;
	readonly selectionStart: number;
	readonly selectionEnd: number;
	readonly characterBoundsRangeStart: number;
	characterBounds(): Iterable<DOMRect>;
	ontextupdate: unknown;
	ontextformatupdate: unknown;
	oncharacterboundsupdate: unknown;
	oncompositionstart: unknown;
	oncompositionend: unknown;
}

export interface EditContextConstructor extends Function {
	new (options?: EditContextInit): EditContext;
	readonly prototype: EditContext;
}

export interface TextUpdateEvent extends Event {
	readonly updateRangeStart: number;
	readonly updateRangeEnd: number;
	readonly text: string;
	readonly selectionStart: number;
	readonly selectionEnd: number;
}

export interface TextUpdateEventConstructor extends Function {
	new (type: string, options?: TextUpdateEventInit): TextUpdateEvent;
	readonly prototype: TextUpdateEvent;
}

export interface TextFormat {
	readonly rangeStart: number;
	readonly rangeEnd: number;
	readonly underlineStyle: UnderlineStyle;
	readonly underlineThickness: UnderlineThickness;
}

export interface TextFormatConstructor extends Function {
	new (options?: TextFormatInit): TextFormat;
	readonly prototype: TextFormat;
}

export interface TextFormatUpdateEvent extends Event {
	getTextFormats(): Iterable<TextFormat>;
}

export interface TextFormatUpdateEventConstructor extends Function {
	new (type: string, options?: TextFormatUpdateEventInit): TextFormatUpdateEvent;
	readonly prototype: TextFormatUpdateEvent;
}

export interface CharacterBoundsUpdateEvent extends Event {
	readonly rangeStart: number;
	readonly rangeEnd: number;
}

export interface CharacterBoundsUpdateEventConstructor extends Function {
	new (type: string, options?: CharacterBoundsUpdateEventInit): CharacterBoundsUpdateEvent;
	readonly prototype: CharacterBoundsUpdateEvent;
}

export interface MathMLElement extends Element {
	readonly style: CSSStyleDeclaration;
	readonly attributeStyleMap?: StylePropertyMap;
	onselectstart?: unknown;
	onanimationstart: unknown;
	onanimationiteration: unknown;
	onanimationend: unknown;
	onanimationcancel?: unknown;
	ontransitionrun: unknown;
	ontransitionstart: unknown;
	ontransitionend: unknown;
	ontransitioncancel: unknown;
	onbeforexrselect?: unknown;
	onpointerover: unknown;
	onpointerenter: unknown;
	onpointerdown: unknown;
	onpointermove: unknown;
	onpointerrawupdate?: unknown;
	onpointerup: unknown;
	onpointercancel: unknown;
	onpointerout: unknown;
	onpointerleave: unknown;
	ongotpointercapture: unknown;
	onlostpointercapture: unknown;
	ontouchstart?: unknown;
	ontouchend?: unknown;
	ontouchmove?: unknown;
	ontouchcancel?: unknown;
	onauxclick?: unknown;
	onbeforeinput: unknown;
	onbeforematch?: unknown;
	onblur: unknown;
	onclick: unknown;
	oncontextmenu?: unknown;
	oncopy: unknown;
	oncut: unknown;
	ondblclick: unknown;
	onfocus: unknown;
	oninput: unknown;
	onkeydown: unknown;
	onkeypress?: unknown;
	onkeyup: unknown;
	onmousedown: unknown;
	onmouseenter: unknown;
	onmouseleave: unknown;
	onmousemove: unknown;
	onmouseout: unknown;
	onmouseover: unknown;
	onmouseup: unknown;
	onpaste: unknown;
	onscroll: unknown;
	onscrollend?: unknown;
	onsecuritypolicyviolation: unknown;
	onwheel?: unknown;
	readonly dataset: DOMStringMap;
	nonce?: string;
	autofocus: boolean;
	tabIndex: number;
	focus(options?: FocusOptions): void;
	blur(): void;
}

export interface MathMLElementConstructor extends Function {
	readonly prototype: MathMLElement;
}

export interface PerformanceResourceTiming extends PerformanceEntry {
	readonly initiatorType: string;
	readonly deliveryType?: string;
	readonly nextHopProtocol: string;
	readonly workerStart: number;
	readonly redirectStart: number;
	readonly redirectEnd: number;
	readonly fetchStart: number;
	readonly domainLookupStart: number;
	readonly domainLookupEnd: number;
	readonly connectStart: number;
	readonly connectEnd: number;
	readonly secureConnectionStart: number;
	readonly requestStart: number;
	readonly finalResponseHeadersStart?: number;
	readonly firstInterimResponseStart?: number;
	readonly responseStart: number;
	readonly responseEnd: number;
	readonly workerRouterEvaluationStart?: number;
	readonly workerCacheLookupStart?: number;
	readonly workerMatchedRouterSource?: string;
	readonly workerFinalRouterSource?: string;
	readonly transferSize: number;
	readonly encodedBodySize: number;
	readonly decodedBodySize: number;
	readonly responseStatus?: number;
	readonly renderBlockingStatus?: RenderBlockingStatusType;
	readonly contentType?: string;
	readonly contentEncoding?: string;
	toJSON(): unknown;
	readonly serverTiming: Iterable<PerformanceServerTiming>;
}

export interface PerformanceResourceTimingConstructor extends Function {
	readonly prototype: PerformanceResourceTiming;
}

export interface MediaRecorder extends EventTarget {
	readonly stream: MediaStream;
	readonly mimeType: string;
	readonly state: RecordingState;
	onstart: unknown;
	onstop: unknown;
	ondataavailable: unknown;
	onpause: unknown;
	onresume: unknown;
	onerror?: unknown;
	readonly videoBitsPerSecond: number;
	readonly audioBitsPerSecond: number;
	readonly audioBitrateMode?: BitrateMode;
	start(timeslice?: number): void;
	stop(): void;
	pause(): void;
	resume(): void;
	requestData(): void;
}

export interface MediaRecorderConstructor extends Function {
	new (stream: MediaStream, options?: MediaRecorderOptions): MediaRecorder;
	readonly prototype: MediaRecorder;
	isTypeSupported(type: string): boolean;
}

export interface BlobEvent extends Event {
	readonly data: Blob;
	readonly timecode?: number;
}

export interface BlobEventConstructor extends Function {
	new (type: string, eventInitDict: BlobEventInit): BlobEvent;
	readonly prototype: BlobEvent;
}

export interface HTMLGeolocationElement extends HTMLElement {
	readonly position: GeolocationPosition | null;
	readonly error: GeolocationPositionError | null;
	autolocate: boolean;
	watch: boolean;
	onlocation: unknown;
	readonly isValid: boolean;
	readonly invalidReason: ActivationBlockersMixinBlockerReason;
	onvalidationstatuschange: unknown;
	readonly initialPermissionStatus: PermissionState;
	readonly permissionStatus: PermissionState;
	onpromptaction: unknown;
	onpromptdismiss: unknown;
}

export interface HTMLGeolocationElementConstructor extends Function {
	readonly prototype: HTMLGeolocationElement;
}

export interface StorageManager {
	persisted(): Promise<boolean>;
	persist(): Promise<boolean>;
	estimate(): Promise<StorageEstimate>;
	getDirectory(): Promise<FileSystemDirectoryHandle>;
}

export interface StorageManagerConstructor extends Function {
	readonly prototype: StorageManager;
}

export interface StorageBucketManager {
	open(name: string, options?: StorageBucketOptions): Promise<StorageBucket>;
	keys(): Promise<Iterable<string>>;
	delete(name: string): Promise<void>;
}

export interface StorageBucketManagerConstructor extends Function {
	readonly prototype: StorageBucketManager;
}

export interface StorageBucket {
	readonly name: string;
	persist(): Promise<boolean>;
	persisted(): Promise<boolean>;
	estimate(): Promise<StorageEstimate>;
	setExpires(expires: number): Promise<void>;
	expires(): Promise<number | null>;
	readonly indexedDB: IDBFactory;
	readonly caches: CacheStorage;
	getDirectory(): Promise<FileSystemDirectoryHandle>;
}

export interface StorageBucketConstructor extends Function {
	readonly prototype: StorageBucket;
}

export interface StorageAccessHandle {
	readonly sessionStorage: Storage;
	readonly localStorage: Storage;
	readonly indexedDB: IDBFactory;
	readonly locks: LockManager;
	readonly caches: CacheStorage;
	getDirectory(): Promise<FileSystemDirectoryHandle>;
	estimate(): Promise<StorageEstimate>;
	createObjectURL(obj: Blob | MediaSource): string;
	revokeObjectURL(url: string): void;
	BroadcastChannel(name: string): BroadcastChannel;
	SharedWorker?(scriptURL: string | URL, options?: string | SharedWorkerOptions): SharedWorker;
}

export interface StorageAccessHandleConstructor extends Function {
	readonly prototype: StorageAccessHandle;
}

export interface BeforeInstallPromptEvent extends Event {
	prompt?(): Promise<PromptResponseObject>;
}

export interface BeforeInstallPromptEventConstructor extends Function {
	new (type: string, eventInitDict?: EventInit): BeforeInstallPromptEvent;
	readonly prototype: BeforeInstallPromptEvent;
}

export interface BarcodeDetector {
	detect(image: HTMLImageElement | SVGImageElement | HTMLVideoElement | HTMLCanvasElement | ImageBitmap | OffscreenCanvas | VideoFrame | Blob | ImageData): Promise<Iterable<DetectedBarcode>>;
}

export interface BarcodeDetectorConstructor extends Function {
	new (barcodeDetectorOptions?: BarcodeDetectorOptions): BarcodeDetector;
	readonly prototype: BarcodeDetector;
	getSupportedFormats(): Promise<Iterable<BarcodeFormat>>;
}

export interface AudioDecoder extends EventTarget {
	readonly state: CodecState;
	readonly decodeQueueSize: number;
	ondequeue?: unknown;
	configure(config: AudioDecoderConfig): void;
	decode(chunk: EncodedAudioChunk): void;
	flush(): Promise<void>;
	reset(): void;
	close(): void;
}

export interface AudioDecoderConstructor extends Function {
	new (init: AudioDecoderInit): AudioDecoder;
	readonly prototype: AudioDecoder;
	isConfigSupported(config: AudioDecoderConfig): Promise<AudioDecoderSupport>;
}

