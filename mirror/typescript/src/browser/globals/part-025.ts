// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { PeriodicSyncManager } from "./part-004.ts";
import type { TrustedScriptURL } from "./part-005.ts";
import type { CookieStore, CookieStoreManager } from "./part-007.ts";
import type { CSSRule } from "./part-008.ts";
import type { SyncManager } from "./part-009.ts";
import type { ContentIndex } from "./part-011.ts";
import type { BackgroundFetchManager } from "./part-013.ts";
import type { PushManager } from "./part-016.ts";
import type { Event, EventTarget } from "./part-021.ts";
import type { PaymentManager } from "./part-024.ts";
import type { Request, Response } from "./part-027.ts";
import type { MessagePort, WorkerGlobalScope } from "./part-034.ts";
import type { URL } from "./part-038.ts";
import type { CacheQueryOptions, ClientQueryOptions, ClientType } from "./part-041.ts";
import type { DocumentVisibilityState } from "./part-042.ts";
import type { ExtendableEventInit, ExtendableMessageEventInit, FetchEventInit, FrameType } from "./part-043.ts";
import type { GetNotificationOptions, HIDCollectionInfo, HIDConnectionEventInit, HIDDeviceRequestOptions } from "./part-045.ts";
import type { MediaEncryptedEventInit, MediaKeyMessageEventInit, MediaKeyMessageType, MediaKeySessionClosedReason, MediaKeySessionType, MediaKeyStatus, MediaKeySystemConfiguration, MediaKeysPolicy } from "./part-047.ts";
import type { MultiCacheQueryOptions, NavigationPreloadState } from "./part-048.ts";
import type { NotificationOptions } from "./part-049.ts";
import type { RegistrationOptions, RouterRule, ServiceWorkerState, ServiceWorkerUpdateViaCache } from "./part-052.ts";
import type { StructuredSerializeOptions } from "./part-053.ts";

export interface CSSPropertyRule extends CSSRule {
	readonly name: string;
	readonly syntax: string;
	readonly inherits: boolean;
	readonly initialValue: string | null;
}

export interface CSSPropertyRuleConstructor extends Function {
	readonly prototype: CSSPropertyRule;
}

export interface GamepadPose {
	readonly hasOrientation: boolean;
	readonly hasPosition: boolean;
	readonly position: unknown;
	readonly linearVelocity: unknown;
	readonly linearAcceleration: unknown;
	readonly orientation: unknown;
	readonly angularVelocity: unknown;
	readonly angularAcceleration: unknown;
}

export interface GamepadPoseConstructor extends Function {
	readonly prototype: GamepadPose;
}

export interface MediaKeySystemAccess {
	readonly keySystem: string;
	getConfiguration(): MediaKeySystemConfiguration;
	createMediaKeys(): Promise<MediaKeys>;
}

export interface MediaKeySystemAccessConstructor extends Function {
	readonly prototype: MediaKeySystemAccess;
}

export interface MediaKeys {
	createSession(sessionType?: MediaKeySessionType): MediaKeySession;
	getStatusForPolicy?(policy?: MediaKeysPolicy): Promise<MediaKeyStatus>;
	setServerCertificate(serverCertificate: ArrayBuffer | ArrayBufferView): Promise<boolean>;
}

export interface MediaKeysConstructor extends Function {
	readonly prototype: MediaKeys;
}

export interface MediaKeySession extends EventTarget {
	readonly sessionId: string;
	readonly expiration: number;
	readonly closed: Promise<MediaKeySessionClosedReason>;
	readonly keyStatuses: MediaKeyStatusMap;
	onkeystatuseschange: unknown;
	onmessage: unknown;
	generateRequest(initDataType: string, initData: ArrayBuffer | ArrayBufferView): Promise<void>;
	load(sessionId: string): Promise<boolean>;
	update(response: ArrayBuffer | ArrayBufferView): Promise<void>;
	close(): Promise<void>;
	remove(): Promise<void>;
}

export interface MediaKeySessionConstructor extends Function {
	readonly prototype: MediaKeySession;
}

export interface MediaKeyStatusMap {
	keys(): IterableIterator<ArrayBuffer | ArrayBufferView>;
	values(): IterableIterator<MediaKeyStatus>;
	readonly size: number;
	has(keyId: ArrayBuffer | ArrayBufferView): boolean;
	get(keyId: ArrayBuffer | ArrayBufferView): MediaKeyStatus | undefined;
}

export interface MediaKeyStatusMapConstructor extends Function {
	readonly prototype: MediaKeyStatusMap;
}

export interface MediaKeyMessageEvent extends Event {
	readonly messageType: MediaKeyMessageType;
	readonly message: ArrayBuffer;
}

export interface MediaKeyMessageEventConstructor extends Function {
	new (type: string, eventInitDict: MediaKeyMessageEventInit): MediaKeyMessageEvent;
	readonly prototype: MediaKeyMessageEvent;
}

export interface MediaEncryptedEvent extends Event {
	readonly initDataType: string;
	readonly initData: ArrayBuffer | null;
}

export interface MediaEncryptedEventConstructor extends Function {
	new (type: string, eventInitDict?: MediaEncryptedEventInit): MediaEncryptedEvent;
	readonly prototype: MediaEncryptedEvent;
}

export interface EXT_shader_texture_lod {

}

export interface EXT_shader_texture_lodConstructor extends Function {
	readonly prototype: EXT_shader_texture_lod;
}

export interface NavigatorManagedData extends EventTarget {
	getManagedConfiguration(keys: Iterable<string>): Promise<Record<string, unknown>>;
	onmanagedconfigurationchange: unknown;
}

export interface NavigatorManagedDataConstructor extends Function {
	readonly prototype: NavigatorManagedData;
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
	readonly periodicSync?: PeriodicSyncManager;
	readonly cookies?: CookieStoreManager;
	readonly sync?: SyncManager;
	readonly index?: ContentIndex;
	readonly backgroundFetch?: BackgroundFetchManager;
	readonly paymentManager?: PaymentManager;
	showNotification(title: string, options?: NotificationOptions): Promise<void>;
	getNotifications(filter?: GetNotificationOptions): Promise<Iterable<EventTarget>>;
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
	onperiodicsync?: unknown;
	readonly cookieStore?: CookieStore;
	oncookiechange?: unknown;
	onsync?: unknown;
	oncontentdelete?: unknown;
	onbackgroundfetchsuccess?: unknown;
	onbackgroundfetchfail?: unknown;
	onbackgroundfetchabort?: unknown;
	onbackgroundfetchclick?: unknown;
	onpush: unknown;
	onpushsubscriptionchange?: unknown;
	oncanmakepayment?: unknown;
	onpaymentrequest?: unknown;
	onnotificationclick?: unknown;
	onnotificationclose?: unknown;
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

export interface HID extends EventTarget {
	onconnect: unknown;
	ondisconnect: unknown;
	getDevices(): Promise<Iterable<HIDDevice>>;
	requestDevice(options: HIDDeviceRequestOptions): Promise<Iterable<HIDDevice>>;
}

export interface HIDConstructor extends Function {
	readonly prototype: HID;
}

export interface HIDDevice extends EventTarget {
	oninputreport: unknown;
	readonly opened: boolean;
	readonly vendorId: number;
	readonly productId: number;
	readonly productName: string;
	readonly collections: Iterable<HIDCollectionInfo>;
	open(): Promise<void>;
	close(): Promise<void>;
	forget?(): Promise<void>;
	sendReport(reportId: number, data: ArrayBuffer | ArrayBufferView): Promise<void>;
	sendFeatureReport(reportId: number, data: ArrayBuffer | ArrayBufferView): Promise<void>;
	receiveFeatureReport(reportId: number): Promise<DataView>;
}

export interface HIDDeviceConstructor extends Function {
	readonly prototype: HIDDevice;
}

export interface HIDConnectionEvent extends Event {
	readonly device: HIDDevice;
}

export interface HIDConnectionEventConstructor extends Function {
	new (type: string, eventInitDict: HIDConnectionEventInit): HIDConnectionEvent;
	readonly prototype: HIDConnectionEvent;
}

export interface HIDInputReportEvent extends Event {
	readonly device: HIDDevice;
	readonly reportId: number;
	readonly data: DataView;
}

export interface HIDInputReportEventConstructor extends Function {
	readonly prototype: HIDInputReportEvent;
}

