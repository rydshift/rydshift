// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Blob, IDBFactory } from "./part-000.ts";
import type { SVGImageElement } from "./part-002.ts";
import type { CookieStore, CrashReportContext } from "./part-004.ts";
import type { CSSStyleDeclaration, MediaQueryList, Screen, ViewTransition, Viewport, VisualViewport } from "./part-007.ts";
import type { AbortSignal, DocumentPictureInPicture, Event, EventTarget } from "./part-008.ts";
import type { Document } from "./part-009.ts";
import type { Element } from "./part-010.ts";
import type { Fence, FetchLaterResult, Request, Response } from "./part-012.ts";
import type { FileSystemDirectoryHandle, FileSystemFileHandle } from "./part-013.ts";
import type { DOMStringList, Performance } from "./part-014.ts";
import type { HTMLImageElement } from "./part-015.ts";
import type { HTMLVideoElement } from "./part-016.ts";
import type { HTMLCanvasElement, OffscreenCanvas } from "./part-018.ts";
import type { CustomElementRegistry } from "./part-019.ts";
import type { ImageBitmap, ImageData, Navigator } from "./part-021.ts";
import type { External, Storage } from "./part-022.ts";
import type { FontData } from "./part-023.ts";
import type { PushManager, Scheduler } from "./part-026.ts";
import type { CacheStorage, Selection } from "./part-027.ts";
import type { SpeechSynthesis } from "./part-028.ts";
import type { TrustedScript, TrustedTypePolicyFactory, URL } from "./part-029.ts";
import type { LaunchQueue } from "./part-030.ts";
import type { VideoFrame } from "./part-032.ts";
import type { Crypto } from "./part-033.ts";
import type { FormData } from "./part-039.ts";
import type { DeferredRequestInit, DirectoryPickerOptions } from "./part-042.ts";
import type { HashChangeEventInit } from "./part-045.ts";
import type { IdleRequestOptions, ImageBitmapOptions } from "./part-046.ts";
import type { NavigateEventInit, NavigationCurrentEntryChangeEventInit, NavigationInterceptOptions, NavigationNavigateOptions, NavigationOptions, NavigationReloadOptions } from "./part-048.ts";
import type { NavigationResult, NavigationType, NavigationUpdateCurrentEntryOptions, OpenFilePickerOptions, PageSwapEventInit } from "./part-049.ts";
import type { PopStateEventInit } from "./part-050.ts";
import type { QueryOptions } from "./part-051.ts";
import type { RequestInit, SaveFilePickerOptions, ScrollRestoration, ScrollToOptions } from "./part-052.ts";
import type { StructuredSerializeOptions } from "./part-053.ts";
import type { WindowPostMessageOptions } from "./part-055.ts";
import type { WindowScope } from "./part-059.ts";

export interface Window extends EventTarget, WindowScope {
	readonly document: Document;
	name: string;
	readonly location: Location;
	readonly history: History;
	readonly navigation?: Navigation;
	readonly customElements: CustomElementRegistry;
	readonly locationbar: BarProp;
	readonly menubar: BarProp;
	readonly personalbar: BarProp;
	readonly scrollbars: BarProp;
	readonly statusbar: BarProp;
	readonly toolbar: BarProp;
	status: string;
	close(): void;
	readonly closed: boolean;
	stop(): void;
	focus(): void;
	blur(): void;
	readonly length: number;
	opener: unknown;
	readonly frameElement: Element | null;
	readonly navigator: Navigator;
	readonly originAgentCluster?: boolean;
	alert(): void;
	alert(message: string): void;
	confirm(message?: string): boolean;
	prompt(message?: string, default_?: string): string | null;
	print(): void;
	postMessage(message: unknown, targetOrigin: string | URL, transfer?: Iterable<unknown>): void;
	postMessage(message: unknown, options?: WindowPostMessageOptions): void;
	readonly credentialless?: boolean;
	readonly orientation?: number;
	onorientationchange?: unknown;
	readonly cookieStore?: CookieStore;
	readonly crashReport?: CrashReportContext;
	requestResize?(): void;
	readonly viewport?: Viewport;
	getComputedStyle(elt: Element, pseudoElt?: string | null): CSSStyleDeclaration;
	matchMedia(query: string): MediaQueryList;
	readonly screen: Screen;
	readonly visualViewport: VisualViewport | null;
	moveTo(x: number, y: number): void;
	moveBy(x: number, y: number): void;
	resizeTo(width: number, height: number): void;
	resizeBy(x: number, y: number): void;
	readonly innerWidth: number;
	readonly innerHeight: number;
	readonly scrollX: number;
	readonly scrollY: number;
	scroll(options?: ScrollToOptions): Promise<void> | void;
	scroll(x: number, y: number): Promise<void> | void;
	scrollTo(options?: ScrollToOptions): Promise<void> | void;
	scrollTo(x: number, y: number): Promise<void> | void;
	scrollBy(options?: ScrollToOptions): Promise<void> | void;
	scrollBy(x: number, y: number): Promise<void> | void;
	readonly screenX: number;
	readonly screenLeft: number;
	readonly screenY: number;
	readonly screenTop: number;
	readonly outerWidth: number;
	readonly outerHeight: number;
	readonly devicePixelRatio?: number;
	readonly documentPictureInPicture?: DocumentPictureInPicture;
	readonly event?: Event | undefined;
	readonly fence?: Fence | null;
	fetchLater?(input: Request | string | URL, init?: DeferredRequestInit): FetchLaterResult;
	showOpenFilePicker?(options?: OpenFilePickerOptions): Promise<Iterable<FileSystemFileHandle>>;
	showSaveFilePicker?(options?: SaveFilePickerOptions): Promise<FileSystemFileHandle>;
	showDirectoryPicker?(options?: DirectoryPickerOptions): Promise<FileSystemDirectoryHandle>;
	captureEvents(): void;
	releaseEvents(): void;
	readonly external?: External;
	queryLocalFonts?(options?: QueryOptions): Promise<Iterable<FontData>>;
	onappinstalled?: unknown;
	onbeforeinstallprompt?: unknown;
	ondeviceorientation: unknown;
	ondeviceorientationabsolute?: unknown;
	ondevicemotion: unknown;
	requestIdleCallback?(callback: Function, options?: IdleRequestOptions): number;
	cancelIdleCallback?(handle: number): void;
	getSelection(): Selection | null;
	readonly speechSynthesis: SpeechSynthesis;
	readonly launchQueue?: LaunchQueue;
	getScreenDetails?(): Promise<EventTarget>;
	setResizable?(resizable: boolean): Promise<void>;
	onanimationstart: unknown;
	onanimationiteration: unknown;
	onanimationend: unknown;
	onanimationcancel?: unknown;
	ontransitionrun: unknown;
	ontransitionstart: unknown;
	ontransitionend: unknown;
	ontransitioncancel: unknown;
	onauxclick?: unknown;
	onbeforeinput: unknown;
	onbeforematch?: unknown;
	onblur: unknown;
	onclick: unknown;
	oncontextmenu?: unknown;
	oncopy: unknown;
	oncut: unknown;
	ondblclick: unknown;
	onerror: unknown;
	onfocus: unknown;
	oninput: unknown;
	onkeydown: unknown;
	onkeypress?: unknown;
	onkeyup: unknown;
	onload: unknown;
	onmousedown: unknown;
	onmouseenter: unknown;
	onmouseleave: unknown;
	onmousemove: unknown;
	onmouseout: unknown;
	onmouseover: unknown;
	onmouseup: unknown;
	onpaste: unknown;
	onresize: unknown;
	onscroll: unknown;
	onscrollend?: unknown;
	onsecuritypolicyviolation: unknown;
	onwheel?: unknown;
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
	onbeforexrselect?: unknown;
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
	requestAnimationFrame(callback: Function): number;
	cancelAnimationFrame(handle: number): void;
	readonly sessionStorage: Storage;
	readonly localStorage: Storage;
	readonly pushManager?: PushManager;
}

export interface WindowConstructor extends Function {
	readonly prototype: Window;
}

export interface BarProp {
	readonly visible: boolean;
}

export interface BarPropConstructor extends Function {
	readonly prototype: BarProp;
}

export interface Location {
	href: string;
	readonly origin: string;
	protocol: string;
	host: string;
	hostname: string;
	port: string;
	pathname: string;
	search: string;
	hash: string;
	assign(url: string | URL): void;
	replace(url: string | URL): void;
	reload(): void;
	readonly ancestorOrigins?: DOMStringList;
}

export interface LocationConstructor extends Function {
	readonly prototype: Location;
}

export interface History {
	readonly length: number;
	scrollRestoration: ScrollRestoration;
	readonly state: unknown;
	go(delta?: number): void;
	back(): void;
	forward(): void;
	pushState(data: unknown, unused: string, url?: string | URL | null): void;
	replaceState(data: unknown, unused: string, url?: string | URL | null): void;
}

export interface HistoryConstructor extends Function {
	readonly prototype: History;
}

export interface Navigation extends EventTarget {
	entries(): Iterable<NavigationHistoryEntry>;
	readonly currentEntry: NavigationHistoryEntry | null;
	updateCurrentEntry(options: NavigationUpdateCurrentEntryOptions): void;
	readonly transition: NavigationTransition | null;
	readonly activation?: NavigationActivation | null;
	readonly canGoBack: boolean;
	readonly canGoForward: boolean;
	navigate(url: string | URL, options?: NavigationNavigateOptions): NavigationResult;
	reload(options?: NavigationReloadOptions): NavigationResult;
	traverseTo(key: string, options?: NavigationOptions): NavigationResult;
	back(options?: NavigationOptions): NavigationResult;
	forward(options?: NavigationOptions): NavigationResult;
	onnavigate: unknown;
	onnavigatesuccess: unknown;
	onnavigateerror: unknown;
	oncurrententrychange: unknown;
}

export interface NavigationConstructor extends Function {
	readonly prototype: Navigation;
}

export interface NavigationHistoryEntry extends EventTarget {
	readonly url: string | null;
	readonly key: string;
	readonly id: string;
	readonly index: number;
	readonly sameDocument: boolean;
	getState(): unknown;
	ondispose: unknown;
}

export interface NavigationHistoryEntryConstructor extends Function {
	readonly prototype: NavigationHistoryEntry;
}

export interface NavigationTransition {
	readonly navigationType: NavigationType;
	readonly from: NavigationHistoryEntry;
	readonly to?: NavigationDestination;
	readonly committed?: Promise<void>;
	readonly finished: Promise<void>;
}

export interface NavigationTransitionConstructor extends Function {
	readonly prototype: NavigationTransition;
}

export interface NavigationActivation {
	readonly from: NavigationHistoryEntry | null;
	readonly entry: NavigationHistoryEntry;
	readonly navigationType: NavigationType;
}

export interface NavigationActivationConstructor extends Function {
	readonly prototype: NavigationActivation;
}

export interface NavigateEvent extends Event {
	readonly navigationType: NavigationType;
	readonly destination: NavigationDestination;
	readonly canIntercept?: boolean;
	readonly userInitiated: boolean;
	readonly hashChange: boolean;
	readonly signal: AbortSignal;
	readonly formData: FormData | null;
	readonly downloadRequest: string | null;
	readonly info: unknown;
	readonly hasUAVisualTransition?: boolean;
	readonly sourceElement?: Element | null;
	intercept?(options?: NavigationInterceptOptions): void;
	scroll?(): void;
}

export interface NavigateEventConstructor extends Function {
	new (type: string, eventInitDict: NavigateEventInit): NavigateEvent;
	readonly prototype: NavigateEvent;
}

export interface NavigationPrecommitController {
	redirect(url: string | URL, options?: NavigationNavigateOptions): void;
	addHandler?(handler: Function): void;
}

export interface NavigationPrecommitControllerConstructor extends Function {
	readonly prototype: NavigationPrecommitController;
}

export interface NavigationDestination {
	readonly url: string;
	readonly key: string;
	readonly id: string;
	readonly index: number;
	readonly sameDocument: boolean;
	getState(): unknown;
}

export interface NavigationDestinationConstructor extends Function {
	readonly prototype: NavigationDestination;
}

export interface NavigationCurrentEntryChangeEvent extends Event {
	readonly navigationType: NavigationType | null;
	readonly from: NavigationHistoryEntry;
}

export interface NavigationCurrentEntryChangeEventConstructor extends Function {
	new (type: string, eventInitDict: NavigationCurrentEntryChangeEventInit): NavigationCurrentEntryChangeEvent;
	readonly prototype: NavigationCurrentEntryChangeEvent;
}

export interface PopStateEvent extends Event {
	readonly state: unknown;
	readonly hasUAVisualTransition?: boolean;
}

export interface PopStateEventConstructor extends Function {
	new (type: string, eventInitDict?: PopStateEventInit): PopStateEvent;
	readonly prototype: PopStateEvent;
}

export interface HashChangeEvent extends Event {
	readonly oldURL: string;
	readonly newURL: string;
}

export interface HashChangeEventConstructor extends Function {
	new (type: string, eventInitDict?: HashChangeEventInit): HashChangeEvent;
	readonly prototype: HashChangeEvent;
}

export interface PageSwapEvent extends Event {
	readonly activation: unknown;
	readonly viewTransition?: ViewTransition | null;
}

export interface PageSwapEventConstructor extends Function {
	new (type: string, eventInitDict?: PageSwapEventInit): PageSwapEvent;
	readonly prototype: PageSwapEvent;
}

