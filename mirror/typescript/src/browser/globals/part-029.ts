// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { PictureInPictureWindow } from "./part-004.ts";
import type { TrustedHTML } from "./part-005.ts";
import type { MediaSource, RemotePlayback, SourceBuffer } from "./part-012.ts";
import type { Blob } from "./part-016.ts";
import type { EventTarget } from "./part-021.ts";
import type { Document } from "./part-022.ts";
import type { DOMTokenList } from "./part-023.ts";
import type { MediaKeys } from "./part-025.ts";
import type { HTMLElement } from "./part-028.ts";
import type { HTMLFormElement, TextTrack, TimeRanges } from "./part-030.ts";
import type { ValidityState } from "./part-031.ts";
import type { VideoPlaybackQuality } from "./part-038.ts";
import type { MediaStream } from "./part-039.ts";
import type { CanPlayTypeResult } from "./part-041.ts";
import type { TextTrackKind } from "./part-053.ts";

export interface HTMLAnchorElement extends HTMLElement {
	download: string;
	ping?: string;
	rel: string;
	readonly relList: DOMTokenList;
	text: string;
	referrerPolicy: string;
	attributionSourceId?: number;
	coords: string;
	charset: string;
	name: string;
	rev: string;
	shape: string;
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
	hreflang: string;
	type: string;
	href: string;
	target: string;
}

export interface HTMLAnchorElementConstructor extends Function {
	readonly prototype: HTMLAnchorElement;
}

export interface HTMLDataElement extends HTMLElement {
	value: string;
}

export interface HTMLDataElementConstructor extends Function {
	readonly prototype: HTMLDataElement;
}

export interface HTMLTimeElement extends HTMLElement {
	dateTime: string;
}

export interface HTMLTimeElementConstructor extends Function {
	readonly prototype: HTMLTimeElement;
}

export interface HTMLSpanElement extends HTMLElement {

}

export interface HTMLSpanElementConstructor extends Function {
	readonly prototype: HTMLSpanElement;
}

export interface HTMLBRElement extends HTMLElement {
	clear: string;
}

export interface HTMLBRElementConstructor extends Function {
	readonly prototype: HTMLBRElement;
}

export interface HTMLModElement extends HTMLElement {
	cite: string;
	dateTime: string;
}

export interface HTMLModElementConstructor extends Function {
	readonly prototype: HTMLModElement;
}

export interface HTMLPictureElement extends HTMLElement {

}

export interface HTMLPictureElementConstructor extends Function {
	readonly prototype: HTMLPictureElement;
}

export interface HTMLSourceElement extends HTMLElement {
	src: string;
	type: string;
	srcset: string;
	sizes: string;
	media: string;
	width: number;
	height: number;
}

export interface HTMLSourceElementConstructor extends Function {
	readonly prototype: HTMLSourceElement;
}

export interface HTMLImageElement extends HTMLElement {
	alt: string;
	src: string;
	srcset: string;
	sizes: string;
	crossOrigin: string | null;
	useMap: string;
	isMap: boolean;
	width: number;
	height: number;
	readonly naturalWidth: number;
	readonly naturalHeight: number;
	readonly complete: boolean;
	readonly currentSrc: string;
	referrerPolicy: string;
	decoding: string;
	loading: string;
	fetchPriority?: string;
	decode(): Promise<void>;
	name?: string;
	lowsrc?: string;
	align?: string;
	hspace?: number;
	vspace?: number;
	longDesc?: string;
	border?: string;
	readonly x: number;
	readonly y: number;
}

export interface HTMLImageElementConstructor extends Function {
	readonly prototype: HTMLImageElement;
}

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
	csp?: string;
	credentialless?: boolean;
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
	requestPictureInPicture?(): Promise<PictureInPictureWindow>;
	onenterpictureinpicture?: unknown;
	onleavepictureinpicture?: unknown;
	disablePictureInPicture?: boolean;
	requestVideoFrameCallback?(callback: Function): number;
	cancelVideoFrameCallback?(handle: number): void;
	getVideoPlaybackQuality(): VideoPlaybackQuality;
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
	readonly remote?: RemotePlayback;
	disableRemotePlayback?: boolean;
	readonly mediaKeys: MediaKeys | null;
	onencrypted: unknown;
	onwaitingforkey?: unknown;
	setMediaKeys(mediaKeys: MediaKeys | null): Promise<void>;
	captureStream?(): MediaStream;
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

