// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { ReadableStream, UIEvent } from "./part-003.ts";
import type { CSSConditionRule } from "./part-004.ts";
import type { DOMException } from "./part-005.ts";
import type { Credential } from "./part-018.ts";
import type { Event, EventTarget } from "./part-021.ts";
import type { Window } from "./part-033.ts";
import type { MediaStreamTrack } from "./part-039.ts";
import type { Availability, AvailabilityStatus } from "./part-040.ts";
import type { CSSContainerCondition } from "./part-041.ts";
import type { ContentDescription } from "./part-042.ts";
import type { IdentityCredentialDisconnectOptions } from "./part-045.ts";
import type { IdentityCredentialErrorInit, IdentityProviderConfig, IdentityResolveOptions, IdentityUserInfo, LanguageDetectionResult, LanguageDetectorCreateCoreOptions, LanguageDetectorCreateOptions, LanguageDetectorDetectOptions } from "./part-046.ts";
import type { MouseEventInit } from "./part-048.ts";
import type { PointerEventInit } from "./part-050.ts";
import type { RTCErrorDetailType, RTCErrorEventInit, RTCErrorInit } from "./part-051.ts";
import type { SpeechRecognitionErrorCode, SpeechRecognitionErrorEventInit, SpeechRecognitionEventInit, SpeechRecognitionOptions, SpeechSynthesisErrorCode, SpeechSynthesisErrorEventInit, SpeechSynthesisEventInit } from "./part-053.ts";
import type { TranslatorCreateCoreOptions, TranslatorCreateOptions, TranslatorTranslateOptions } from "./part-054.ts";
import type { WheelEventInit } from "./part-055.ts";

export interface RTCStatsReport {
	readonly size: number;
	get(key: string): unknown;
	has(key: string): boolean;
	entries(): IterableIterator<[string, unknown]>;
	keys(): IterableIterator<string>;
	values(): IterableIterator<unknown>;
}

export interface RTCStatsReportConstructor extends Function {
	readonly prototype: RTCStatsReport;
}

export interface RTCError extends DOMException {
	readonly errorDetail: RTCErrorDetailType;
	readonly sdpLineNumber: number | null;
	readonly sctpCauseCode: number | null;
	readonly receivedAlert: number | null;
	readonly sentAlert: number | null;
	readonly httpRequestStatusCode?: number | null;
}

export interface RTCErrorConstructor extends Function {
	new (init: RTCErrorInit, message?: string): RTCError;
	readonly prototype: RTCError;
}

export interface RTCErrorEvent extends Event {
	readonly error: RTCError;
}

export interface RTCErrorEventConstructor extends Function {
	new (type: string, eventInitDict: RTCErrorEventInit): RTCErrorEvent;
	readonly prototype: RTCErrorEvent;
}

export interface CSSContainerRule extends CSSConditionRule {
	readonly containerName: string;
	readonly containerQuery: string;
	readonly conditions?: Iterable<CSSContainerCondition>;
}

export interface CSSContainerRuleConstructor extends Function {
	readonly prototype: CSSContainerRule;
}

export interface EXT_sRGB {

}

export interface EXT_sRGBConstructor extends Function {
	readonly prototype: EXT_sRGB;
}

export interface PointerEvent extends MouseEvent {
	readonly pointerId: number;
	readonly width: number;
	readonly height: number;
	readonly pressure: number;
	readonly tangentialPressure: number;
	readonly tiltX: number;
	readonly tiltY: number;
	readonly twist: number;
	readonly altitudeAngle?: number;
	readonly azimuthAngle?: number;
	readonly pointerType: string;
	readonly isPrimary: boolean;
	readonly persistentDeviceId?: number;
	getCoalescedEvents?(): Iterable<PointerEvent>;
	getPredictedEvents?(): Iterable<PointerEvent>;
}

export interface PointerEventConstructor extends Function {
	new (type: string, eventInitDict?: PointerEventInit): PointerEvent;
	readonly prototype: PointerEvent;
}

export interface MouseEvent extends UIEvent {
	readonly screenX: number;
	readonly screenY: number;
	readonly clientX: number;
	readonly clientY: number;
	readonly layerX: number;
	readonly layerY: number;
	readonly ctrlKey: boolean;
	readonly shiftKey: boolean;
	readonly altKey: boolean;
	readonly metaKey: boolean;
	readonly button: number;
	readonly buttons: number;
	readonly relatedTarget: EventTarget | null;
	getModifierState(keyArg: string): boolean;
	readonly movementX?: number;
	readonly movementY?: number;
	initMouseEvent?(typeArg: string, bubblesArg?: boolean, cancelableArg?: boolean, viewArg?: Window | null, detailArg?: number, screenXArg?: number, screenYArg?: number, clientXArg?: number, clientYArg?: number, ctrlKeyArg?: boolean, altKeyArg?: boolean, shiftKeyArg?: boolean, metaKeyArg?: boolean, buttonArg?: number, relatedTargetArg?: EventTarget | null): void;
	readonly pageX: number;
	readonly pageY: number;
	readonly x: number;
	readonly y: number;
	readonly offsetX: number;
	readonly offsetY: number;
}

export interface MouseEventConstructor extends Function {
	new (type: string, eventInitDict?: MouseEventInit): MouseEvent;
	readonly prototype: MouseEvent;
}

export interface WheelEvent extends MouseEvent {
	readonly deltaX: number;
	readonly deltaY: number;
	readonly deltaZ: number;
	readonly deltaMode: number;
	readonly momentum?: boolean;
}

export interface WheelEventConstructor extends Function {
	new (type: string, eventInitDict?: WheelEventInit): WheelEvent;
	readonly prototype: WheelEvent;
}

export interface IdentityCredential extends Credential {
	readonly token: unknown;
	readonly isAutoSelected?: boolean;
	readonly configURL?: string;
}

export interface IdentityCredentialConstructor extends Function {
	readonly prototype: IdentityCredential;
	disconnect?(options: IdentityCredentialDisconnectOptions): Promise<void>;
}

export interface IdentityCredentialError extends DOMException {
	readonly error?: string;
	readonly url: string;
}

export interface IdentityCredentialErrorConstructor extends Function {
	new (message?: string, options?: IdentityCredentialErrorInit): IdentityCredentialError;
	readonly prototype: IdentityCredentialError;
}

export interface IdentityProvider {

}

export interface IdentityProviderConstructor extends Function {
	readonly prototype: IdentityProvider;
	close?(): void;
	resolve?(token: unknown, options?: IdentityResolveOptions): Promise<void>;
	getUserInfo(config: IdentityProviderConfig): Promise<Iterable<IdentityUserInfo>>;
}

export interface Translator {
	translate(input: string, options?: TranslatorTranslateOptions): Promise<string>;
	translateStreaming(input: string, options?: TranslatorTranslateOptions): ReadableStream;
	readonly sourceLanguage: string;
	readonly targetLanguage: string;
	measureInputUsage(input: string, options?: TranslatorTranslateOptions): Promise<number>;
	readonly inputQuota: number;
	destroy(): void;
}

export interface TranslatorConstructor extends Function {
	readonly prototype: Translator;
	create(options: TranslatorCreateOptions): Promise<Translator>;
	availability(options: TranslatorCreateCoreOptions): Promise<Availability>;
}

export interface LanguageDetector {
	detect(input: string, options?: LanguageDetectorDetectOptions): Promise<Iterable<LanguageDetectionResult>>;
	readonly expectedInputLanguages: Iterable<string> | null;
	measureInputUsage(input: string, options?: LanguageDetectorDetectOptions): Promise<number>;
	readonly inputQuota: number;
	destroy(): void;
}

export interface LanguageDetectorConstructor extends Function {
	readonly prototype: LanguageDetector;
	create(options?: LanguageDetectorCreateOptions): Promise<LanguageDetector>;
	availability(options?: LanguageDetectorCreateCoreOptions): Promise<Availability>;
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

export interface ContentIndex {
	add(description: ContentDescription): Promise<void>;
	delete(id: string): Promise<void>;
	getAll(): Promise<Iterable<ContentDescription>>;
}

export interface ContentIndexConstructor extends Function {
	readonly prototype: ContentIndex;
}

