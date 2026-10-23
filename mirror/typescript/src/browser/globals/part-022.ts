// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Blob } from "./part-000.ts";
import type { Event, EventTarget } from "./part-008.ts";
import type { Document } from "./part-009.ts";
import type { Element } from "./part-010.ts";
import type { DOMRectReadOnly } from "./part-013.ts";
import type { HID, HTMLElement } from "./part-014.ts";
import type { ImageBitmap, MessagePort, WorkerGlobalScope } from "./part-021.ts";
import type { MediaCapabilities } from "./part-023.ts";
import type { MediaStreamTrack, NetworkInformation } from "./part-024.ts";
import type { Permissions, PointerEvent } from "./part-025.ts";
import type { Serial, ServiceWorkerContainer } from "./part-027.ts";
import type { StorageBucketManager, StorageManager } from "./part-028.ts";
import type { NavigatorUAData, TrustedScriptURL, URL } from "./part-029.ts";
import type { LockManager } from "./part-030.ts";
import type { GPU } from "./part-034.ts";
import type { IdleOptions, InkPresenterParam, InkTrailStyle, InputDeviceCapabilitiesInit, IntersectionObserverEntryInit, IntersectionObserverInit, IsInputPendingOptions } from "./part-046.ts";
import type { PermissionState, PhotoCapabilities, PhotoSettings, ProfilerInitOptions, ProfilerTrace } from "./part-050.ts";
import type { ScreenIdleState } from "./part-052.ts";
import type { SharedWorkerOptions, StorageEventInit, StructuredSerializeOptions } from "./part-053.ts";
import type { UserIdleState } from "./part-054.ts";
import type { WorkerOptions, WorkletOptions } from "./part-055.ts";

export interface DedicatedWorkerGlobalScope extends WorkerGlobalScope {
	readonly name: string;
	postMessage(message: unknown, transfer: Iterable<unknown>): void;
	postMessage(message: unknown, options?: StructuredSerializeOptions): void;
	close(): void;
	onrtctransform?: unknown;
	requestAnimationFrame(callback: Function): number;
	cancelAnimationFrame(handle: number): void;
	onmessage: unknown;
	onmessageerror: unknown;
}

export interface DedicatedWorkerGlobalScopeConstructor extends Function {
	readonly prototype: DedicatedWorkerGlobalScope;
}

export interface SharedWorkerGlobalScope extends WorkerGlobalScope {
	readonly name: string;
	close(): void;
	onconnect: unknown;
}

export interface SharedWorkerGlobalScopeConstructor extends Function {
	readonly prototype: SharedWorkerGlobalScope;
}

export interface Worker extends EventTarget {
	terminate(): void;
	postMessage(message: unknown, transfer: Iterable<unknown>): void;
	postMessage(message: unknown, options?: StructuredSerializeOptions): void;
	onerror: unknown;
	onmessage: unknown;
	onmessageerror?: unknown;
}

export interface WorkerConstructor extends Function {
	new (scriptURL: TrustedScriptURL | string | URL, options?: WorkerOptions): Worker;
	readonly prototype: Worker;
}

export interface SharedWorker extends EventTarget {
	readonly port: MessagePort;
	onerror: unknown;
}

export interface SharedWorkerConstructor extends Function {
	new (scriptURL: TrustedScriptURL | string | URL, options?: string | SharedWorkerOptions): SharedWorker;
	readonly prototype: SharedWorker;
}

export interface WorkerNavigator {
	readonly hid?: HID;
	readonly mediaCapabilities: MediaCapabilities;
	readonly permissions?: Permissions;
	readonly serial?: Serial;
	readonly serviceWorker?: ServiceWorkerContainer;
	readonly deviceMemory?: number;
	readonly globalPrivacyControl?: boolean;
	readonly appCodeName: string;
	readonly appName: string;
	readonly appVersion: string;
	readonly platform: string;
	readonly product: string;
	readonly userAgent: string;
	readonly language: string;
	readonly languages: Iterable<string>;
	readonly onLine: boolean;
	readonly hardwareConcurrency: number;
	readonly connection?: NetworkInformation;
	readonly storage: StorageManager;
	readonly storageBuckets?: StorageBucketManager;
	readonly userAgentData?: NavigatorUAData;
	readonly locks: LockManager;
	readonly gpu?: GPU;
}

export interface WorkerNavigatorConstructor extends Function {
	readonly prototype: WorkerNavigator;
}

export interface WorkerLocation {
	readonly href: string;
	readonly origin: string;
	readonly protocol: string;
	readonly host: string;
	readonly hostname: string;
	readonly port: string;
	readonly pathname: string;
	readonly search: string;
	readonly hash: string;
}

export interface WorkerLocationConstructor extends Function {
	readonly prototype: WorkerLocation;
}

export interface Worklet {
	addModule(moduleURL: string | URL, options?: WorkletOptions): Promise<void>;
}

export interface WorkletConstructor extends Function {
	readonly prototype: Worklet;
}

export interface Storage {
	readonly length: number;
	key(index: number): string | null;
	getItem(key: string): string | null;
	setItem(key: string, value: string): void;
	removeItem(key: string): void;
	clear(): void;
}

export interface StorageConstructor extends Function {
	readonly prototype: Storage;
}

export interface StorageEvent extends Event {
	readonly key: string | null;
	readonly oldValue: string | null;
	readonly newValue: string | null;
	readonly url: string;
	readonly storageArea: Storage | null;
	initStorageEvent?(type: string, bubbles?: boolean, cancelable?: boolean, key?: string | null, oldValue?: string | null, newValue?: string | null, url?: string | URL, storageArea?: Storage | null): void;
}

export interface StorageEventConstructor extends Function {
	new (type: string, eventInitDict?: StorageEventInit): StorageEvent;
	readonly prototype: StorageEvent;
}

export interface HTMLMarqueeElement extends HTMLElement {
	behavior?: string;
	bgColor?: string;
	direction?: string;
	height?: string;
	hspace?: number;
	loop?: number;
	scrollAmount?: number;
	scrollDelay?: number;
	trueSpeed?: boolean;
	vspace?: number;
	width?: string;
	start(): void;
	stop(): void;
}

export interface HTMLMarqueeElementConstructor extends Function {
	readonly prototype: HTMLMarqueeElement;
}

export interface HTMLFrameSetElement extends HTMLElement {
	cols: string;
	rows: string;
	ongamepadconnected?: unknown;
	ongamepaddisconnected?: unknown;
	onafterprint: unknown;
	onbeforeprint: unknown;
	onbeforeunload?: unknown;
	onhashchange: unknown;
	onlanguagechange: unknown;
	onmessage: unknown;
	onmessageerror: unknown;
	onoffline: unknown;
	ononline: unknown;
	onpagehide: unknown;
	onpagereveal?: unknown;
	onpageshow: unknown;
	onpageswap?: unknown;
	onpopstate: unknown;
	onrejectionhandled: unknown;
	onstorage: unknown;
	onunhandledrejection: unknown;
	onunload: unknown;
}

export interface HTMLFrameSetElementConstructor extends Function {
	readonly prototype: HTMLFrameSetElement;
}

export interface HTMLFrameElement extends HTMLElement {
	name: string;
	scrolling: string;
	src: string;
	frameBorder: string;
	longDesc: string;
	noResize: boolean;
	readonly contentDocument: Document | null;
	marginHeight: string;
	marginWidth: string;
}

export interface HTMLFrameElementConstructor extends Function {
	readonly prototype: HTMLFrameElement;
}

export interface HTMLDirectoryElement extends HTMLElement {
	compact: boolean;
}

export interface HTMLDirectoryElementConstructor extends Function {
	readonly prototype: HTMLDirectoryElement;
}

export interface HTMLFontElement extends HTMLElement {
	color: string;
	face: string;
	size: string;
}

export interface HTMLFontElementConstructor extends Function {
	readonly prototype: HTMLFontElement;
}

export interface HTMLParamElement extends HTMLElement {
	name: string;
	value: string;
	type: string;
	valueType: string;
}

export interface HTMLParamElementConstructor extends Function {
	readonly prototype: HTMLParamElement;
}

export interface External {
	AddSearchProvider(): void;
	IsSearchProviderInstalled?(): void;
}

export interface ExternalConstructor extends Function {
	readonly prototype: External;
}

export interface IdleDetector extends EventTarget {
	readonly userState: UserIdleState | null;
	readonly screenState: ScreenIdleState | null;
	onchange: unknown;
	start(options?: IdleOptions): Promise<void>;
}

export interface IdleDetectorConstructor extends Function {
	new (): IdleDetector;
	readonly prototype: IdleDetector;
	requestPermission(): Promise<PermissionState>;
}

export interface ImageCapture {
	takePhoto?(photoSettings?: PhotoSettings): Promise<Blob>;
	getPhotoCapabilities(): Promise<PhotoCapabilities>;
	getPhotoSettings?(): Promise<PhotoSettings>;
	grabFrame?(): Promise<ImageBitmap>;
	readonly track: MediaStreamTrack;
}

export interface ImageCaptureConstructor extends Function {
	new (videoTrack: MediaStreamTrack): ImageCapture;
	readonly prototype: ImageCapture;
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

export interface InputDeviceCapabilities {
	readonly firesTouchEvents: boolean;
}

export interface InputDeviceCapabilitiesConstructor extends Function {
	new (deviceInitDict?: InputDeviceCapabilitiesInit): InputDeviceCapabilities;
	readonly prototype: InputDeviceCapabilities;
}

export interface IntersectionObserver {
	readonly root: Element | Document | null;
	readonly rootMargin: string;
	readonly scrollMargin?: string;
	readonly thresholds: Iterable<number>;
	readonly delay?: number;
	readonly trackVisibility?: boolean;
	observe(target: Element): void;
	unobserve(target: Element): void;
	disconnect(): void;
	takeRecords(): Iterable<IntersectionObserverEntry>;
}

export interface IntersectionObserverConstructor extends Function {
	new (callback: Function, options?: IntersectionObserverInit): IntersectionObserver;
	readonly prototype: IntersectionObserver;
}

export interface IntersectionObserverEntry {
	readonly time: number;
	readonly rootBounds: DOMRectReadOnly | null;
	readonly boundingClientRect: DOMRectReadOnly;
	readonly intersectionRect: DOMRectReadOnly;
	readonly isIntersecting: boolean;
	readonly isVisible?: boolean;
	readonly intersectionRatio: number;
	readonly target: Element;
}

export interface IntersectionObserverEntryConstructor extends Function {
	new (intersectionObserverEntryInit: IntersectionObserverEntryInit): IntersectionObserverEntry;
	readonly prototype: IntersectionObserverEntry;
}

export interface Scheduling {
	isInputPending(isInputPendingOptions?: IsInputPendingOptions): boolean;
}

export interface SchedulingConstructor extends Function {
	readonly prototype: Scheduling;
}

export interface Profiler extends EventTarget {
	readonly sampleInterval: number;
	readonly stopped: boolean;
	stop(): Promise<ProfilerTrace>;
}

export interface ProfilerConstructor extends Function {
	new (options: ProfilerInitOptions): Profiler;
	readonly prototype: Profiler;
}

export interface Keyboard extends EventTarget {
	lock(keyCodes?: Iterable<string>): Promise<void>;
	unlock(): void;
	getLayoutMap?(): Promise<KeyboardLayoutMap>;
}

export interface KeyboardConstructor extends Function {
	readonly prototype: Keyboard;
}

export interface KeyboardLayoutMap {
	readonly size: number;
	get(key: string): string | undefined;
	has(key: string): boolean;
	entries(): IterableIterator<[string, string]>;
	keys(): IterableIterator<string>;
	values(): IterableIterator<string>;
}

export interface KeyboardLayoutMapConstructor extends Function {
	readonly prototype: KeyboardLayoutMap;
}

