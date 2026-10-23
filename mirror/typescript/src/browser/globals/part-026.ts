// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Blob, IDBFactory } from "./part-000.ts";
import type { Event, EventTarget } from "./part-008.ts";
import type { Element } from "./part-010.ts";
import type { DOMRectReadOnly, FileSystemDirectoryHandle } from "./part-013.ts";
import type { Window } from "./part-020.ts";
import type { BroadcastChannel } from "./part-021.ts";
import type { SharedWorker, Storage } from "./part-022.ts";
import type { MediaSource } from "./part-023.ts";
import type { PerformanceEntry } from "./part-025.ts";
import type { CacheStorage, ExtendableEvent, PerformanceServerTiming } from "./part-027.ts";
import type { ReadableStream } from "./part-028.ts";
import type { UIEvent, URL } from "./part-029.ts";
import type { LockManager } from "./part-030.ts";
import type { Availability } from "./part-040.ts";
import type { BinaryType } from "./part-041.ts";
import type { LanguageModelAppendOptions, LanguageModelCloneOptions, LanguageModelCreateCoreOptions, LanguageModelCreateOptions, LanguageModelMessage, LanguageModelMessageContent } from "./part-046.ts";
import type { LanguageModelPromptOptions } from "./part-047.ts";
import type { MouseEventInit } from "./part-048.ts";
import type { PermissionState, PresentationConnectionAvailableEventInit, PresentationConnectionCloseEventInit, PresentationConnectionCloseReason, PresentationConnectionState, PushEncryptionKeyName, PushEventInit, PushSubscriptionChangeEventInit, PushSubscriptionJSON } from "./part-050.ts";
import type { PushSubscriptionOptionsInit } from "./part-051.ts";
import type { RemotePlaybackState, RenderBlockingStatusType, Report, ReportingObserverOptions, ResizeObserverOptions, SchedulerPostTaskOptions } from "./part-052.ts";
import type { SharedWorkerOptions, StorageEstimate, TaskPriority, TaskPriorityChangeEventInit } from "./part-053.ts";
import type { WheelEventInit } from "./part-055.ts";

export interface MouseEvent extends UIEvent {
	readonly screenX: number;
	readonly screenY: number;
	readonly clientX: number;
	readonly clientY: number;
	readonly layerX: number;
	readonly layerY: number;
	readonly ctrlKey: boolean;
	readonly shiftKey: boolean;
	readonly altKey: boolean;
	readonly metaKey: boolean;
	readonly button: number;
	readonly buttons: number;
	readonly relatedTarget: EventTarget | null;
	getModifierState(keyArg: string): boolean;
	readonly pageX: number;
	readonly pageY: number;
	readonly x: number;
	readonly y: number;
	readonly offsetX: number;
	readonly offsetY: number;
	initMouseEvent?(typeArg: string, bubblesArg?: boolean, cancelableArg?: boolean, viewArg?: Window | null, detailArg?: number, screenXArg?: number, screenYArg?: number, clientXArg?: number, clientYArg?: number, ctrlKeyArg?: boolean, altKeyArg?: boolean, shiftKeyArg?: boolean, metaKeyArg?: boolean, buttonArg?: number, relatedTargetArg?: EventTarget | null): void;
	readonly movementX?: number;
	readonly movementY?: number;
}

export interface MouseEventConstructor extends Function {
	new (type: string, eventInitDict?: MouseEventInit): MouseEvent;
	readonly prototype: MouseEvent;
}

export interface WheelEvent extends MouseEvent {
	readonly deltaX: number;
	readonly deltaY: number;
	readonly deltaZ: number;
	readonly deltaMode: number;
	readonly momentum?: boolean;
}

export interface WheelEventConstructor extends Function {
	new (type: string, eventInitDict?: WheelEventInit): WheelEvent;
	readonly prototype: WheelEvent;
}

export interface Presentation {
	defaultRequest: PresentationRequest | null;
	readonly receiver?: PresentationReceiver | null;
}

export interface PresentationConstructor extends Function {
	readonly prototype: Presentation;
}

export interface PresentationRequest extends EventTarget {
	start(): Promise<PresentationConnection>;
	reconnect(presentationId: string | URL): Promise<PresentationConnection>;
	getAvailability(): Promise<PresentationAvailability>;
	onconnectionavailable: unknown;
}

export interface PresentationRequestConstructor extends Function {
	new (url: string | URL): PresentationRequest;
	new (urls: Iterable<string | URL>): PresentationRequest;
	readonly prototype: PresentationRequest;
}

export interface PresentationAvailability extends EventTarget {
	readonly value: boolean;
	onchange: unknown;
}

export interface PresentationAvailabilityConstructor extends Function {
	readonly prototype: PresentationAvailability;
}

export interface PresentationConnectionAvailableEvent extends Event {
	readonly connection: PresentationConnection;
}

export interface PresentationConnectionAvailableEventConstructor extends Function {
	new (type: string, eventInitDict: PresentationConnectionAvailableEventInit): PresentationConnectionAvailableEvent;
	readonly prototype: PresentationConnectionAvailableEvent;
}

export interface PresentationConnection extends EventTarget {
	readonly id: string;
	readonly url?: string;
	readonly state: PresentationConnectionState;
	close?(): void;
	terminate?(): void;
	onconnect?: unknown;
	onclose?: unknown;
	onterminate?: unknown;
	binaryType: BinaryType;
	onmessage: unknown;
	send(message: string): void;
	send(data: Blob): void;
	send(data: unknown): void;
	send(data: ArrayBufferView): void;
}

export interface PresentationConnectionConstructor extends Function {
	readonly prototype: PresentationConnection;
}

export interface PresentationConnectionCloseEvent extends Event {
	readonly reason: PresentationConnectionCloseReason;
	readonly message: string;
}

export interface PresentationConnectionCloseEventConstructor extends Function {
	new (type: string, eventInitDict: PresentationConnectionCloseEventInit): PresentationConnectionCloseEvent;
	readonly prototype: PresentationConnectionCloseEvent;
}

export interface PresentationReceiver {
	readonly connectionList: Promise<PresentationConnectionList>;
}

export interface PresentationReceiverConstructor extends Function {
	readonly prototype: PresentationReceiver;
}

export interface PresentationConnectionList extends EventTarget {
	readonly connections: Iterable<PresentationConnection>;
	onconnectionavailable: unknown;
}

export interface PresentationConnectionListConstructor extends Function {
	readonly prototype: PresentationConnectionList;
}

export interface LanguageModel extends EventTarget {
	prompt(input: Iterable<LanguageModelMessage> | string, options?: LanguageModelPromptOptions): Promise<string | Iterable<LanguageModelMessageContent>>;
	promptStreaming(input: Iterable<LanguageModelMessage> | string, options?: LanguageModelPromptOptions): ReadableStream;
	append(input: Iterable<LanguageModelMessage> | string, options?: LanguageModelAppendOptions): Promise<void>;
	measureContextUsage(input: Iterable<LanguageModelMessage> | string, options?: LanguageModelPromptOptions): Promise<number>;
	readonly contextUsage: number;
	readonly contextWindow: number;
	oncontextoverflow: unknown;
	clone(options?: LanguageModelCloneOptions): Promise<LanguageModel>;
	destroy(): void;
}

export interface LanguageModelConstructor extends Function {
	readonly prototype: LanguageModel;
	create(options?: LanguageModelCreateOptions): Promise<LanguageModel>;
	availability(options?: LanguageModelCreateCoreOptions): Promise<Availability>;
}

export interface PushManager {
	subscribe(options?: PushSubscriptionOptionsInit): Promise<PushSubscription>;
	getSubscription(): Promise<PushSubscription | null>;
	permissionState(options?: PushSubscriptionOptionsInit): Promise<PermissionState>;
}

export interface PushManagerConstructor extends Function {
	readonly prototype: PushManager;
	readonly supportedContentEncodings?: Iterable<string>;
}

export interface PushSubscriptionOptions {
	readonly userVisibleOnly?: boolean;
	readonly applicationServerKey: ArrayBuffer | null;
}

export interface PushSubscriptionOptionsConstructor extends Function {
	readonly prototype: PushSubscriptionOptions;
}

export interface PushSubscription {
	readonly endpoint: string;
	readonly expirationTime: number | null;
	readonly options: PushSubscriptionOptions;
	getKey(name: PushEncryptionKeyName): ArrayBuffer | null;
	unsubscribe(): Promise<boolean>;
	toJSON(): PushSubscriptionJSON;
}

export interface PushSubscriptionConstructor extends Function {
	readonly prototype: PushSubscription;
}

export interface PushMessageData {
	arrayBuffer(): ArrayBuffer;
	blob(): Blob;
	bytes?(): Uint8Array;
	json(): unknown;
	text(): string;
}

export interface PushMessageDataConstructor extends Function {
	readonly prototype: PushMessageData;
}

export interface PushEvent extends ExtendableEvent {
	readonly data: PushMessageData | null;
	readonly notification?: EventTarget | null;
}

export interface PushEventConstructor extends Function {
	new (type: string, eventInitDict?: PushEventInit): PushEvent;
	readonly prototype: PushEvent;
}

export interface PushSubscriptionChangeEvent extends ExtendableEvent {
	readonly newSubscription: PushSubscription | null;
	readonly oldSubscription: PushSubscription | null;
}

export interface PushSubscriptionChangeEventConstructor extends Function {
	new (type: string, eventInitDict?: PushSubscriptionChangeEventInit): PushSubscriptionChangeEvent;
	readonly prototype: PushSubscriptionChangeEvent;
}

export interface XRCamera {
	readonly width: number;
	readonly height: number;
}

export interface XRCameraConstructor extends Function {
	readonly prototype: XRCamera;
}

export interface RemotePlayback extends EventTarget {
	watchAvailability(callback: Function): Promise<number>;
	cancelWatchAvailability(id?: number): Promise<void>;
	readonly state: RemotePlaybackState;
	onconnecting: unknown;
	onconnect: unknown;
	ondisconnect: unknown;
	prompt(): Promise<void>;
}

export interface RemotePlaybackConstructor extends Function {
	readonly prototype: RemotePlayback;
}

export interface ReportingObserver {
	observe(): void;
	disconnect(): void;
	takeRecords(): Iterable<Report>;
}

export interface ReportingObserverConstructor extends Function {
	new (callback: Function, options?: ReportingObserverOptions): ReportingObserver;
	readonly prototype: ReportingObserver;
}

export interface IdleDeadline {
	timeRemaining(): number;
	readonly didTimeout: boolean;
}

export interface IdleDeadlineConstructor extends Function {
	readonly prototype: IdleDeadline;
}

export interface ResizeObserver {
	observe(target: Element, options?: ResizeObserverOptions): void;
	unobserve(target: Element): void;
	disconnect(): void;
}

export interface ResizeObserverConstructor extends Function {
	new (callback: Function): ResizeObserver;
	readonly prototype: ResizeObserver;
}

export interface ResizeObserverEntry {
	readonly target: Element;
	readonly contentRect: DOMRectReadOnly;
	readonly borderBoxSize: Iterable<ResizeObserverSize>;
	readonly contentBoxSize: Iterable<ResizeObserverSize>;
	readonly devicePixelContentBoxSize?: Iterable<ResizeObserverSize>;
}

export interface ResizeObserverEntryConstructor extends Function {
	readonly prototype: ResizeObserverEntry;
}

export interface ResizeObserverSize {
	readonly inlineSize: number;
	readonly blockSize: number;
}

export interface ResizeObserverSizeConstructor extends Function {
	readonly prototype: ResizeObserverSize;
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

