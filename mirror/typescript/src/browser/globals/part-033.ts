// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { IDBFactory } from "./part-000.ts";
import type { FileSystemDirectoryHandle, FileSystemFileHandle } from "./part-001.ts";
import type { Selection } from "./part-003.ts";
import type { Performance, TrustedScript, TrustedTypePolicyFactory, Viewport } from "./part-005.ts";
import type { CookieStore } from "./part-007.ts";
import type { CSSStyleDeclaration } from "./part-008.ts";
import type { CrashReportContext } from "./part-009.ts";
import type { SpeechSynthesis } from "./part-011.ts";
import type { DocumentPictureInPicture, Fence, FormData } from "./part-014.ts";
import type { Blob, PushManager } from "./part-016.ts";
import type { SVGImageElement } from "./part-019.ts";
import type { AbortSignal, Event, EventTarget } from "./part-021.ts";
import type { Document } from "./part-022.ts";
import type { Element } from "./part-023.ts";
import type { ViewTransition } from "./part-024.ts";
import type { CacheStorage } from "./part-025.ts";
import type { FetchLaterResult, Request, Response, Scheduler, VideoFrame } from "./part-027.ts";
import type { DOMStringList } from "./part-028.ts";
import type { HTMLImageElement, HTMLVideoElement } from "./part-029.ts";
import type { HTMLCanvasElement } from "./part-031.ts";
import type { CustomElementRegistry, OffscreenCanvas } from "./part-032.ts";
import type { ImageBitmap, ImageData, Navigator } from "./part-034.ts";
import type { External, Storage } from "./part-035.ts";
import type { MediaQueryList, Screen } from "./part-037.ts";
import type { Crypto, FontData, LaunchQueue, URL, VisualViewport } from "./part-038.ts";
import type { DeferredRequestInit, DirectoryPickerOptions } from "./part-042.ts";
import type { HashChangeEventInit } from "./part-045.ts";
import type { IdleRequestOptions, ImageBitmapOptions } from "./part-046.ts";
import type { NavigateEventInit, NavigationCurrentEntryChangeEventInit, NavigationInterceptOptions, NavigationNavigateOptions, NavigationOptions, NavigationReloadOptions, NavigationResult, NavigationType, NavigationUpdateCurrentEntryOptions } from "./part-048.ts";
import type { OpenFilePickerOptions, PageSwapEventInit } from "./part-049.ts";
import type { PopStateEventInit, QueryOptions } from "./part-050.ts";
import type { RequestInit, SaveFilePickerOptions, ScrollRestoration, ScrollToOptions } from "./part-052.ts";
import type { StructuredSerializeOptions } from "./part-053.ts";
import type { WindowPostMessageOptions } from "./part-055.ts";
import type { WindowScope } from "./part-058.ts";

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
	ondeviceorientation: unknown;
	ondeviceorientationabsolute?: unknown;
	ondevicemotion: unknown;
	showOpenFilePicker?(options?: OpenFilePickerOptions): Promise<Iterable<FileSystemFileHandle>>;
	showSaveFilePicker?(options?: SaveFilePickerOptions): Promise<FileSystemFileHandle>;
	showDirectoryPicker?(options?: DirectoryPickerOptions): Promise<FileSystemDirectoryHandle>;
	getSelection(): Selection | null;
	readonly viewport?: Viewport;
	getScreenDetails?(): Promise<EventTarget>;
	setResizable?(resizable: boolean): Promise<void>;
	readonly cookieStore?: CookieStore;
	getComputedStyle(elt: Element, pseudoElt?: string | null): CSSStyleDeclaration;
	requestResize?(): void;
	readonly credentialless?: boolean;
	readonly crashReport?: CrashReportContext;
	readonly speechSynthesis: SpeechSynthesis;
	readonly fence?: Fence | null;
	readonly documentPictureInPicture?: DocumentPictureInPicture;
	readonly event?: Event | undefined;
	readonly orientation?: number;
	onorientationchange?: unknown;
	onappinstalled?: unknown;
	onbeforeinstallprompt?: unknown;
	fetchLater?(input: Request | string | URL, init?: DeferredRequestInit): FetchLaterResult;
	captureEvents(): void;
	releaseEvents(): void;
	readonly external?: External;
	requestIdleCallback?(callback: Function, options?: IdleRequestOptions): number;
	cancelIdleCallback?(handle: number): void;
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
	queryLocalFonts?(options?: QueryOptions): Promise<Iterable<FontData>>;
	readonly launchQueue?: LaunchQueue;
	readonly pushManager?: PushManager;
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
	ongamepadconnected?: unknown;
	ongamepaddisconnected?: unknown;
	readonly indexedDB: IDBFactory;
	readonly trustedTypes?: TrustedTypePolicyFactory;
	readonly performance: Performance;
	readonly caches: CacheStorage;
	fetch(input: Request | string | URL, init?: RequestInit): Promise<Response>;
	readonly scheduler?: Scheduler;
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
	readonly crypto: Crypto;
	requestAnimationFrame(callback: Function): number;
	cancelAnimationFrame(handle: number): void;
	readonly sessionStorage: Storage;
	readonly localStorage: Storage;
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

