// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Blob, IDBFactory } from "./part-000.ts";
import type { SVGImageElement } from "./part-002.ts";
import type { AbortSignal, Event, EventTarget } from "./part-008.ts";
import type { FileSystemDirectoryHandle } from "./part-013.ts";
import type { HTMLImageElement } from "./part-015.ts";
import type { HTMLVideoElement } from "./part-016.ts";
import type { HTMLCanvasElement, OffscreenCanvas } from "./part-018.ts";
import type { ImageBitmap, ImageData } from "./part-021.ts";
import type { LargestContentfulPaint } from "./part-023.ts";
import type { MediaStreamTrack } from "./part-024.ts";
import type { PerformanceEntry } from "./part-025.ts";
import type { CacheStorage } from "./part-027.ts";
import type { VideoFrame } from "./part-032.ts";
import type { AvailabilityStatus } from "./part-040.ts";
import type { BarcodeDetectorOptions, BarcodeFormat } from "./part-041.ts";
import type { DetectedBarcode } from "./part-042.ts";
import type { NavigationType } from "./part-049.ts";
import type { QueuingStrategy } from "./part-051.ts";
import type { ReadableStreamBYOBReaderReadOptions, ReadableStreamGetReaderOptions, ReadableStreamReadResult, ReadableWritablePair } from "./part-052.ts";
import type { SpeechRecognitionErrorCode, SpeechRecognitionErrorEventInit, SpeechRecognitionEventInit, SpeechRecognitionOptions, SpeechSynthesisErrorCode, SpeechSynthesisErrorEventInit, SpeechSynthesisEventInit, StorageBucketOptions, StorageEstimate, StreamPipeOptions } from "./part-053.ts";

export interface BarcodeDetector {
	detect(image: HTMLImageElement | SVGImageElement | HTMLVideoElement | HTMLCanvasElement | ImageBitmap | OffscreenCanvas | VideoFrame | Blob | ImageData): Promise<Iterable<DetectedBarcode>>;
}

export interface BarcodeDetectorConstructor extends Function {
	new (barcodeDetectorOptions?: BarcodeDetectorOptions): BarcodeDetector;
	readonly prototype: BarcodeDetector;
	getSupportedFormats(): Promise<Iterable<BarcodeFormat>>;
}

export interface InteractionContentfulPaint extends PerformanceEntry {
	readonly largestContentfulPaint: LargestContentfulPaint;
	readonly interactionId: number;
	toJSON(): unknown;
	readonly paintTime: number;
	readonly presentationTime: number | null;
}

export interface InteractionContentfulPaintConstructor extends Function {
	readonly prototype: InteractionContentfulPaint;
}

export interface PerformanceSoftNavigation extends PerformanceEntry {
	readonly navigationType: NavigationType;
	readonly interactionId: number;
	getLargestInteractionContentfulPaint(): InteractionContentfulPaint | null;
	toJSON(): unknown;
	readonly paintTime: number;
	readonly presentationTime: number | null;
}

export interface PerformanceSoftNavigationConstructor extends Function {
	readonly prototype: PerformanceSoftNavigation;
}

export interface SpeechRecognition extends EventTarget {
	grammars: SpeechGrammarList;
	lang: string;
	continuous?: boolean;
	interimResults: boolean;
	unspokenPunctuation?: boolean;
	maxAlternatives: number;
	processLocally?: boolean;
	phrases?: Iterable<SpeechRecognitionPhrase>;
	start(): void;
	start(audioTrack: MediaStreamTrack): void;
	stop(): void;
	abort(): void;
	onaudiostart: unknown;
	onsoundstart: unknown;
	onspeechstart: unknown;
	onspeechend: unknown;
	onsoundend: unknown;
	onaudioend: unknown;
	onresult: unknown;
	onnomatch: unknown;
	onerror: unknown;
	onstart: unknown;
	onend: unknown;
}

export interface SpeechRecognitionConstructor extends Function {
	new (): SpeechRecognition;
	readonly prototype: SpeechRecognition;
	available?(options: SpeechRecognitionOptions): Promise<AvailabilityStatus>;
	install?(options: SpeechRecognitionOptions): Promise<boolean>;
}

export interface SpeechRecognitionErrorEvent extends Event {
	readonly error: SpeechRecognitionErrorCode;
	readonly message: string;
}

export interface SpeechRecognitionErrorEventConstructor extends Function {
	new (type: string, eventInitDict: SpeechRecognitionErrorEventInit): SpeechRecognitionErrorEvent;
	readonly prototype: SpeechRecognitionErrorEvent;
}

export interface SpeechRecognitionAlternative {
	readonly transcript: string;
	readonly confidence: number;
}

export interface SpeechRecognitionAlternativeConstructor extends Function {
	readonly prototype: SpeechRecognitionAlternative;
}

export interface SpeechRecognitionResult {
	readonly length: number;
	item(index: number): SpeechRecognitionAlternative | null;
	readonly isFinal: boolean;
}

export interface SpeechRecognitionResultConstructor extends Function {
	readonly prototype: SpeechRecognitionResult;
}

export interface SpeechRecognitionResultList {
	readonly length: number;
	item(index: number): SpeechRecognitionResult | null;
}

export interface SpeechRecognitionResultListConstructor extends Function {
	readonly prototype: SpeechRecognitionResultList;
}

export interface SpeechRecognitionEvent extends Event {
	readonly resultIndex: number;
	readonly results: SpeechRecognitionResultList;
}

export interface SpeechRecognitionEventConstructor extends Function {
	new (type: string, eventInitDict: SpeechRecognitionEventInit): SpeechRecognitionEvent;
	readonly prototype: SpeechRecognitionEvent;
}

export interface SpeechGrammarList {
	readonly length: number;
	item(index: number): unknown;
	addFromString(string: string, weight?: number): void;
}

export interface SpeechGrammarListConstructor extends Function {
	new (): SpeechGrammarList;
	readonly prototype: SpeechGrammarList;
}

export interface SpeechRecognitionPhrase {
	readonly phrase: string;
	readonly boost: number;
}

export interface SpeechRecognitionPhraseConstructor extends Function {
	new (phrase: string, boost?: number): SpeechRecognitionPhrase;
	readonly prototype: SpeechRecognitionPhrase;
}

export interface SpeechSynthesis extends EventTarget {
	readonly pending: boolean;
	readonly speaking: boolean;
	readonly paused: boolean;
	onvoiceschanged: unknown;
	speak(utterance: SpeechSynthesisUtterance): void;
	cancel(): void;
	pause(): void;
	resume(): void;
	getVoices(): Iterable<SpeechSynthesisVoice>;
}

export interface SpeechSynthesisConstructor extends Function {
	readonly prototype: SpeechSynthesis;
}

export interface SpeechSynthesisUtterance extends EventTarget {
	text: string;
	lang: string;
	voice: SpeechSynthesisVoice | null;
	volume: number;
	rate: number;
	pitch: number;
	onstart: unknown;
	onend: unknown;
	onerror: unknown;
	onpause: unknown;
	onresume: unknown;
	onmark: unknown;
	onboundary?: unknown;
}

export interface SpeechSynthesisUtteranceConstructor extends Function {
	new (text?: string): SpeechSynthesisUtterance;
	readonly prototype: SpeechSynthesisUtterance;
}

export interface SpeechSynthesisEvent extends Event {
	readonly utterance: SpeechSynthesisUtterance;
	readonly charIndex: number;
	readonly charLength: number;
	readonly elapsedTime: number;
	readonly name: string;
}

export interface SpeechSynthesisEventConstructor extends Function {
	new (type: string, eventInitDict: SpeechSynthesisEventInit): SpeechSynthesisEvent;
	readonly prototype: SpeechSynthesisEvent;
}

export interface SpeechSynthesisErrorEvent extends SpeechSynthesisEvent {
	readonly error: SpeechSynthesisErrorCode;
}

export interface SpeechSynthesisErrorEventConstructor extends Function {
	new (type: string, eventInitDict: SpeechSynthesisErrorEventInit): SpeechSynthesisErrorEvent;
	readonly prototype: SpeechSynthesisErrorEvent;
}

export interface SpeechSynthesisVoice {
	readonly voiceURI: string;
	readonly name: string;
	readonly lang: string;
	readonly localService: boolean;
	readonly default: boolean;
}

export interface SpeechSynthesisVoiceConstructor extends Function {
	readonly prototype: SpeechSynthesisVoice;
}

export interface StorageManager {
	persisted(): Promise<boolean>;
	persist(): Promise<boolean>;
	estimate(): Promise<StorageEstimate>;
	getDirectory(): Promise<FileSystemDirectoryHandle>;
}

export interface StorageManagerConstructor extends Function {
	readonly prototype: StorageManager;
}

export interface StorageBucketManager {
	open(name: string, options?: StorageBucketOptions): Promise<StorageBucket>;
	keys(): Promise<Iterable<string>>;
	delete(name: string): Promise<void>;
}

export interface StorageBucketManagerConstructor extends Function {
	readonly prototype: StorageBucketManager;
}

export interface StorageBucket {
	readonly name: string;
	persist(): Promise<boolean>;
	persisted(): Promise<boolean>;
	estimate(): Promise<StorageEstimate>;
	setExpires(expires: number): Promise<void>;
	expires(): Promise<number | null>;
	readonly indexedDB: IDBFactory;
	readonly caches: CacheStorage;
	getDirectory(): Promise<FileSystemDirectoryHandle>;
}

export interface StorageBucketConstructor extends Function {
	readonly prototype: StorageBucket;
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

