// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { ReadableStream, UIEvent, WritableStream } from "./part-003.ts";
import type { PerformanceEntry } from "./part-013.ts";
import type { XRSpace } from "./part-017.ts";
import type { WebGLShader } from "./part-020.ts";
import type { Event, EventTarget } from "./part-021.ts";
import type { AbstractRange, Element } from "./part-023.ts";
import type { ExtendableEvent } from "./part-025.ts";
import type { PerformanceResourceTiming } from "./part-026.ts";
import type { HTMLElement } from "./part-028.ts";
import type { AudioTrackList, TextTrackList, VideoTrackList } from "./part-029.ts";
import type { TimeRanges } from "./part-030.ts";
import type { NotRestoredReasons } from "./part-034.ts";
import type { MediaStreamTrack } from "./part-039.ts";
import type { AppendMode } from "./part-040.ts";
import type { BufferedChangeEventInit, CaptureStartFocusBehavior } from "./part-041.ts";
import type { ContentIndexEventInit } from "./part-042.ts";
import type { EndOfStreamError } from "./part-043.ts";
import type { HighlightHitResult, HighlightType, HighlightsFromPointOptions } from "./part-045.ts";
import type { MediaStreamTrackProcessorInit } from "./part-047.ts";
import type { NavigationTimingType } from "./part-048.ts";
import type { PerformanceTimingConfidenceValue } from "./part-049.ts";
import type { ReadyState, RemotePlaybackState } from "./part-052.ts";
import type { TouchEventInit, TouchInit, TouchType } from "./part-053.ts";

export interface ContentIndexEvent extends ExtendableEvent {
	readonly id: string;
}

export interface ContentIndexEventConstructor extends Function {
	new (type: string, init: ContentIndexEventInit): ContentIndexEvent;
	readonly prototype: ContentIndexEvent;
}

export interface EXT_texture_compression_rgtc {

}

export interface EXT_texture_compression_rgtcConstructor extends Function {
	readonly prototype: EXT_texture_compression_rgtc;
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

export interface Highlight {
	readonly size: number;
	has(value: AbstractRange): boolean;
	values(): IterableIterator<AbstractRange>;
	add(value: AbstractRange): Highlight;
	delete(value: AbstractRange): boolean;
	clear(): void;
	priority: number;
	type: HighlightType;
}

export interface HighlightConstructor extends Function {
	new (...initialRanges: AbstractRange[]): Highlight;
	readonly prototype: Highlight;
}

export interface HighlightRegistry {
	readonly size: number;
	get(key: string): Highlight | undefined;
	has(key: string): boolean;
	entries(): IterableIterator<[string, Highlight]>;
	keys(): IterableIterator<string>;
	values(): IterableIterator<Highlight>;
	set(key: string, value: Highlight): HighlightRegistry;
	delete(key: string): boolean;
	clear(): void;
	highlightsFromPoint?(x: number, y: number, options?: HighlightsFromPointOptions): Iterable<HighlightHitResult>;
}

export interface HighlightRegistryConstructor extends Function {
	readonly prototype: HighlightRegistry;
}

export interface Touch {
	readonly identifier?: number;
	readonly target?: EventTarget;
	readonly screenX?: number;
	readonly screenY?: number;
	readonly clientX?: number;
	readonly clientY?: number;
	readonly pageX?: number;
	readonly pageY?: number;
	readonly radiusX?: number;
	readonly radiusY?: number;
	readonly rotationAngle?: number;
	readonly force?: number;
	readonly altitudeAngle?: number;
	readonly azimuthAngle?: number;
	readonly touchType?: TouchType;
}

export interface TouchConstructor extends Function {
	new (touchInitDict: TouchInit): Touch;
	readonly prototype: Touch;
}

export interface TouchList {
	readonly length: number;
	item(index: number): unknown;
}

export interface TouchListConstructor extends Function {
	readonly prototype: TouchList;
}

export interface TouchEvent extends UIEvent {
	readonly touches: unknown;
	readonly targetTouches: unknown;
	readonly changedTouches: unknown;
	readonly altKey: boolean;
	readonly metaKey: boolean;
	readonly ctrlKey: boolean;
	readonly shiftKey: boolean;
}

export interface TouchEventConstructor extends Function {
	new (type: string, eventInitDict?: TouchEventInit): TouchEvent;
	readonly prototype: TouchEvent;
}

export interface LargestContentfulPaint extends PerformanceEntry {
	readonly loadTime: number;
	readonly renderTime: number;
	readonly size: number;
	readonly id: string;
	readonly url: string;
	readonly element: Element | null;
	toJSON(): unknown;
	readonly paintTime?: number;
	readonly presentationTime?: number | null;
}

export interface LargestContentfulPaintConstructor extends Function {
	readonly prototype: LargestContentfulPaint;
}

export interface XRAnchor {
	readonly anchorSpace: XRSpace;
	delete(): void;
}

export interface XRAnchorConstructor extends Function {
	readonly prototype: XRAnchor;
}

export interface XRAnchorSet {
	readonly size: number;
	has(value: XRAnchor): boolean;
	values(): IterableIterator<XRAnchor>;
}

export interface XRAnchorSetConstructor extends Function {
	readonly prototype: XRAnchorSet;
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

export interface WEBGL_debug_shaders {
	getTranslatedShaderSource(shader: WebGLShader): string;
}

export interface WEBGL_debug_shadersConstructor extends Function {
	readonly prototype: WEBGL_debug_shaders;
}

export interface OES_texture_float {

}

export interface OES_texture_floatConstructor extends Function {
	readonly prototype: OES_texture_float;
}

export interface PerformanceNavigationTiming extends PerformanceResourceTiming {
	readonly unloadEventStart: number;
	readonly unloadEventEnd: number;
	readonly domInteractive: number;
	readonly domContentLoadedEventStart: number;
	readonly domContentLoadedEventEnd: number;
	readonly domComplete: number;
	readonly loadEventStart: number;
	readonly loadEventEnd: number;
	readonly type: NavigationTimingType;
	readonly redirectCount: number;
	readonly criticalCHRestart?: number;
	readonly notRestoredReasons?: NotRestoredReasons | null;
	readonly confidence?: PerformanceTimingConfidence;
	toJSON(): unknown;
	readonly activationStart?: number;
}

export interface PerformanceNavigationTimingConstructor extends Function {
	readonly prototype: PerformanceNavigationTiming;
}

export interface PerformanceTimingConfidence {
	readonly randomizedTriggerRate: number;
	readonly value: PerformanceTimingConfidenceValue;
	toJSON(): unknown;
}

export interface PerformanceTimingConfidenceConstructor extends Function {
	readonly prototype: PerformanceTimingConfidence;
}

export interface PerformanceTiming {
	readonly navigationStart: number;
	readonly unloadEventStart: number;
	readonly unloadEventEnd: number;
	readonly redirectStart: number;
	readonly redirectEnd: number;
	readonly fetchStart: number;
	readonly domainLookupStart: number;
	readonly domainLookupEnd: number;
	readonly connectStart: number;
	readonly connectEnd: number;
	readonly secureConnectionStart?: number;
	readonly requestStart: number;
	readonly responseStart: number;
	readonly responseEnd: number;
	readonly domLoading: number;
	readonly domInteractive: number;
	readonly domContentLoadedEventStart: number;
	readonly domContentLoadedEventEnd: number;
	readonly domComplete: number;
	readonly loadEventStart: number;
	readonly loadEventEnd: number;
	toJSON?(): unknown;
}

export interface PerformanceTimingConstructor extends Function {
	readonly prototype: PerformanceTiming;
}

export interface PerformanceNavigation {
	readonly type: number;
	readonly redirectCount: number;
	toJSON?(): unknown;
}

export interface PerformanceNavigationConstructor extends Function {
	readonly prototype: PerformanceNavigation;
}

export interface MediaSource extends EventTarget {
	readonly handle?: MediaSourceHandle;
	readonly sourceBuffers: SourceBufferList;
	readonly activeSourceBuffers: SourceBufferList;
	readonly readyState?: ReadyState;
	duration: number;
	onsourceopen?: unknown;
	onsourceended?: unknown;
	onsourceclose?: unknown;
	addSourceBuffer(type: string): EventTarget;
	removeSourceBuffer(sourceBuffer: SourceBuffer): void;
	endOfStream(error?: EndOfStreamError): void;
	setLiveSeekableRange?(start: number, end: number): void;
	clearLiveSeekableRange?(): void;
}

export interface MediaSourceConstructor extends Function {
	new (): MediaSource;
	readonly prototype: MediaSource;
	readonly canConstructInDedicatedWorker?: boolean;
	isTypeSupported(type: string): boolean;
}

export interface MediaSourceHandle {

}

export interface MediaSourceHandleConstructor extends Function {
	readonly prototype: MediaSourceHandle;
}

export interface SourceBuffer extends EventTarget {
	mode?: AppendMode;
	readonly updating?: boolean;
	readonly buffered?: TimeRanges;
	timestampOffset?: number;
	readonly audioTracks?: AudioTrackList;
	readonly videoTracks?: VideoTrackList;
	readonly textTracks?: TextTrackList;
	appendWindowStart?: number;
	appendWindowEnd?: number;
	onupdatestart?: unknown;
	onupdate?: unknown;
	onupdateend?: unknown;
	onerror?: unknown;
	onabort?: unknown;
	appendBuffer?(data: ArrayBuffer | ArrayBufferView): void;
	abort(): void;
	changeType?(type: string): void;
	remove?(start: number, end: number): void;
}

export interface SourceBufferConstructor extends Function {
	readonly prototype: SourceBuffer;
}

export interface SourceBufferList extends EventTarget {
	readonly length?: number;
	onaddsourcebuffer?: unknown;
	onremovesourcebuffer?: unknown;
}

export interface SourceBufferListConstructor extends Function {
	readonly prototype: SourceBufferList;
}

export interface ManagedMediaSource extends MediaSource {
	readonly streaming: boolean;
	onstartstreaming: unknown;
	onendstreaming: unknown;
}

export interface ManagedMediaSourceConstructor extends Function {
	new (): ManagedMediaSource;
	readonly prototype: ManagedMediaSource;
}

export interface BufferedChangeEvent extends Event {
	readonly addedRanges: TimeRanges;
	readonly removedRanges: TimeRanges;
}

export interface BufferedChangeEventConstructor extends Function {
	new (type: string, eventInitDict?: BufferedChangeEventInit): BufferedChangeEvent;
	readonly prototype: BufferedChangeEvent;
}

export interface ManagedSourceBuffer extends SourceBuffer {
	onbufferedchange: unknown;
}

export interface ManagedSourceBufferConstructor extends Function {
	readonly prototype: ManagedSourceBuffer;
}

export interface MediaStreamTrackProcessor {
	readonly readable: ReadableStream;
}

export interface MediaStreamTrackProcessorConstructor extends Function {
	new (init: MediaStreamTrackProcessorInit): MediaStreamTrackProcessor;
	readonly prototype: MediaStreamTrackProcessor;
}

export interface VideoTrackGenerator {
	readonly writable: WritableStream;
	muted: boolean;
	readonly track: MediaStreamTrack;
}

export interface VideoTrackGeneratorConstructor extends Function {
	new (): VideoTrackGenerator;
	readonly prototype: VideoTrackGenerator;
}

