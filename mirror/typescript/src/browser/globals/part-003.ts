// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { HostFunction } from "../globals.ts";
import type { CSSNumericValue, PerformanceEntry } from "./part-013.ts";
import type { AbortSignal, Event, EventTarget, InputDeviceCapabilities, Node } from "./part-021.ts";
import type { Element, Range, StaticRange } from "./part-023.ts";
import type { DataTransfer } from "./part-032.ts";
import type { Window } from "./part-033.ts";
import type { URL } from "./part-038.ts";
import type { AnimationPlayState, AnimationReplaceState } from "./part-040.ts";
import type { CompositeOperation, ComputedEffectTiming } from "./part-041.ts";
import type { DocumentTimelineOptions } from "./part-042.ts";
import type { EffectTiming, FocusEventInit } from "./part-043.ts";
import type { GetComposedRangesOptions } from "./part-045.ts";
import type { InputEventInit, IterationCompositeOperation, KeyframeEffectOptions } from "./part-046.ts";
import type { OptionalEffectTiming } from "./part-049.ts";
import type { PressureSource, PressureState, QueuingStrategy, QueuingStrategyInit } from "./part-050.ts";
import type { ReadableStreamBYOBReaderReadOptions, ReadableStreamGetReaderOptions } from "./part-051.ts";
import type { ReadableStreamReadResult, ReadableWritablePair } from "./part-052.ts";
import type { StreamPipeOptions, TextDecodeOptions, TextDecoderOptions, TextEncoderEncodeIntoResult } from "./part-053.ts";
import type { UIEventInit } from "./part-054.ts";

export interface PressureRecord {
	readonly source: PressureSource;
	readonly state: PressureState;
	readonly time: number;
	toJSON(): unknown;
}

export interface PressureRecordConstructor extends Function {
	readonly prototype: PressureRecord;
}

export interface PerformancePaintTiming extends PerformanceEntry {
	toJSON(): unknown;
	readonly paintTime?: number;
	readonly presentationTime?: number | null;
}

export interface PerformancePaintTimingConstructor extends Function {
	readonly prototype: PerformancePaintTiming;
}

export interface TextDecoder {
	decode(input?: ArrayBufferLike | ArrayBufferView, options?: TextDecodeOptions): string;
	readonly encoding: string;
	readonly fatal: boolean;
	readonly ignoreBOM: boolean;
}

export interface TextDecoderConstructor extends Function {
	new (label?: string, options?: TextDecoderOptions): TextDecoder;
	readonly prototype: TextDecoder;
}

export interface TextEncoder {
	encode(input?: string | URL): Uint8Array;
	encodeInto(source: string | URL, destination: Uint8Array): TextEncoderEncodeIntoResult;
	readonly encoding: string;
}

export interface TextEncoderConstructor extends Function {
	new (): TextEncoder;
	readonly prototype: TextEncoder;
}

export interface TextDecoderStream {
	readonly encoding: string;
	readonly fatal: boolean;
	readonly ignoreBOM: boolean;
	readonly readable: ReadableStream;
	readonly writable: WritableStream;
}

export interface TextDecoderStreamConstructor extends Function {
	new (label?: string, options?: TextDecoderOptions): TextDecoderStream;
	readonly prototype: TextDecoderStream;
}

export interface TextEncoderStream {
	readonly encoding: string;
	readonly readable: ReadableStream;
	readonly writable: WritableStream;
}

export interface TextEncoderStreamConstructor extends Function {
	new (): TextEncoderStream;
	readonly prototype: TextEncoderStream;
}

export interface ReadableStream {
	readonly locked: boolean;
	cancel(reason?: unknown): Promise<void>;
	getReader(options?: ReadableStreamGetReaderOptions): ReadableStreamDefaultReader | ReadableStreamBYOBReader;
	pipeThrough(transform: ReadableWritablePair, options?: StreamPipeOptions): ReadableStream;
	pipeTo(destination: WritableStream, options?: StreamPipeOptions): Promise<void>;
	tee(): Iterable<ReadableStream>;
}

export interface ReadableStreamConstructor extends Function {
	new (underlyingSource?: unknown, strategy?: QueuingStrategy): ReadableStream;
	readonly prototype: ReadableStream;
}

export interface ReadableStreamDefaultReader {
	read(): Promise<ReadableStreamReadResult>;
	releaseLock(): void;
	readonly closed: Promise<void>;
	cancel(reason?: unknown): Promise<void>;
}

export interface ReadableStreamDefaultReaderConstructor extends Function {
	new (stream: ReadableStream): ReadableStreamDefaultReader;
	readonly prototype: ReadableStreamDefaultReader;
}

export interface ReadableStreamBYOBReader {
	read(view: ArrayBufferView, options?: ReadableStreamBYOBReaderReadOptions): Promise<ReadableStreamReadResult>;
	releaseLock(): void;
	readonly closed: Promise<void>;
	cancel(reason?: unknown): Promise<void>;
}

export interface ReadableStreamBYOBReaderConstructor extends Function {
	new (stream: ReadableStream): ReadableStreamBYOBReader;
	readonly prototype: ReadableStreamBYOBReader;
}

export interface ReadableStreamDefaultController {
	readonly desiredSize: number | null;
	close(): void;
	enqueue(chunk?: unknown): void;
	error(e?: unknown): void;
}

export interface ReadableStreamDefaultControllerConstructor extends Function {
	readonly prototype: ReadableStreamDefaultController;
}

export interface ReadableByteStreamController {
	readonly byobRequest: ReadableStreamBYOBRequest | null;
	readonly desiredSize: number | null;
	close(): void;
	enqueue(chunk: ArrayBufferView): void;
	error(e?: unknown): void;
}

export interface ReadableByteStreamControllerConstructor extends Function {
	readonly prototype: ReadableByteStreamController;
}

export interface ReadableStreamBYOBRequest {
	readonly view: Uint8Array | null;
	respond(bytesWritten: number): void;
	respondWithNewView(view: ArrayBufferView): void;
}

export interface ReadableStreamBYOBRequestConstructor extends Function {
	readonly prototype: ReadableStreamBYOBRequest;
}

export interface WritableStream {
	readonly locked: boolean;
	abort(reason?: unknown): Promise<void>;
	close(): Promise<void>;
	getWriter(): WritableStreamDefaultWriter;
}

export interface WritableStreamConstructor extends Function {
	new (underlyingSink?: unknown, strategy?: QueuingStrategy): WritableStream;
	readonly prototype: WritableStream;
}

export interface WritableStreamDefaultWriter {
	readonly closed: Promise<void>;
	readonly desiredSize: number | null;
	readonly ready: Promise<void>;
	abort(reason?: unknown): Promise<void>;
	close(): Promise<void>;
	releaseLock(): void;
	write(chunk?: unknown): Promise<void>;
}

export interface WritableStreamDefaultWriterConstructor extends Function {
	new (stream: WritableStream): WritableStreamDefaultWriter;
	readonly prototype: WritableStreamDefaultWriter;
}

export interface WritableStreamDefaultController {
	readonly signal: AbortSignal;
	error(e?: unknown): void;
}

export interface WritableStreamDefaultControllerConstructor extends Function {
	readonly prototype: WritableStreamDefaultController;
}

export interface TransformStream {
	readonly readable: ReadableStream;
	readonly writable: WritableStream;
}

export interface TransformStreamConstructor extends Function {
	new (transformer?: unknown, writableStrategy?: QueuingStrategy, readableStrategy?: QueuingStrategy): TransformStream;
	readonly prototype: TransformStream;
}

export interface TransformStreamDefaultController {
	readonly desiredSize: number | null;
	enqueue(chunk?: unknown): void;
	error(reason?: unknown): void;
	terminate(): void;
}

export interface TransformStreamDefaultControllerConstructor extends Function {
	readonly prototype: TransformStreamDefaultController;
}

export interface ByteLengthQueuingStrategy {
	readonly highWaterMark: number;
	readonly size: HostFunction;
}

export interface ByteLengthQueuingStrategyConstructor extends Function {
	new (init: QueuingStrategyInit): ByteLengthQueuingStrategy;
	readonly prototype: ByteLengthQueuingStrategy;
}

export interface CountQueuingStrategy {
	readonly highWaterMark: number;
	readonly size: HostFunction;
}

export interface CountQueuingStrategyConstructor extends Function {
	new (init: QueuingStrategyInit): CountQueuingStrategy;
	readonly prototype: CountQueuingStrategy;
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

export interface AnimationTimeline {
	readonly currentTime: number | CSSNumericValue | null;
	readonly duration?: number | CSSNumericValue | null;
}

export interface AnimationTimelineConstructor extends Function {
	readonly prototype: AnimationTimeline;
}

export interface DocumentTimeline extends AnimationTimeline {

}

export interface DocumentTimelineConstructor extends Function {
	new (options?: DocumentTimelineOptions): DocumentTimeline;
	readonly prototype: DocumentTimeline;
}

export interface Animation extends EventTarget {
	id: string;
	effect: AnimationEffect | null;
	timeline: AnimationTimeline | null;
	playbackRate: number;
	readonly playState: AnimationPlayState;
	readonly replaceState: AnimationReplaceState;
	readonly pending: boolean;
	readonly ready: Promise<Animation>;
	readonly finished: Promise<Animation>;
	onfinish: unknown;
	oncancel: unknown;
	onremove: unknown;
	cancel(): void;
	finish(): void;
	play(): void;
	pause(): void;
	updatePlaybackRate(playbackRate: number): void;
	reverse(): void;
	persist(): void;
	commitStyles(): void;
	startTime: number | CSSNumericValue | null;
	currentTime: number | CSSNumericValue | null;
	readonly overallProgress?: number | null;
}

export interface AnimationConstructor extends Function {
	new (effect?: AnimationEffect | null, timeline?: AnimationTimeline | null): Animation;
	readonly prototype: Animation;
}

export interface AnimationEffect {
	getTiming(): EffectTiming;
	getComputedTiming(): ComputedEffectTiming;
	updateTiming(timing?: OptionalEffectTiming): void;
}

export interface AnimationEffectConstructor extends Function {
	readonly prototype: AnimationEffect;
}

export interface KeyframeEffect extends AnimationEffect {
	target: Element | null;
	pseudoElement: string | null;
	composite: CompositeOperation;
	getKeyframes(): Iterable<unknown>;
	setKeyframes(keyframes: unknown): void;
	iterationComposite?: IterationCompositeOperation;
}

export interface KeyframeEffectConstructor extends Function {
	new (target: Element | null, keyframes: unknown, options?: number | KeyframeEffectOptions): KeyframeEffect;
	new (source: KeyframeEffect): KeyframeEffect;
	readonly prototype: KeyframeEffect;
}

export interface UIEvent extends Event {
	readonly view: Window | null;
	readonly detail: number;
	initUIEvent(typeArg: string, bubblesArg?: boolean, cancelableArg?: boolean, viewArg?: Window | null, detailArg?: number): void;
	readonly which?: number;
	readonly sourceCapabilities?: InputDeviceCapabilities | null;
}

export interface UIEventConstructor extends Function {
	new (type: string, eventInitDict?: UIEventInit): UIEvent;
	readonly prototype: UIEvent;
}

export interface FocusEvent extends UIEvent {
	readonly relatedTarget: EventTarget | null;
}

export interface FocusEventConstructor extends Function {
	new (type: string, eventInitDict?: FocusEventInit): FocusEvent;
	readonly prototype: FocusEvent;
}

export interface InputEvent extends UIEvent {
	readonly data: string | null;
	readonly isComposing?: boolean;
	readonly inputType: string;
	readonly dataTransfer: DataTransfer | null;
	getTargetRanges(): Iterable<StaticRange>;
}

export interface InputEventConstructor extends Function {
	new (type: string, eventInitDict?: InputEventInit): InputEvent;
	readonly prototype: InputEvent;
}

