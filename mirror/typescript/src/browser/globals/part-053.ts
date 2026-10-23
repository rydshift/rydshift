// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { File } from "./part-000.ts";
import type { CSSNumericValue } from "./part-006.ts";
import type { AbortSignal, Node } from "./part-008.ts";
import type { Element } from "./part-010.ts";
import type { TextFormat } from "./part-011.ts";
import type { HTMLElement } from "./part-014.ts";
import type { CustomElementRegistry } from "./part-019.ts";
import type { Sanitizer } from "./part-021.ts";
import type { Storage } from "./part-022.ts";
import type { TaskSignal } from "./part-027.ts";
import type { SpeechRecognitionResultList, SpeechSynthesisUtterance } from "./part-028.ts";
import type { URL } from "./part-029.ts";
import type { ChannelCountMode, ChannelInterpretation } from "./part-041.ts";
import type { PerformancePreference } from "./part-050.ts";
import type { RequestCredentials, SameSiteCookiesType, SanitizerConfig, SanitizerPresets } from "./part-052.ts";
import type { UnderlineStyle, UnderlineThickness } from "./part-054.ts";
import type { WorkerType } from "./part-055.ts";

export interface SerialOutputSignals {
	dataTerminalReady?: boolean;
	requestToSend?: boolean;
	break?: boolean;
}

export interface SerialPortFilter {
	usbVendorId?: number;
	usbProductId?: number;
	bluetoothServiceClassId?: string | number;
}

export interface SerialPortInfo {
	usbVendorId?: number;
	usbProductId?: number;
	bluetoothServiceClassId?: string | number;
}

export interface SerialPortRequestOptions {
	filters?: Iterable<SerialPortFilter>;
	allowedBluetoothServiceClassIds?: Iterable<string | number>;
}

export type ServiceWorkerState = "parsed" | "installing" | "installed" | "activating" | "activated" | "redundant";

export type ServiceWorkerUpdateViaCache = "imports" | "all" | "none";

export interface SetHTMLOptions {
	sanitizer?: Sanitizer | SanitizerConfig | SanitizerPresets;
}

export interface SetHTMLUnsafeOptions {
	sanitizer?: Sanitizer | SanitizerConfig | SanitizerPresets;
	runScripts?: boolean;
}

export interface ShadowRootInit {
	mode: ShadowRootMode;
	delegatesFocus?: boolean;
	serializable?: boolean;
	slotAssignment?: SlotAssignmentMode;
	clonable?: boolean;
	customElementRegistry?: CustomElementRegistry | null;
}

export type ShadowRootMode = "open" | "closed";

export interface ShareData {
	files?: Iterable<File>;
	title?: string | URL;
	text?: string | URL;
	url?: string | URL;
}

export interface SharedWorkerOptions {
	name?: string;
	type?: WorkerType;
	credentials?: RequestCredentials;
	extendedLifetime?: boolean;
	sameSiteCookies?: SameSiteCookiesType;
}

export interface ShowPopoverOptions {
	source?: HTMLElement;
}

export type SlotAssignmentMode = "manual" | "named";

export type SpeechRecognitionErrorCode = "no-speech" | "aborted" | "audio-capture" | "network" | "not-allowed" | "service-not-allowed" | "language-not-supported" | "phrases-not-supported";

export interface SpeechRecognitionErrorEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	error: SpeechRecognitionErrorCode;
	message?: string;
}

export interface SpeechRecognitionEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	resultIndex?: number;
	results: SpeechRecognitionResultList;
}

export interface SpeechRecognitionOptions {
	langs: Iterable<string>;
	processLocally?: boolean;
	quality?: SpeechRecognitionQuality;
}

export type SpeechRecognitionQuality = "command" | "dictation" | "conversation";

export type SpeechSynthesisErrorCode = "canceled" | "interrupted" | "audio-busy" | "audio-hardware" | "network" | "synthesis-unavailable" | "synthesis-failed" | "language-unavailable" | "voice-unavailable" | "text-too-long" | "invalid-argument" | "not-allowed";

export interface SpeechSynthesisErrorEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	utterance: SpeechSynthesisUtterance;
	charIndex?: number;
	charLength?: number;
	elapsedTime?: number;
	name?: string;
	error: SpeechSynthesisErrorCode;
}

export interface SpeechSynthesisEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	utterance: SpeechSynthesisUtterance;
	charIndex?: number;
	charLength?: number;
	elapsedTime?: number;
	name?: string;
}

export interface StartViewTransitionOptions {
	update?: Function | null;
	types?: Iterable<string> | null;
}

export interface StaticRangeInit {
	startContainer: Node;
	startOffset: number;
	endContainer: Node;
	endOffset: number;
}

export interface StereoPannerOptions {
	channelCount?: number;
	channelCountMode?: ChannelCountMode;
	channelInterpretation?: ChannelInterpretation;
	pan?: number;
}

export interface StorageBucketOptions {
	persisted?: boolean;
	quota?: number;
	expires?: number;
}

export interface StorageEstimate {
	usage?: number;
	quota?: number;
}

export interface StorageEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	key?: string | null;
	oldValue?: string | null;
	newValue?: string | null;
	url?: string | URL;
	storageArea?: Storage | null;
}

export interface StreamPipeOptions {
	preventClose?: boolean;
	preventAbort?: boolean;
	preventCancel?: boolean;
	signal?: AbortSignal;
}

export interface StructuredSerializeOptions {
	transfer?: Iterable<unknown>;
}

export interface SubmitEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	submitter?: HTMLElement | null;
}

export interface SubscribeOptions {
	signal?: AbortSignal;
}

export interface SubscriptionObserver {
	next?: Function;
	error?: Function;
	complete?: Function;
}

export interface SummarizerCreateCoreOptions {
	type?: SummarizerType;
	format?: SummarizerFormat;
	length?: SummarizerLength;
	preference?: PerformancePreference;
	expectedInputLanguages?: Iterable<string>;
	expectedContextLanguages?: Iterable<string>;
	outputLanguage?: string;
}

export interface SummarizerCreateOptions {
	type?: SummarizerType;
	format?: SummarizerFormat;
	length?: SummarizerLength;
	preference?: PerformancePreference;
	expectedInputLanguages?: Iterable<string>;
	expectedContextLanguages?: Iterable<string>;
	outputLanguage?: string;
	signal?: AbortSignal;
	monitor?: Function;
	sharedContext?: string;
}

export type SummarizerFormat = "plain-text" | "markdown";

export type SummarizerLength = "short" | "medium" | "long";

export interface SummarizerSummarizeOptions {
	signal?: AbortSignal;
	context?: string;
}

export type SummarizerType = "tldr" | "teaser" | "key-points" | "headline";

export type SurfaceSwitchingPreferenceEnum = "include" | "exclude";

export interface SyncEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	tag: string;
	lastChance?: boolean;
}

export type SystemAudioPreferenceEnum = "include" | "exclude";

export interface TaskControllerInit {
	priority?: TaskPriority;
}

export type TaskPriority = "user-blocking" | "user-visible" | "background";

export interface TaskPriorityChangeEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	previousPriority: TaskPriority;
}

export interface TaskSignalAnyInit {
	priority?: TaskPriority | TaskSignal;
}

export interface TextDecodeOptions {
	stream?: boolean;
}

export interface TextDecoderOptions {
	fatal?: boolean;
	ignoreBOM?: boolean;
}

export interface TextEncoderEncodeIntoResult {
	read?: number;
	written?: number;
}

export interface TextFormatInit {
	rangeStart?: number;
	rangeEnd?: number;
	underlineStyle?: UnderlineStyle;
	underlineThickness?: UnderlineThickness;
}

export interface TextFormatUpdateEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	textFormats?: Iterable<TextFormat>;
}

export type TextTrackKind = "subtitles" | "captions" | "descriptions" | "chapters" | "metadata";

export type TextTrackMode = "disabled" | "hidden" | "showing";

export interface TextUpdateEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	updateRangeStart?: number;
	updateRangeEnd?: number;
	text?: string;
	selectionStart?: number;
	selectionEnd?: number;
}

export interface TimelineRangeOffset {
	rangeName?: string | null;
	offset?: CSSNumericValue;
}

export interface ToggleEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	oldState?: string;
	newState?: string;
	source?: Element | null;
}

export interface TogglePopoverOptions {
	source?: HTMLElement;
	force?: boolean;
}

export type TokenVersion = "1";

