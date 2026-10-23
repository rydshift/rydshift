// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Blob } from "./part-000.ts";
import type { StylePropertyMap } from "./part-006.ts";
import type { CSSStyleDeclaration } from "./part-007.ts";
import type { Event, EventTarget, Node } from "./part-008.ts";
import type { Element } from "./part-010.ts";
import type { DOMRectReadOnly } from "./part-013.ts";
import type { DOMStringMap, HTMLElement } from "./part-014.ts";
import type { AudioTrackList, TextTrackList, TimeRanges, VideoTrackList } from "./part-016.ts";
import type { Window } from "./part-020.ts";
import type { MediaStreamTrack } from "./part-024.ts";
import type { PerformanceEntry } from "./part-025.ts";
import type { DOMException } from "./part-035.ts";
import type { AppendMode } from "./part-040.ts";
import type { BufferedChangeEventInit } from "./part-041.ts";
import type { EndOfStreamError, EventInit, FocusOptions } from "./part-043.ts";
import type { LoginStatus, MediaCapabilitiesDecodingInfo, MediaCapabilitiesEncodingInfo, MediaDecodingConfiguration, MediaEncodingConfiguration } from "./part-047.ts";
import type { MediaTrackConstraintSet } from "./part-048.ts";
import type { PromptResponseObject } from "./part-050.ts";
import type { ReadyState, ScriptInvokerType, ScriptWindowAttribution } from "./part-052.ts";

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

export interface LayoutShift extends PerformanceEntry {
	readonly value: number;
	readonly hadRecentInput: boolean;
	readonly lastInputTime: number;
	readonly sources?: Iterable<LayoutShiftAttribution>;
	toJSON(): unknown;
}

export interface LayoutShiftConstructor extends Function {
	readonly prototype: LayoutShift;
}

export interface LayoutShiftAttribution {
	readonly node: Node | null;
	readonly previousRect: DOMRectReadOnly;
	readonly currentRect: DOMRectReadOnly;
}

export interface LayoutShiftAttributionConstructor extends Function {
	readonly prototype: LayoutShiftAttribution;
}

export interface FontData {
	blob(): Promise<Blob>;
	readonly postscriptName: string;
	readonly fullName: string;
	readonly family: string;
	readonly style: string;
}

export interface FontDataConstructor extends Function {
	readonly prototype: FontData;
}

export interface NavigatorLogin {
	setStatus(status: LoginStatus): Promise<void>;
}

export interface NavigatorLoginConstructor extends Function {
	readonly prototype: NavigatorLogin;
}

export interface PerformanceLongAnimationFrameTiming extends PerformanceEntry {
	readonly startTime: number;
	readonly duration: number;
	readonly name: string;
	readonly entryType: string;
	readonly renderStart: number;
	readonly styleAndLayoutStart: number;
	readonly blockingDuration: number;
	readonly firstUIEventTimestamp: number;
	readonly scripts: Iterable<PerformanceScriptTiming>;
	toJSON(): unknown;
	readonly paintTime?: number;
	readonly presentationTime?: number | null;
}

export interface PerformanceLongAnimationFrameTimingConstructor extends Function {
	readonly prototype: PerformanceLongAnimationFrameTiming;
}

export interface PerformanceScriptTiming extends PerformanceEntry {
	readonly startTime: number;
	readonly duration: number;
	readonly name: string;
	readonly entryType: string;
	readonly invokerType: ScriptInvokerType;
	readonly invoker: string;
	readonly executionStart: number;
	readonly sourceURL: string;
	readonly sourceFunctionName: string;
	readonly sourceCharPosition: number;
	readonly pauseDuration: number;
	readonly forcedStyleAndLayoutDuration: number;
	readonly window: Window | null;
	readonly windowAttribution: ScriptWindowAttribution;
	toJSON(): unknown;
}

export interface PerformanceScriptTimingConstructor extends Function {
	readonly prototype: PerformanceScriptTiming;
}

export interface PerformanceLongTaskTiming extends PerformanceEntry {
	readonly startTime: number;
	readonly duration: number;
	readonly name: string;
	readonly entryType: string;
	readonly attribution: Iterable<TaskAttributionTiming>;
	toJSON(): unknown;
}

export interface PerformanceLongTaskTimingConstructor extends Function {
	readonly prototype: PerformanceLongTaskTiming;
}

export interface TaskAttributionTiming extends PerformanceEntry {
	readonly startTime: number;
	readonly duration: number;
	readonly name: string;
	readonly entryType: string;
	readonly containerType: string;
	readonly containerSrc: string;
	readonly containerId: string;
	readonly containerName: string;
	toJSON(): unknown;
}

export interface TaskAttributionTimingConstructor extends Function {
	readonly prototype: TaskAttributionTiming;
}

export interface NavigatorManagedData extends EventTarget {
	getManagedConfiguration(keys: Iterable<string>): Promise<Record<string, unknown>>;
	onmanagedconfigurationchange: unknown;
}

export interface NavigatorManagedDataConstructor extends Function {
	readonly prototype: NavigatorManagedData;
}

export interface BeforeInstallPromptEvent extends Event {
	prompt?(): Promise<PromptResponseObject>;
}

export interface BeforeInstallPromptEventConstructor extends Function {
	new (type: string, eventInitDict?: EventInit): BeforeInstallPromptEvent;
	readonly prototype: BeforeInstallPromptEvent;
}

export interface MathMLElement extends Element {
	readonly attributeStyleMap?: StylePropertyMap;
	readonly style: CSSStyleDeclaration;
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
	onfocus: unknown;
	oninput: unknown;
	onkeydown: unknown;
	onkeypress?: unknown;
	onkeyup: unknown;
	onmousedown: unknown;
	onmouseenter: unknown;
	onmouseleave: unknown;
	onmousemove: unknown;
	onmouseout: unknown;
	onmouseover: unknown;
	onmouseup: unknown;
	onpaste: unknown;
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
	onselectstart?: unknown;
	ontouchstart?: unknown;
	ontouchend?: unknown;
	ontouchmove?: unknown;
	ontouchcancel?: unknown;
	onbeforexrselect?: unknown;
	readonly dataset: DOMStringMap;
	nonce?: string;
	autofocus: boolean;
	tabIndex: number;
	focus(options?: FocusOptions): void;
	blur(): void;
}

export interface MathMLElementConstructor extends Function {
	readonly prototype: MathMLElement;
}

export interface MediaCapabilities {
	decodingInfo(configuration: MediaDecodingConfiguration): Promise<MediaCapabilitiesDecodingInfo>;
	encodingInfo(configuration: MediaEncodingConfiguration): Promise<MediaCapabilitiesEncodingInfo>;
}

export interface MediaCapabilitiesConstructor extends Function {
	readonly prototype: MediaCapabilities;
}

export interface VideoPlaybackQuality {
	readonly creationTime: number;
	readonly droppedVideoFrames: number;
	readonly totalVideoFrames: number;
	readonly corruptedVideoFrames?: number;
}

export interface VideoPlaybackQualityConstructor extends Function {
	readonly prototype: VideoPlaybackQuality;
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

export interface MediaStreamTrackAudioStats {
	readonly latency: number;
	readonly averageLatency: number;
	readonly minimumLatency: number;
	readonly maximumLatency: number;
	resetLatency(): void;
	toJSON(): unknown;
}

export interface MediaStreamTrackAudioStatsConstructor extends Function {
	readonly prototype: MediaStreamTrackAudioStats;
}

export interface MediaStreamTrackVideoStats {
	readonly deliveredFrames: number;
	readonly discardedFrames: number;
	readonly totalFrames: number;
	toJSON(): unknown;
}

export interface MediaStreamTrackVideoStatsConstructor extends Function {
	readonly prototype: MediaStreamTrackVideoStats;
}

export interface HTMLCameraElement extends HTMLElement {
	readonly track: MediaStreamTrack | null;
	readonly error: DOMException | null;
	setConstraints(constraints?: MediaTrackConstraintSet): void;
	ontrack: unknown;
	onerror: unknown;
	oncancel: unknown;
}

export interface HTMLCameraElementConstructor extends Function {
	readonly prototype: HTMLCameraElement;
}

