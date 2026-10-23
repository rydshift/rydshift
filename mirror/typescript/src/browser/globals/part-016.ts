// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Blob } from "./part-000.ts";
import type { Event, EventTarget, HTMLCollection } from "./part-008.ts";
import type { Document } from "./part-009.ts";
import type { DOMTokenList } from "./part-010.ts";
import type { MediaKeys } from "./part-011.ts";
import type { HTMLElement } from "./part-014.ts";
import type { HTMLFormElement, HTMLTableRowElement, HTMLTableSectionElement } from "./part-017.ts";
import type { ValidityState } from "./part-018.ts";
import type { MediaSource, SourceBuffer, VideoPlaybackQuality } from "./part-023.ts";
import type { MediaStream } from "./part-024.ts";
import type { PictureInPictureWindow } from "./part-025.ts";
import type { RemotePlayback } from "./part-026.ts";
import type { TrustedHTML } from "./part-029.ts";
import type { CanPlayTypeResult } from "./part-041.ts";
import type { TextTrackKind, TextTrackMode } from "./part-053.ts";
import type { TrackEventInit } from "./part-054.ts";

export interface HTMLIFrameElement extends HTMLElement {
	src: string;
	srcdoc: TrustedHTML | string;
	name: string;
	readonly sandbox: DOMTokenList;
	allow: string;
	allowFullscreen?: boolean;
	width: string;
	height: string;
	referrerPolicy: string;
	loading: string;
	readonly contentDocument: Document | null;
	getSVGDocument(): Document | null;
	credentialless?: boolean;
	csp?: string;
	align: string;
	scrolling: string;
	frameBorder: string;
	longDesc: string;
	marginHeight: string;
	marginWidth: string;
	privateToken?: string;
}

export interface HTMLIFrameElementConstructor extends Function {
	readonly prototype: HTMLIFrameElement;
}

export interface HTMLEmbedElement extends HTMLElement {
	src: string;
	type: string;
	width: string;
	height: string;
	getSVGDocument(): Document | null;
	align?: string;
	name: string;
}

export interface HTMLEmbedElementConstructor extends Function {
	readonly prototype: HTMLEmbedElement;
}

export interface HTMLObjectElement extends HTMLElement {
	data: string;
	type: string;
	name: string;
	readonly form: HTMLFormElement | null;
	width: string;
	height: string;
	readonly contentDocument: Document | null;
	getSVGDocument(): Document | null;
	readonly willValidate: boolean;
	readonly validity: ValidityState;
	readonly validationMessage: string;
	checkValidity(): boolean;
	reportValidity(): boolean;
	setCustomValidity(error: string): void;
	align: string;
	archive: string;
	code: string;
	declare: boolean;
	hspace: number;
	standby: string;
	vspace: number;
	codeBase: string;
	codeType: string;
	useMap: string;
	border: string;
}

export interface HTMLObjectElementConstructor extends Function {
	readonly prototype: HTMLObjectElement;
}

export interface HTMLVideoElement extends HTMLMediaElement {
	width: number;
	height: number;
	readonly videoWidth: number;
	readonly videoHeight: number;
	poster: string;
	playsInline?: boolean;
	getVideoPlaybackQuality(): VideoPlaybackQuality;
	requestPictureInPicture?(): Promise<PictureInPictureWindow>;
	onenterpictureinpicture?: unknown;
	onleavepictureinpicture?: unknown;
	disablePictureInPicture?: boolean;
	requestVideoFrameCallback?(callback: Function): number;
	cancelVideoFrameCallback?(handle: number): void;
}

export interface HTMLVideoElementConstructor extends Function {
	readonly prototype: HTMLVideoElement;
}

export interface HTMLAudioElement extends HTMLMediaElement {

}

export interface HTMLAudioElementConstructor extends Function {
	readonly prototype: HTMLAudioElement;
}

export interface HTMLTrackElement extends HTMLElement {
	kind: string;
	src: string;
	srclang: string;
	label: string;
	default: boolean;
	readonly readyState: number;
	readonly track: TextTrack;
}

export interface HTMLTrackElementConstructor extends Function {
	readonly prototype: HTMLTrackElement;
}

export interface HTMLMediaElement extends HTMLElement {
	readonly error: MediaError | null;
	src: string;
	srcObject?: MediaStream | MediaSource | Blob | null;
	readonly currentSrc: string;
	crossOrigin: string | null;
	readonly networkState: number;
	preload: string;
	readonly buffered: TimeRanges;
	load(): void;
	canPlayType(type: string): CanPlayTypeResult;
	readonly readyState: number;
	readonly seeking: boolean;
	currentTime: number;
	fastSeek?(time: number): void;
	readonly duration: number;
	getStartDate?(): unknown;
	readonly paused: boolean;
	defaultPlaybackRate: number;
	playbackRate: number;
	preservesPitch: boolean;
	readonly played: TimeRanges;
	readonly seekable: TimeRanges;
	readonly ended: boolean;
	autoplay: boolean;
	loop: boolean;
	play(): Promise<void>;
	pause(): void;
	controls: boolean;
	volume?: number;
	muted: boolean;
	defaultMuted: boolean;
	loading?: string;
	readonly audioTracks?: AudioTrackList;
	readonly videoTracks?: VideoTrackList;
	readonly textTracks: TextTrackList;
	addTextTrack(kind: TextTrackKind, label?: string, language?: string): TextTrack;
	readonly sinkId?: string;
	setSinkId?(sinkId: string): Promise<void>;
	readonly mediaKeys: MediaKeys | null;
	onencrypted: unknown;
	onwaitingforkey?: unknown;
	setMediaKeys(mediaKeys: MediaKeys | null): Promise<void>;
	captureStream?(): MediaStream;
	readonly remote?: RemotePlayback;
	disableRemotePlayback?: boolean;
}

export interface HTMLMediaElementConstructor extends Function {
	readonly prototype: HTMLMediaElement;
}

export interface MediaError {
	readonly code: number;
	readonly message: string;
}

export interface MediaErrorConstructor extends Function {
	readonly prototype: MediaError;
}

export interface AudioTrackList extends EventTarget {
	readonly length: number;
	getTrackById(id: string): unknown;
	onchange: unknown;
	onaddtrack: unknown;
	onremovetrack: unknown;
}

export interface AudioTrackListConstructor extends Function {
	readonly prototype: AudioTrackList;
}

export interface AudioTrack {
	readonly id: string;
	readonly kind: string;
	readonly label: string;
	readonly language: string;
	enabled: boolean;
	readonly sourceBuffer?: SourceBuffer | null;
}

export interface AudioTrackConstructor extends Function {
	readonly prototype: AudioTrack;
}

export interface VideoTrackList extends EventTarget {
	readonly length: number;
	getTrackById(id: string): VideoTrack | null;
	readonly selectedIndex: number;
	onchange: unknown;
	onaddtrack: unknown;
	onremovetrack: unknown;
}

export interface VideoTrackListConstructor extends Function {
	readonly prototype: VideoTrackList;
}

export interface VideoTrack {
	readonly id: string;
	readonly kind: string;
	readonly label: string;
	readonly language: string;
	selected: boolean;
	readonly sourceBuffer?: EventTarget | null;
}

export interface VideoTrackConstructor extends Function {
	readonly prototype: VideoTrack;
}

export interface TextTrackList extends EventTarget {
	readonly length: number;
	getTrackById(id: string): TextTrack | null;
	onchange: unknown;
	onaddtrack: unknown;
	onremovetrack: unknown;
}

export interface TextTrackListConstructor extends Function {
	readonly prototype: TextTrackList;
}

export interface TextTrack extends EventTarget {
	readonly kind: TextTrackKind;
	readonly label: string;
	readonly language: string;
	readonly id: string;
	readonly inBandMetadataTrackDispatchType?: string;
	mode: TextTrackMode;
	readonly cues: TextTrackCueList | null;
	readonly activeCues: TextTrackCueList | null;
	addCue(cue: TextTrackCue): void;
	removeCue(cue: TextTrackCue): void;
	oncuechange: unknown;
	readonly sourceBuffer?: SourceBuffer | null;
}

export interface TextTrackConstructor extends Function {
	readonly prototype: TextTrack;
}

export interface TextTrackCueList {
	readonly length: number;
	getCueById(id: string): TextTrackCue | null;
}

export interface TextTrackCueListConstructor extends Function {
	readonly prototype: TextTrackCueList;
}

export interface TextTrackCue extends EventTarget {
	readonly track: TextTrack | null;
	id: string;
	startTime: number;
	endTime: number;
	pauseOnExit: boolean;
	onenter: unknown;
	onexit: unknown;
}

export interface TextTrackCueConstructor extends Function {
	readonly prototype: TextTrackCue;
}

export interface TimeRanges {
	readonly length: number;
	start(index: number): number;
	end(index: number): number;
}

export interface TimeRangesConstructor extends Function {
	readonly prototype: TimeRanges;
}

export interface TrackEvent extends Event {
	readonly track: VideoTrack | AudioTrack | TextTrack | null;
}

export interface TrackEventConstructor extends Function {
	new (type: string, eventInitDict?: TrackEventInit): TrackEvent;
	readonly prototype: TrackEvent;
}

export interface HTMLMapElement extends HTMLElement {
	name: string;
	readonly areas: HTMLCollection;
}

export interface HTMLMapElementConstructor extends Function {
	readonly prototype: HTMLMapElement;
}

export interface HTMLAreaElement extends HTMLElement {
	alt: string;
	coords: string;
	shape: string;
	download: string;
	ping?: string;
	rel: string;
	readonly relList: DOMTokenList;
	referrerPolicy: string;
	noHref: boolean;
	readonly origin: string;
	protocol: string;
	username: string;
	password: string;
	host: string;
	hostname: string;
	port: string;
	pathname: string;
	search: string;
	hash: string;
	hreflang?: string;
	type?: string;
	href: string;
	target: string;
}

export interface HTMLAreaElementConstructor extends Function {
	readonly prototype: HTMLAreaElement;
}

export interface HTMLTableElement extends HTMLElement {
	caption: HTMLTableCaptionElement | null;
	createCaption(): HTMLTableCaptionElement;
	deleteCaption(): void;
	tHead: HTMLTableSectionElement | null;
	createTHead(): HTMLTableSectionElement;
	deleteTHead(): void;
	tFoot: HTMLTableSectionElement | null;
	createTFoot(): HTMLTableSectionElement;
	deleteTFoot(): void;
	readonly tBodies: HTMLCollection;
	createTBody(): HTMLTableSectionElement;
	readonly rows: HTMLCollection;
	insertRow(index?: number): HTMLTableRowElement;
	deleteRow(index: number): void;
	align: string;
	border: string;
	frame: string;
	rules: string;
	summary: string;
	width: string;
	bgColor: string;
	cellPadding: string;
	cellSpacing: string;
}

export interface HTMLTableElementConstructor extends Function {
	readonly prototype: HTMLTableElement;
}

export interface HTMLTableCaptionElement extends HTMLElement {
	align: string;
}

export interface HTMLTableCaptionElementConstructor extends Function {
	readonly prototype: HTMLTableCaptionElement;
}

