// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { BackgroundFetchManager } from "./part-003.ts";
import type { ContentIndex, CookieStore, CookieStoreManager, SyncManager } from "./part-004.ts";
import type { CSSNumericValue } from "./part-006.ts";
import type { AbortController, AbortSignal, Event, EventTarget, Node } from "./part-008.ts";
import type { Element, Range, StaticRange } from "./part-010.ts";
import type { Request, Response } from "./part-012.ts";
import type { HTMLElement } from "./part-014.ts";
import type { MessagePort, WorkerGlobalScope } from "./part-021.ts";
import type { PeriodicSyncManager } from "./part-025.ts";
import type { PushManager } from "./part-026.ts";
import type { ReadableStream, WritableStream } from "./part-028.ts";
import type { TrustedScriptURL, URL } from "./part-029.ts";
import type { AnimationTimeline, PaymentManager } from "./part-030.ts";
import type { CacheQueryOptions, CaptureStartFocusBehavior, ClientQueryOptions, ClientType } from "./part-041.ts";
import type { DocumentVisibilityState, ExtendableEventInit, ExtendableMessageEventInit, FetchEventInit, FrameType } from "./part-043.ts";
import type { GetComposedRangesOptions, GetNotificationOptions } from "./part-045.ts";
import type { MultiCacheQueryOptions, NavigationPreloadState } from "./part-048.ts";
import type { NotificationOptions, OrientationLockType, OrientationType } from "./part-049.ts";
import type { RegistrationOptions, RouterRule, ScrollAxis, ScrollTimelineOptions, SerialInputSignals, SerialOptions } from "./part-052.ts";
import type { SerialOutputSignals, SerialPortInfo, SerialPortRequestOptions, ServiceWorkerState, ServiceWorkerUpdateViaCache, StructuredSerializeOptions, TaskControllerInit, TaskPriority, TaskSignalAnyInit } from "./part-053.ts";
import type { ViewTimelineOptions, WakeLockType } from "./part-055.ts";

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

export interface CaptureController extends EventTarget {
	setFocusBehavior(focusBehavior: CaptureStartFocusBehavior): void;
	getSupportedZoomLevels?(): Iterable<number>;
	readonly zoomLevel?: number | null;
	increaseZoomLevel?(): Promise<void>;
	decreaseZoomLevel?(): Promise<void>;
	resetZoomLevel?(): Promise<void>;
	onzoomlevelchange?: unknown;
	forwardWheel?(element: HTMLElement | null): Promise<void>;
}

export interface CaptureControllerConstructor extends Function {
	new (): CaptureController;
	new (): CaptureController;
	readonly prototype: CaptureController;
}

export interface ScreenOrientation extends EventTarget {
	lock?(orientation: OrientationLockType): Promise<void>;
	unlock?(): void;
	readonly type: OrientationType;
	readonly angle: number;
	onchange: unknown;
}

export interface ScreenOrientationConstructor extends Function {
	readonly prototype: ScreenOrientation;
}

export interface WakeLock {
	request(type?: WakeLockType): Promise<WakeLockSentinel>;
}

export interface WakeLockConstructor extends Function {
	readonly prototype: WakeLock;
}

export interface WakeLockSentinel extends EventTarget {
	readonly released?: boolean;
	readonly type: WakeLockType;
	release(): Promise<void>;
	onrelease: unknown;
}

export interface WakeLockSentinelConstructor extends Function {
	readonly prototype: WakeLockSentinel;
}

export interface ScrollTimeline extends AnimationTimeline {
	readonly source: Element | null;
	readonly axis: ScrollAxis;
}

export interface ScrollTimelineConstructor extends Function {
	new (options?: ScrollTimelineOptions): ScrollTimeline;
	readonly prototype: ScrollTimeline;
}

export interface ViewTimeline extends ScrollTimeline {
	readonly subject: Element;
	readonly startOffset: CSSNumericValue;
	readonly endOffset: CSSNumericValue;
}

export interface ViewTimelineConstructor extends Function {
	new (options: ViewTimelineOptions): ViewTimeline;
	readonly prototype: ViewTimeline;
}

export interface FragmentDirective {

}

export interface FragmentDirectiveConstructor extends Function {
	readonly prototype: FragmentDirective;
}

export interface Selection {
	readonly anchorNode: Node | null;
	readonly anchorOffset: number;
	readonly focusNode: Node | null;
	readonly focusOffset: number;
	readonly isCollapsed: boolean;
	readonly rangeCount: number;
	readonly type: string;
	readonly direction?: string;
	getRangeAt(index: number): Range;
	addRange(range: Range): void;
	removeRange(range: Range): void;
	removeAllRanges(): void;
	empty(): void;
	getComposedRanges?(options?: GetComposedRangesOptions): Iterable<StaticRange>;
	collapse(node: Node | null, offset?: number): void;
	setPosition(node: Node | null, offset?: number): void;
	collapseToStart(): void;
	collapseToEnd(): void;
	extend(node: Node, offset?: number): void;
	setBaseAndExtent(anchorNode: Node, anchorOffset: number, focusNode: Node, focusOffset: number): void;
	selectAllChildren(node: Node): void;
	modify(alter?: string, direction?: string, granularity?: string): void;
	deleteFromDocument(): void;
	containsNode(node: Node, allowPartialContainment?: boolean): boolean;
}

export interface SelectionConstructor extends Function {
	readonly prototype: Selection;
}

export interface Serial extends EventTarget {
	getPorts(): Promise<Iterable<SerialPort>>;
	requestPort(options?: SerialPortRequestOptions): Promise<SerialPort>;
}

export interface SerialConstructor extends Function {
	readonly prototype: Serial;
}

export interface SerialPort extends EventTarget {
	onconnect: unknown;
	ondisconnect: unknown;
	readonly connected?: boolean;
	readonly readable: ReadableStream | null;
	readonly writable: WritableStream | null;
	getInfo(): SerialPortInfo;
	open(options: SerialOptions): Promise<void>;
	setSignals(signals?: SerialOutputSignals): Promise<void>;
	getSignals(): Promise<SerialInputSignals>;
	close(): Promise<void>;
	forget?(): Promise<void>;
}

export interface SerialPortConstructor extends Function {
	readonly prototype: SerialPort;
}

export interface PerformanceServerTiming {
	readonly name: string;
	readonly duration: number;
	readonly description: string;
	toJSON(): unknown;
}

export interface PerformanceServerTimingConstructor extends Function {
	readonly prototype: PerformanceServerTiming;
}

export interface ServiceWorker extends EventTarget {
	readonly scriptURL: string;
	readonly state: ServiceWorkerState;
	postMessage(message: unknown, transfer: Iterable<unknown>): void;
	postMessage(message: unknown, options?: StructuredSerializeOptions): void;
	onstatechange: unknown;
	onerror: unknown;
}

export interface ServiceWorkerConstructor extends Function {
	readonly prototype: ServiceWorker;
}

export interface ServiceWorkerRegistration extends EventTarget {
	readonly installing: ServiceWorker | null;
	readonly waiting: ServiceWorker | null;
	readonly active: ServiceWorker | null;
	readonly navigationPreload: NavigationPreloadManager;
	readonly scope: string;
	readonly updateViaCache: ServiceWorkerUpdateViaCache;
	update(): Promise<ServiceWorkerRegistration>;
	unregister(): Promise<boolean>;
	onupdatefound: unknown;
	readonly backgroundFetch?: BackgroundFetchManager;
	readonly sync?: SyncManager;
	readonly index?: ContentIndex;
	readonly cookies?: CookieStoreManager;
	showNotification(title: string, options?: NotificationOptions): Promise<void>;
	getNotifications(filter?: GetNotificationOptions): Promise<Iterable<EventTarget>>;
	readonly periodicSync?: PeriodicSyncManager;
	readonly paymentManager?: PaymentManager;
	readonly pushManager: PushManager;
}

export interface ServiceWorkerRegistrationConstructor extends Function {
	readonly prototype: ServiceWorkerRegistration;
}

export interface ServiceWorkerContainer extends EventTarget {
	readonly controller: ServiceWorker | null;
	readonly ready: Promise<ServiceWorkerRegistration>;
	register(scriptURL: TrustedScriptURL | string | URL, options?: RegistrationOptions): Promise<ServiceWorkerRegistration>;
	getRegistration(clientURL?: string | URL): Promise<ServiceWorkerRegistration | undefined>;
	getRegistrations(): Promise<Iterable<ServiceWorkerRegistration>>;
	startMessages(): void;
	oncontrollerchange: unknown;
	onmessage: unknown;
	onmessageerror: unknown;
}

export interface ServiceWorkerContainerConstructor extends Function {
	readonly prototype: ServiceWorkerContainer;
}

export interface NavigationPreloadManager {
	enable(): Promise<void>;
	disable(): Promise<void>;
	setHeaderValue(value: string): Promise<void>;
	getState(): Promise<NavigationPreloadState>;
}

export interface NavigationPreloadManagerConstructor extends Function {
	readonly prototype: NavigationPreloadManager;
}

export interface ServiceWorkerGlobalScope extends WorkerGlobalScope {
	readonly clients: Clients;
	readonly registration: ServiceWorkerRegistration;
	readonly serviceWorker?: ServiceWorker;
	skipWaiting(): Promise<void>;
	oninstall: unknown;
	onactivate: unknown;
	onfetch: unknown;
	onmessage: unknown;
	onmessageerror?: unknown;
	onbackgroundfetchsuccess?: unknown;
	onbackgroundfetchfail?: unknown;
	onbackgroundfetchabort?: unknown;
	onbackgroundfetchclick?: unknown;
	onsync?: unknown;
	oncontentdelete?: unknown;
	readonly cookieStore?: CookieStore;
	oncookiechange?: unknown;
	onnotificationclick?: unknown;
	onnotificationclose?: unknown;
	onperiodicsync?: unknown;
	onpush: unknown;
	onpushsubscriptionchange?: unknown;
	oncanmakepayment?: unknown;
	onpaymentrequest?: unknown;
}

export interface ServiceWorkerGlobalScopeConstructor extends Function {
	readonly prototype: ServiceWorkerGlobalScope;
}

export interface Client {
	readonly url: string;
	readonly frameType: FrameType;
	readonly id: string;
	readonly type: ClientType;
	postMessage(message: unknown, transfer: Iterable<unknown>): void;
	postMessage(message: unknown, options?: StructuredSerializeOptions): void;
}

export interface ClientConstructor extends Function {
	readonly prototype: Client;
}

export interface WindowClient extends Client {
	readonly visibilityState: DocumentVisibilityState;
	readonly focused: boolean;
	readonly ancestorOrigins?: Iterable<string>;
	focus(): Promise<WindowClient>;
	navigate(url: string | URL): Promise<WindowClient | null>;
}

export interface WindowClientConstructor extends Function {
	readonly prototype: WindowClient;
}

export interface Clients {
	get(id: string): Promise<Client | undefined>;
	matchAll(options?: ClientQueryOptions): Promise<Iterable<Client>>;
	openWindow(url: string | URL): Promise<WindowClient | null>;
	claim(): Promise<void>;
}

export interface ClientsConstructor extends Function {
	readonly prototype: Clients;
}

export interface ExtendableEvent extends Event {

}

export interface ExtendableEventConstructor extends Function {
	new (type: string, eventInitDict?: ExtendableEventInit): ExtendableEvent;
	readonly prototype: ExtendableEvent;
}

export interface InstallEvent extends ExtendableEvent {
	addRoutes?(rules: RouterRule | Iterable<RouterRule>): Promise<void>;
}

export interface InstallEventConstructor extends Function {
	new (type: string, eventInitDict?: ExtendableEventInit): InstallEvent;
	readonly prototype: InstallEvent;
}

export interface FetchEvent extends ExtendableEvent {
	readonly request: Request;
	readonly preloadResponse: Promise<unknown>;
	readonly clientId: string;
	readonly resultingClientId: string;
	readonly handled: Promise<void>;
}

export interface FetchEventConstructor extends Function {
	new (type: string, eventInitDict: FetchEventInit): FetchEvent;
	readonly prototype: FetchEvent;
}

export interface ExtendableMessageEvent extends ExtendableEvent {
	readonly data: unknown;
	readonly origin: string;
	readonly lastEventId: string;
	readonly source: Client | ServiceWorker | MessagePort | null;
	readonly ports: Iterable<MessagePort>;
}

export interface ExtendableMessageEventConstructor extends Function {
	new (type: string, eventInitDict?: ExtendableMessageEventInit): ExtendableMessageEvent;
	readonly prototype: ExtendableMessageEvent;
}

export interface Cache {
	match(request: Request | string | URL, options?: CacheQueryOptions): Promise<Response | undefined>;
	matchAll(request?: Request | string | URL, options?: CacheQueryOptions): Promise<Iterable<Response>>;
	add(request: Request | string | URL): Promise<void>;
	addAll(requests: Iterable<Request | string | URL>): Promise<void>;
	put(request: Request | string | URL, response: Response): Promise<void>;
	delete(request: Request | string | URL, options?: CacheQueryOptions): Promise<boolean>;
	keys(request?: Request | string | URL, options?: CacheQueryOptions): Promise<Iterable<Request>>;
}

export interface CacheConstructor extends Function {
	readonly prototype: Cache;
}

export interface CacheStorage {
	match(request: Request | string | URL, options?: MultiCacheQueryOptions): Promise<Response | undefined>;
	has(cacheName: string): Promise<boolean>;
	open(cacheName: string): Promise<Cache>;
	delete(cacheName: string): Promise<boolean>;
	keys(): Promise<Iterable<string>>;
}

export interface CacheStorageConstructor extends Function {
	readonly prototype: CacheStorage;
}

