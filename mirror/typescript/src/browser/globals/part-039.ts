// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Blob, File, IDBFactory } from "./part-000.ts";
import type { SVGImageElement } from "./part-002.ts";
import type { CSSUnitValue, HighlightRegistry } from "./part-006.ts";
import type { Screen } from "./part-007.ts";
import type { AbortSignal, Event, EventTarget } from "./part-008.ts";
import type { Document } from "./part-009.ts";
import type { Request, Response } from "./part-012.ts";
import type { DOMRect } from "./part-013.ts";
import type { HTMLElement, Performance } from "./part-014.ts";
import type { HTMLImageElement } from "./part-015.ts";
import type { HTMLVideoElement } from "./part-016.ts";
import type { HTMLFormElement } from "./part-017.ts";
import type { HTMLCanvasElement, OffscreenCanvas } from "./part-018.ts";
import type { ImageBitmap, ImageData } from "./part-021.ts";
import type { Worklet } from "./part-022.ts";
import type { Scheduler, XRCamera } from "./part-026.ts";
import type { CacheStorage } from "./part-027.ts";
import type { ReadableStream } from "./part-028.ts";
import type { TrustedScript, TrustedTypePolicyFactory, URL, URLSearchParams } from "./part-029.ts";
import type { VideoFrame } from "./part-032.ts";
import type { Crypto, WebGLRenderingContext, WebGLTexture } from "./part-033.ts";
import type { WebGL2RenderingContext } from "./part-034.ts";
import type { XRFrame, XRSession, XRView } from "./part-037.ts";
import type { XRCompositionLayer, XRCubeLayer, XRCylinderLayer, XREquirectLayer, XRLayer, XRLightProbe, XRProjectionLayer, XRQuadLayer, XRViewport, XRWebGLDepthInformation } from "./part-038.ts";
import type { Availability } from "./part-040.ts";
import type { ImageBitmapOptions } from "./part-046.ts";
import type { PrivateToken, ProgressEventInit, PropertyDefinition } from "./part-050.ts";
import type { RequestInit } from "./part-052.ts";
import type { StructuredSerializeOptions, SummarizerCreateCoreOptions, SummarizerCreateOptions, SummarizerFormat, SummarizerLength, SummarizerSummarizeOptions, SummarizerType } from "./part-053.ts";
import type { WindowControlsOverlayGeometryChangeEventInit, XMLHttpRequestResponseType, XRCubeLayerInit, XRCylinderLayerInit, XREquirectLayerInit, XREye, XRLayerEventInit } from "./part-055.ts";
import type { XRProjectionLayerInit, XRQuadLayerInit } from "./part-056.ts";
import type { GlobalScope } from "./part-061.ts";

export interface XRSubImage {
	readonly viewport: XRViewport;
}

export interface XRSubImageConstructor extends Function {
	readonly prototype: XRSubImage;
}

export interface XRWebGLSubImage extends XRSubImage {
	readonly colorTexture: WebGLTexture;
	readonly depthStencilTexture: WebGLTexture | null;
	readonly motionVectorTexture: WebGLTexture | null;
	readonly imageIndex: number | null;
	readonly colorTextureWidth: number;
	readonly colorTextureHeight: number;
	readonly depthStencilTextureWidth: number | null;
	readonly depthStencilTextureHeight: number | null;
}

export interface XRWebGLSubImageConstructor extends Function {
	readonly prototype: XRWebGLSubImage;
}

export interface XRWebGLBinding {
	readonly nativeProjectionScaleFactor?: number;
	readonly usesDepthValues?: boolean;
	createProjectionLayer?(init?: XRProjectionLayerInit): XRProjectionLayer;
	createQuadLayer?(init?: XRQuadLayerInit): XRQuadLayer;
	createCylinderLayer?(init?: XRCylinderLayerInit): XRCylinderLayer;
	createEquirectLayer?(init?: XREquirectLayerInit): XREquirectLayer;
	createCubeLayer?(init?: XRCubeLayerInit): XRCubeLayer;
	getSubImage?(layer: XRCompositionLayer, frame: XRFrame, eye?: XREye): XRWebGLSubImage;
	getViewSubImage?(layer: XRProjectionLayer, view: XRView): XRWebGLSubImage;
	getCameraImage?(camera: XRCamera): WebGLTexture | null;
	getDepthInformation?(view: XRView): XRWebGLDepthInformation | null;
	getReflectionCubeMap?(lightProbe: XRLightProbe): WebGLTexture | null;
}

export interface XRWebGLBindingConstructor extends Function {
	new (session: XRSession, context: WebGLRenderingContext | WebGL2RenderingContext): XRWebGLBinding;
	readonly prototype: XRWebGLBinding;
}

export interface XRLayerEvent extends Event {
	readonly layer: XRLayer;
}

export interface XRLayerEventConstructor extends Function {
	new (type: string, eventInitDict: XRLayerEventInit): XRLayerEvent;
	readonly prototype: XRLayerEvent;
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

export interface ScreenDetails extends EventTarget {
	readonly screens: Iterable<ScreenDetailed>;
	readonly currentScreen: ScreenDetailed;
	onscreenschange: unknown;
	oncurrentscreenchange: unknown;
}

export interface ScreenDetailsConstructor extends Function {
	readonly prototype: ScreenDetails;
}

export interface ScreenDetailed extends Screen {
	readonly availLeft: number;
	readonly availTop: number;
	readonly left: number;
	readonly top: number;
	readonly isPrimary: boolean;
	readonly isInternal: boolean;
	readonly devicePixelRatio: number;
	readonly label: string;
}

export interface ScreenDetailedConstructor extends Function {
	readonly prototype: ScreenDetailed;
}

export interface Summarizer {
	summarize(input: string, options?: SummarizerSummarizeOptions): Promise<string>;
	summarizeStreaming(input: string, options?: SummarizerSummarizeOptions): ReadableStream;
	readonly sharedContext: string;
	readonly type: SummarizerType;
	readonly format: SummarizerFormat;
	readonly length: SummarizerLength;
	readonly expectedInputLanguages: Iterable<string> | null;
	readonly expectedContextLanguages: Iterable<string> | null;
	readonly outputLanguage: string | null;
	measureInputUsage(input: string, options?: SummarizerSummarizeOptions): Promise<number>;
	readonly inputQuota: number;
	destroy(): void;
}

export interface SummarizerConstructor extends Function {
	readonly prototype: Summarizer;
	create(options?: SummarizerCreateOptions): Promise<Summarizer>;
	availability(options?: SummarizerCreateCoreOptions): Promise<Availability>;
}

export interface CreateMonitor extends EventTarget {
	ondownloadprogress: unknown;
}

export interface CreateMonitorConstructor extends Function {
	readonly prototype: CreateMonitor;
}

export interface XMLHttpRequestEventTarget extends EventTarget {

}

export interface XMLHttpRequestEventTargetConstructor extends Function {
	readonly prototype: XMLHttpRequestEventTarget;
}

export interface XMLHttpRequestUpload extends XMLHttpRequestEventTarget {

}

export interface XMLHttpRequestUploadConstructor extends Function {
	readonly prototype: XMLHttpRequestUpload;
}

export interface XMLHttpRequest extends XMLHttpRequestEventTarget {
	onreadystatechange: unknown;
	readonly readyState: number;
	open(method: string, url: string | URL): void;
	open(method: string, url: string | URL, async: boolean, username?: string | URL | null, password?: string | URL | null): void;
	setRequestHeader(name: string, value: string): void;
	timeout: number;
	withCredentials: boolean;
	readonly upload: XMLHttpRequestUpload;
	send(body?: Document | Blob | ArrayBuffer | ArrayBufferView | FormData | URLSearchParams | string | URL | null): void;
	abort(): void;
	readonly responseURL: string;
	readonly status: number;
	readonly statusText: string;
	getResponseHeader(name: string): string | null;
	getAllResponseHeaders(): string;
	overrideMimeType(mime: string): void;
	responseType: XMLHttpRequestResponseType;
	readonly response: unknown;
	readonly responseText: string;
	readonly responseXML: Document | null;
	setPrivateToken?(privateToken: PrivateToken): void;
}

export interface XMLHttpRequestConstructor extends Function {
	new (): XMLHttpRequest;
	readonly prototype: XMLHttpRequest;
}

export interface FormData {
	append(name: string | URL, value: string | URL): void;
	append(name: string | URL, blobValue: Blob, filename?: string | URL): void;
	delete(name: string | URL): void;
	get(name: string | URL): File | string | null;
	getAll(name: string | URL): Iterable<File | string>;
	has(name: string | URL): boolean;
	set(name: string | URL, value: string | URL): void;
	set(name: string | URL, blobValue: Blob, filename?: string | URL): void;
	entries(): IterableIterator<[string, File | string]>;
	keys(): IterableIterator<string>;
	values(): IterableIterator<File | string>;
}

export interface FormDataConstructor extends Function {
	new (form?: HTMLFormElement, submitter?: HTMLElement | null): FormData;
	readonly prototype: FormData;
}

export interface ProgressEvent extends Event {
	readonly lengthComputable: boolean;
	readonly loaded: number;
	readonly total: number;
}

export interface ProgressEventConstructor extends Function {
	new (type: string, eventInitDict?: ProgressEventInit): ProgressEvent;
	readonly prototype: ProgressEvent;
}

export interface Global extends GlobalScope {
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

export interface ConsoleNamespace {
	assert(condition?: boolean, ...data: unknown[]): void;
	clear(): void;
	debug(...data: unknown[]): void;
	error(...data: unknown[]): void;
	info(...data: unknown[]): void;
	log(...data: unknown[]): void;
	table(tabularData?: unknown, properties?: Iterable<string>): void;
	trace(...data: unknown[]): void;
	warn(...data: unknown[]): void;
	dir(item?: unknown, options?: unknown): void;
	dirxml(...data: unknown[]): void;
	count(label?: string): void;
	countReset(label?: string): void;
	group(...data: unknown[]): void;
	groupCollapsed(...data: unknown[]): void;
	groupEnd(): void;
	time(label?: string): void;
	timeLog(label?: string, ...data: unknown[]): void;
	timeEnd(label?: string): void;
}

export interface CssNamespace {
	escape(ident: string): string;
	supports(property: string, value: string): boolean;
	supports(conditionText: string): boolean;
	readonly highlights: HighlightRegistry;
	readonly paintWorklet: Worklet;
	registerProperty(definition: PropertyDefinition): void;
	number(value: number): CSSUnitValue;
	percent(value: number): CSSUnitValue;
	cap(value: number): CSSUnitValue;
	ch(value: number): CSSUnitValue;
	em(value: number): CSSUnitValue;
	ex(value: number): CSSUnitValue;
	ic(value: number): CSSUnitValue;
	lh(value: number): CSSUnitValue;
	rcap(value: number): CSSUnitValue;
	rch(value: number): CSSUnitValue;
	rem(value: number): CSSUnitValue;
	rex(value: number): CSSUnitValue;
	ric(value: number): CSSUnitValue;
	rlh(value: number): CSSUnitValue;
	vw(value: number): CSSUnitValue;
	vh(value: number): CSSUnitValue;
	vi(value: number): CSSUnitValue;
	vb(value: number): CSSUnitValue;
	vmin(value: number): CSSUnitValue;
	vmax(value: number): CSSUnitValue;
	svw(value: number): CSSUnitValue;
	svh(value: number): CSSUnitValue;
	svi(value: number): CSSUnitValue;
	svb(value: number): CSSUnitValue;
	svmin(value: number): CSSUnitValue;
	svmax(value: number): CSSUnitValue;
	lvw(value: number): CSSUnitValue;
	lvh(value: number): CSSUnitValue;
	lvi(value: number): CSSUnitValue;
	lvb(value: number): CSSUnitValue;
	lvmin(value: number): CSSUnitValue;
	lvmax(value: number): CSSUnitValue;
	dvw(value: number): CSSUnitValue;
	dvh(value: number): CSSUnitValue;
	dvi(value: number): CSSUnitValue;
	dvb(value: number): CSSUnitValue;
	dvmin(value: number): CSSUnitValue;
	dvmax(value: number): CSSUnitValue;
	cqw(value: number): CSSUnitValue;
	cqh(value: number): CSSUnitValue;
	cqi(value: number): CSSUnitValue;
	cqb(value: number): CSSUnitValue;
	cqmin(value: number): CSSUnitValue;
	cqmax(value: number): CSSUnitValue;
	cm(value: number): CSSUnitValue;
	mm(value: number): CSSUnitValue;
	Q(value: number): CSSUnitValue;
	in(value: number): CSSUnitValue;
	pt(value: number): CSSUnitValue;
	pc(value: number): CSSUnitValue;
	px(value: number): CSSUnitValue;
	deg(value: number): CSSUnitValue;
	grad(value: number): CSSUnitValue;
	rad(value: number): CSSUnitValue;
	turn(value: number): CSSUnitValue;
	s(value: number): CSSUnitValue;
	ms(value: number): CSSUnitValue;
	Hz(value: number): CSSUnitValue;
	kHz(value: number): CSSUnitValue;
	dpi(value: number): CSSUnitValue;
	dpcm(value: number): CSSUnitValue;
	dppx(value: number): CSSUnitValue;
	fr(value: number): CSSUnitValue;
}

export type AacBitstreamFormat = "aac" | "adts";

export interface AacEncoderConfig {
	format?: AacBitstreamFormat;
}

export type AccelerometerLocalCoordinateSystem = "device" | "screen";

export interface AccelerometerSensorOptions {
	frequency?: number;
	referenceFrame?: AccelerometerLocalCoordinateSystem;
}

export type ActivationBlockersMixinBlockerReason = "" | "illegal_subframe" | "unsuccessful_registration" | "recently_attached" | "intersection_changed" | "intersection_out_of_viewport_or_clipped" | "intersection_occluded_or_distorted" | "style_invalid" | "type_invalid";

export interface AddEventListenerOptions {
	capture?: boolean;
	passive?: boolean;
	once?: boolean;
	signal?: AbortSignal;
}

export interface AddressErrors {
	addressLine?: string;
	city?: string;
	country?: string;
	dependentLocality?: string;
	organization?: string;
	phone?: string;
	postalCode?: string;
	recipient?: string;
	region?: string;
	sortingCode?: string;
}

export interface AddressInit {
	country?: string;
	addressLine?: Iterable<string>;
	region?: string;
	city?: string;
	dependentLocality?: string;
	postalCode?: string;
	sortingCode?: string;
	organization?: string;
	recipient?: string;
	phone?: string;
}

export type AlignSetting = "start" | "center" | "end" | "left" | "right";

