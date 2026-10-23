// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Blob, IDBFactory } from "./part-000.ts";
import type { SVGImageElement } from "./part-002.ts";
import type { AudioSession } from "./part-003.ts";
import type { BatteryManager, Bluetooth, Clipboard, ContactsManager, CredentialsContainer } from "./part-004.ts";
import type { FontFaceSet } from "./part-005.ts";
import type { ViewTransition } from "./part-007.ts";
import type { DevicePosture, Event, EventTarget, Node } from "./part-008.ts";
import type { Document } from "./part-009.ts";
import type { FencedFrameConfig, MediaKeySystemAccess } from "./part-011.ts";
import type { Request, Response } from "./part-012.ts";
import type { Gamepad, Geolocation } from "./part-013.ts";
import type { HID, Performance } from "./part-014.ts";
import type { HTMLImageElement } from "./part-015.ts";
import type { HTMLMediaElement, HTMLVideoElement } from "./part-016.ts";
import type { HTMLCanvasElement, OffscreenCanvas } from "./part-018.ts";
import type { UserActivation } from "./part-019.ts";
import type { Ink, Keyboard, Scheduling, WorkerLocation, WorkerNavigator } from "./part-022.ts";
import type { MediaCapabilities, NavigatorLogin, NavigatorManagedData } from "./part-023.ts";
import type { MediaDevices, NetworkInformation } from "./part-024.ts";
import type { Permissions } from "./part-025.ts";
import type { Presentation, Scheduler } from "./part-026.ts";
import type { CacheStorage, Serial, ServiceWorkerContainer, WakeLock } from "./part-027.ts";
import type { ReadableStream, StorageBucketManager, StorageManager } from "./part-028.ts";
import type { NavigatorUAData, TrustedHTML, TrustedScript, TrustedScriptURL, TrustedTypePolicyFactory, URL, URLSearchParams } from "./part-029.ts";
import type { LockManager, USB, VirtualKeyboard } from "./part-030.ts";
import type { AudioContext } from "./part-031.ts";
import type { VideoFrame } from "./part-032.ts";
import type { Crypto } from "./part-033.ts";
import type { GPU } from "./part-034.ts";
import type { MIDIAccess } from "./part-036.ts";
import type { XRSystem } from "./part-037.ts";
import type { FormData, WindowControlsOverlay } from "./part-039.ts";
import type { AutoplayPolicy, AutoplayPolicyMediaType } from "./part-040.ts";
import type { DOMParserSupportedType } from "./part-042.ts";
import type { ErrorEventInit, EventSourceInit } from "./part-043.ts";
import type { ImageBitmapOptions, ImageDataPixelFormat, ImageDataSettings } from "./part-046.ts";
import type { MIDIOptions, MediaKeySystemConfiguration } from "./part-047.ts";
import type { MessageEventInit } from "./part-048.ts";
import type { PageRevealEventInit, PageTransitionEventInit } from "./part-049.ts";
import type { PredefinedColorSpace, PromiseRejectionEventInit } from "./part-050.ts";
import type { RelatedApplication, RequestInit, SanitizerAttributeNamespace, SanitizerConfig, SanitizerElementNamespace, SanitizerElementNamespaceWithAttributes, SanitizerPresets, SanitizerProcessingInstruction } from "./part-052.ts";
import type { ShareData, StructuredSerializeOptions } from "./part-053.ts";
import type { WorkerScope } from "./part-060.ts";

export interface PageRevealEvent extends Event {
	readonly viewTransition?: ViewTransition | null;
}

export interface PageRevealEventConstructor extends Function {
	new (type: string, eventInitDict?: PageRevealEventInit): PageRevealEvent;
	readonly prototype: PageRevealEvent;
}

export interface PageTransitionEvent extends Event {
	readonly persisted: boolean;
}

export interface PageTransitionEventConstructor extends Function {
	new (type: string, eventInitDict?: PageTransitionEventInit): PageTransitionEvent;
	readonly prototype: PageTransitionEvent;
}

export interface BeforeUnloadEvent extends Omit<Event, "returnValue"> {
	returnValue?: string;
}

export interface BeforeUnloadEventConstructor extends Function {
	readonly prototype: BeforeUnloadEvent;
}

export interface NotRestoredReasonDetails {
	readonly reason: string;
	toJSON(): unknown;
}

export interface NotRestoredReasonDetailsConstructor extends Function {
	readonly prototype: NotRestoredReasonDetails;
}

export interface NotRestoredReasons {
	readonly src: string | null;
	readonly id: string | null;
	readonly name: string | null;
	readonly url: string | null;
	readonly reasons: Iterable<NotRestoredReasonDetails> | null;
	readonly children: Iterable<NotRestoredReasons> | null;
	toJSON(): unknown;
}

export interface NotRestoredReasonsConstructor extends Function {
	readonly prototype: NotRestoredReasons;
}

export interface ErrorEvent extends Event {
	readonly message: string;
	readonly filename: string;
	readonly lineno: number;
	readonly colno: number;
	readonly error: unknown;
}

export interface ErrorEventConstructor extends Function {
	new (type: string, eventInitDict?: ErrorEventInit): ErrorEvent;
	readonly prototype: ErrorEvent;
}

export interface PromiseRejectionEvent extends Event {
	readonly promise: unknown;
	readonly reason: unknown;
}

export interface PromiseRejectionEventConstructor extends Function {
	new (type: string, eventInitDict: PromiseRejectionEventInit): PromiseRejectionEvent;
	readonly prototype: PromiseRejectionEvent;
}

export interface DOMParser {
	parseFromString(string: TrustedHTML | string, type: DOMParserSupportedType): Document;
}

export interface DOMParserConstructor extends Function {
	new (): DOMParser;
	readonly prototype: DOMParser;
}

export interface XMLSerializer {
	serializeToString(root: Node): string;
}

export interface XMLSerializerConstructor extends Function {
	new (): XMLSerializer;
	readonly prototype: XMLSerializer;
}

export interface Sanitizer {
	get(): SanitizerConfig;
	allowElement(element: string | SanitizerElementNamespaceWithAttributes): boolean;
	removeElement(element: string | SanitizerElementNamespace): boolean;
	replaceElementWithChildren(element: string | SanitizerElementNamespace): boolean;
	allowProcessingInstruction?(pi: string | SanitizerProcessingInstruction): boolean;
	removeProcessingInstruction?(pi: string | SanitizerProcessingInstruction): boolean;
	allowAttribute(attribute: string | SanitizerAttributeNamespace): boolean;
	removeAttribute(attribute: string | SanitizerAttributeNamespace): boolean;
	setComments(allow: boolean): boolean;
	setDataAttributes(allow: boolean): boolean;
	removeUnsafe(): boolean;
}

export interface SanitizerConstructor extends Function {
	new (configuration?: SanitizerConfig | SanitizerPresets): Sanitizer;
	readonly prototype: Sanitizer;
}

export interface Navigator {
	readonly audioSession?: AudioSession;
	getAutoplayPolicy?(type: AutoplayPolicyMediaType): AutoplayPolicy;
	getAutoplayPolicy?(element: HTMLMediaElement): AutoplayPolicy;
	getAutoplayPolicy?(context: AudioContext): AutoplayPolicy;
	getBattery?(): Promise<BatteryManager>;
	sendBeacon(url: string | URL, data?: ReadableStream | Blob | ArrayBuffer | ArrayBufferView | FormData | URLSearchParams | string | URL | null): boolean;
	readonly bluetooth?: Bluetooth;
	readonly clipboard: Clipboard;
	readonly contacts?: ContactsManager;
	readonly cpuPerformance?: number;
	readonly credentials: CredentialsContainer;
	readonly devicePosture?: DevicePosture;
	requestMediaKeySystemAccess(keySystem: string, supportedConfigurations: Iterable<MediaKeySystemConfiguration>): Promise<MediaKeySystemAccess>;
	deprecatedReplaceInURN?(urnOrConfig: string | URL | FencedFrameConfig, replacements: Record<string, string | URL>): Promise<void>;
	adAuctionComponents?(numAdComponents: number): Iterable<string>;
	getGamepads(): Iterable<Gamepad | null>;
	readonly geolocation: Geolocation;
	getInstalledRelatedApps?(): Promise<Iterable<RelatedApplication>>;
	readonly hid?: HID;
	readonly userActivation: UserActivation;
	readonly ink?: Ink;
	readonly scheduling?: Scheduling;
	readonly keyboard?: Keyboard;
	readonly login?: NavigatorLogin;
	readonly managed?: NavigatorManagedData;
	readonly mediaCapabilities: MediaCapabilities;
	readonly mediaDevices: MediaDevices;
	readonly mediaSession: unknown;
	readonly permissions: Permissions;
	readonly maxTouchPoints: number;
	readonly presentation?: Presentation;
	readonly wakeLock?: WakeLock;
	readonly serial?: Serial;
	readonly serviceWorker: ServiceWorkerContainer;
	readonly usb?: USB;
	vibrate?(pattern: number | Iterable<number>): boolean;
	readonly virtualKeyboard?: VirtualKeyboard;
	share?(data?: ShareData): Promise<void>;
	canShare?(data?: ShareData): boolean;
	requestMIDIAccess?(options?: MIDIOptions): Promise<MIDIAccess>;
	readonly xr?: XRSystem;
	readonly windowControlsOverlay?: WindowControlsOverlay;
	setAppBadge?(contents?: number): Promise<void>;
	clearAppBadge?(): Promise<void>;
	readonly deviceMemory?: number;
	readonly globalPrivacyControl?: boolean;
	readonly appCodeName: string;
	readonly appName: string;
	readonly appVersion: string;
	readonly platform: string;
	readonly product: string;
	readonly productSub: string;
	readonly userAgent: string;
	readonly vendor: string;
	readonly vendorSub: string;
	taintEnabled?(): boolean;
	readonly oscpu?: string;
	readonly language: string;
	readonly languages: Iterable<string>;
	readonly onLine: boolean;
	registerProtocolHandler?(scheme: string, url: string | URL): void;
	unregisterProtocolHandler?(scheme: string, url: string | URL): void;
	readonly cookieEnabled?: boolean;
	readonly plugins: PluginArray;
	readonly mimeTypes: MimeTypeArray;
	javaEnabled(): boolean;
	readonly pdfViewerEnabled: boolean;
	readonly hardwareConcurrency: number;
	readonly connection?: NetworkInformation;
	readonly storage: StorageManager;
	readonly storageBuckets?: StorageBucketManager;
	readonly userAgentData?: NavigatorUAData;
	readonly locks: LockManager;
	readonly webdriver: boolean;
	readonly gpu?: GPU;
}

export interface NavigatorConstructor extends Function {
	readonly prototype: Navigator;
}

export interface PluginArray {
	refresh(): void;
	readonly length: number;
	item?(index: number): Plugin | null;
	namedItem?(name: string): Plugin | null;
}

export interface PluginArrayConstructor extends Function {
	readonly prototype: PluginArray;
}

export interface MimeTypeArray {
	readonly length: number;
	item?(index: number): unknown;
	namedItem?(name: string): unknown;
}

export interface MimeTypeArrayConstructor extends Function {
	readonly prototype: MimeTypeArray;
}

export interface Plugin {
	readonly name: string;
	readonly description: string;
	readonly filename: string;
	readonly length: number;
	item?(index: number): unknown;
	namedItem?(name: string): unknown;
}

export interface PluginConstructor extends Function {
	readonly prototype: Plugin;
}

export interface MimeType {
	readonly type: string;
	readonly description: string;
	readonly suffixes: string;
	readonly enabledPlugin: Plugin;
}

export interface MimeTypeConstructor extends Function {
	readonly prototype: MimeType;
}

export interface ImageData {
	readonly width: number;
	readonly height: number;
	readonly data: unknown;
	readonly pixelFormat?: ImageDataPixelFormat;
	readonly colorSpace?: PredefinedColorSpace;
}

export interface ImageDataConstructor extends Function {
	new (sw: number, sh: number, settings?: ImageDataSettings): ImageData;
	new (data: unknown | unknown, sw: number, sh?: number, settings?: ImageDataSettings): ImageData;
	readonly prototype: ImageData;
}

export interface ImageBitmap {
	readonly width: number;
	readonly height: number;
	close(): void;
}

export interface ImageBitmapConstructor extends Function {
	readonly prototype: ImageBitmap;
}

export interface MessageEvent extends Event {
	readonly data: unknown;
	readonly origin: string;
	readonly lastEventId: string;
	readonly ports: Iterable<MessagePort>;
}

export interface MessageEventConstructor extends Function {
	new (type: string, eventInitDict?: MessageEventInit): MessageEvent;
	readonly prototype: MessageEvent;
}

export interface EventSource extends EventTarget {
	readonly url: string;
	readonly withCredentials: boolean;
	readonly readyState: number;
	onopen: unknown;
	onmessage: unknown;
	onerror: unknown;
	close(): void;
}

export interface EventSourceConstructor extends Function {
	new (url: string | URL, eventSourceInitDict?: EventSourceInit): EventSource;
	readonly prototype: EventSource;
}

export interface MessageChannel {
	readonly port1: MessagePort;
	readonly port2: MessagePort;
}

export interface MessageChannelConstructor extends Function {
	new (): MessageChannel;
	readonly prototype: MessageChannel;
}

export interface MessagePort extends EventTarget {
	postMessage(message: unknown, transfer: Iterable<unknown>): void;
	postMessage(message: unknown, options?: StructuredSerializeOptions): void;
	start(): void;
	close(): void;
	onmessage: unknown;
	onmessageerror: unknown;
}

export interface MessagePortConstructor extends Function {
	readonly prototype: MessagePort;
}

export interface BroadcastChannel extends EventTarget {
	readonly name: string;
	postMessage(message: unknown): void;
	close(): void;
	onmessage: unknown;
	onmessageerror: unknown;
}

export interface BroadcastChannelConstructor extends Function {
	new (name: string): BroadcastChannel;
	readonly prototype: BroadcastChannel;
}

export interface WorkerGlobalScope extends EventTarget, WorkerScope {
	readonly self: WorkerGlobalScope;
	readonly location: WorkerLocation;
	readonly navigator: WorkerNavigator;
	importScripts(...urls: (TrustedScriptURL | string | URL)[]): void;
	onerror: unknown;
	onlanguagechange?: unknown;
	onoffline?: unknown;
	ononline?: unknown;
	onrejectionhandled: unknown;
	onunhandledrejection: unknown;
	readonly fonts: FontFaceSet;
	readonly indexedDB: IDBFactory;
	fetch(input: Request | string | URL, init?: RequestInit): Promise<Response>;
	readonly performance: Performance;
	readonly origin: string;
	readonly isSecureContext: boolean;
	readonly crossOriginIsolated: boolean;
	reportError(e: unknown): void;
	btoa(data: string): string;
	atob(data: string): string;
	setTimeout(handler: string | Function | TrustedScript, timeout?: number, ...arguments_: unknown[]): number;
	clearTimeout(id?: number): void;
	setInterval(handler: string | Function | TrustedScript, timeout?: number, ...arguments_: unknown[]): number;
	clearInterval(id?: number): void;
	queueMicrotask(callback: Function): void;
	createImageBitmap(image: HTMLImageElement | SVGImageElement | HTMLVideoElement | HTMLCanvasElement | ImageBitmap | OffscreenCanvas | VideoFrame | Blob | ImageData, options?: ImageBitmapOptions): Promise<ImageBitmap>;
	createImageBitmap(image: HTMLImageElement | SVGImageElement | HTMLVideoElement | HTMLCanvasElement | ImageBitmap | OffscreenCanvas | VideoFrame | Blob | ImageData, sx: number, sy: number, sw: number, sh: number, options?: ImageBitmapOptions): Promise<ImageBitmap>;
	structuredClone(value: unknown, options?: StructuredSerializeOptions): unknown;
	readonly scheduler?: Scheduler;
	readonly caches: CacheStorage;
	readonly trustedTypes?: TrustedTypePolicyFactory;
	readonly crypto: Crypto;
}

export interface WorkerGlobalScopeConstructor extends Function {
	readonly prototype: WorkerGlobalScope;
}

