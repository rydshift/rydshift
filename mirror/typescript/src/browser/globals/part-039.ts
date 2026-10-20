// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { IDBFactory } from "./part-000.ts";
import type { AnimationTimeline } from "./part-003.ts";
import type { DOMException, Performance, TrustedScript, TrustedTypePolicyFactory } from "./part-005.ts";
import type { MediaStreamTrackAudioStats, MediaStreamTrackVideoStats } from "./part-008.ts";
import type { HighlightRegistry } from "./part-012.ts";
import type { CSSNumericValue } from "./part-013.ts";
import type { CSSUnitValue } from "./part-014.ts";
import type { Blob } from "./part-016.ts";
import type { SVGImageElement } from "./part-019.ts";
import type { AbortSignal, Event, EventTarget } from "./part-021.ts";
import type { Element } from "./part-023.ts";
import type { CacheStorage } from "./part-025.ts";
import type { Request, Response, Scheduler, VideoFrame } from "./part-027.ts";
import type { HTMLImageElement, HTMLVideoElement } from "./part-029.ts";
import type { HTMLCanvasElement } from "./part-031.ts";
import type { OffscreenCanvas } from "./part-032.ts";
import type { ImageBitmap, ImageData } from "./part-034.ts";
import type { Worklet } from "./part-035.ts";
import type { Crypto, URL } from "./part-038.ts";
import type { AudioOutputOptions } from "./part-040.ts";
import type { CaptureHandle, CaptureHandleConfig, ChannelCountMode, ChannelInterpretation } from "./part-041.ts";
import type { DisplayMediaStreamOptions } from "./part-042.ts";
import type { ImageBitmapOptions } from "./part-046.ts";
import type { MediaDeviceKind, MediaStreamConstraints, MediaStreamTrackEventInit, MediaStreamTrackState, MediaTrackCapabilities } from "./part-047.ts";
import type { MediaTrackConstraints, MediaTrackSettings, MediaTrackSupportedConstraints } from "./part-048.ts";
import type { PropertyDefinition } from "./part-050.ts";
import type { RequestInit, ScrollAxis, ScrollTimelineOptions, SensorErrorEventInit } from "./part-052.ts";
import type { StructuredSerializeOptions } from "./part-053.ts";
import type { ViewTimelineOptions } from "./part-054.ts";
import type { GlobalScope } from "./part-060.ts";

export interface URLSearchParams {
	readonly size: number;
	append(name: string | URL, value: string | URL): void;
	delete(name: string | URL, value?: string | URL): void;
	get(name: string | URL): string | null;
	getAll(name: string | URL): Iterable<string>;
	has(name: string | URL, value?: string | URL): boolean;
	set(name: string | URL, value: string | URL): void;
	sort(): void;
	entries(): IterableIterator<[string, string]>;
	keys(): IterableIterator<string>;
	values(): IterableIterator<string>;
}

export interface URLSearchParamsConstructor extends Function {
	new (init?: Iterable<Iterable<string | URL>> | Record<string, string | URL> | string | URL): URLSearchParams;
	readonly prototype: URLSearchParams;
}

export interface MediaStream extends EventTarget {
	readonly id: string;
	getAudioTracks(): Iterable<MediaStreamTrack>;
	getVideoTracks(): Iterable<MediaStreamTrack>;
	getTracks(): Iterable<MediaStreamTrack>;
	getTrackById(trackId: string): MediaStreamTrack | null;
	addTrack(track: MediaStreamTrack): void;
	removeTrack(track: MediaStreamTrack): void;
	clone(): MediaStream;
	readonly active: boolean;
	onaddtrack: unknown;
	onremovetrack: unknown;
}

export interface MediaStreamConstructor extends Function {
	new (): MediaStream;
	new (stream: MediaStream): MediaStream;
	new (tracks: Iterable<MediaStreamTrack>): MediaStream;
	readonly prototype: MediaStream;
}

export interface MediaStreamTrack extends EventTarget {
	readonly kind: string;
	readonly id: string;
	readonly label: string;
	enabled: boolean;
	readonly muted?: boolean;
	onmute: unknown;
	onunmute: unknown;
	readonly readyState: MediaStreamTrackState;
	onended: unknown;
	clone(): MediaStreamTrack;
	stop(): void;
	getCapabilities?(): MediaTrackCapabilities;
	getConstraints(): MediaTrackConstraints;
	getSettings(): MediaTrackSettings;
	applyConstraints(constraints?: MediaTrackConstraints): Promise<void>;
	readonly stats?: MediaStreamTrackAudioStats | MediaStreamTrackVideoStats | null;
	onconfigurationchange?: unknown;
	contentHint?: string;
	getCaptureHandle?(): CaptureHandle | null;
	oncapturehandlechange?: unknown;
}

export interface MediaStreamTrackConstructor extends Function {
	readonly prototype: MediaStreamTrack;
}

export interface MediaStreamTrackEvent extends Event {
	readonly track: MediaStreamTrack;
}

export interface MediaStreamTrackEventConstructor extends Function {
	new (type: string, eventInitDict: MediaStreamTrackEventInit): MediaStreamTrackEvent;
	readonly prototype: MediaStreamTrackEvent;
}

export interface OverconstrainedError extends DOMException {
	readonly constraint?: string;
}

export interface OverconstrainedErrorConstructor extends Function {
	new (constraint: string, message?: string): OverconstrainedError;
	readonly prototype: OverconstrainedError;
}

export interface MediaDevices extends EventTarget {
	ondevicechange?: unknown;
	enumerateDevices(): Promise<Iterable<MediaDeviceInfo>>;
	selectAudioOutput?(options?: AudioOutputOptions): Promise<MediaDeviceInfo>;
	getDisplayMedia?(options?: DisplayMediaStreamOptions): Promise<MediaStream>;
	setCaptureHandleConfig?(config?: CaptureHandleConfig): void;
	getSupportedConstraints(): MediaTrackSupportedConstraints;
	getUserMedia(constraints?: MediaStreamConstraints): Promise<MediaStream>;
}

export interface MediaDevicesConstructor extends Function {
	readonly prototype: MediaDevices;
}

export interface MediaDeviceInfo {
	readonly deviceId: string;
	readonly kind: MediaDeviceKind;
	readonly label: string;
	readonly groupId: string;
	toJSON(): unknown;
}

export interface MediaDeviceInfoConstructor extends Function {
	readonly prototype: MediaDeviceInfo;
}

export interface InputDeviceInfo extends MediaDeviceInfo {
	getCapabilities?(): MediaTrackCapabilities;
}

export interface InputDeviceInfoConstructor extends Function {
	readonly prototype: InputDeviceInfo;
}

export interface CanvasCaptureMediaStreamTrack extends MediaStreamTrack {
	readonly canvas: HTMLCanvasElement;
	requestFrame(): void;
}

export interface CanvasCaptureMediaStreamTrackConstructor extends Function {
	readonly prototype: CanvasCaptureMediaStreamTrack;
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

export interface Sensor extends EventTarget {
	readonly activated: boolean;
	readonly hasReading: boolean;
	readonly timestamp: number | null;
	start(): void;
	stop(): void;
	onreading: unknown;
	onactivate: unknown;
	onerror: unknown;
}

export interface SensorConstructor extends Function {
	readonly prototype: Sensor;
}

export interface SensorErrorEvent extends Event {
	readonly error: DOMException;
}

export interface SensorErrorEventConstructor extends Function {
	new (type: string, errorEventInitDict: SensorErrorEventInit): SensorErrorEvent;
	readonly prototype: SensorErrorEvent;
}

export interface EXT_texture_compression_bptc {

}

export interface EXT_texture_compression_bptcConstructor extends Function {
	readonly prototype: EXT_texture_compression_bptc;
}

export interface Global extends GlobalScope {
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
}

export interface CssNamespace {
	escape(ident: string): string;
	supports(property: string, value: string): boolean;
	supports(conditionText: string): boolean;
	readonly paintWorklet: Worklet;
	readonly highlights: HighlightRegistry;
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
	registerProperty(definition: PropertyDefinition): void;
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

export interface AllAcceptedCredentialsOptions {
	rpId: string;
	userId: string;
	allAcceptedCredentialIds: Iterable<string>;
}

export type AlphaOption = "keep" | "discard";

export interface AnalyserOptions {
	channelCount?: number;
	channelCountMode?: ChannelCountMode;
	channelInterpretation?: ChannelInterpretation;
	fftSize?: number;
	maxDecibels?: number;
	minDecibels?: number;
	smoothingTimeConstant?: number;
}

