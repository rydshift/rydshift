// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { GPUBindGroupLayout, GPUBuffer, GPUExternalTexture, GPUSampler, GPUTexture, GPUTextureView } from "./part-001.ts";
import type { ScreenDetailed } from "./part-007.ts";
import type { FontFace } from "./part-009.ts";
import type { CSSNumericValue } from "./part-013.ts";
import type { FormData } from "./part-014.ts";
import type { EventTarget, InputDeviceCapabilities } from "./part-021.ts";
import type { Client, ServiceWorker } from "./part-025.ts";
import type { Request } from "./part-027.ts";
import type { CustomElementRegistry, DataTransfer } from "./part-032.ts";
import type { Window } from "./part-033.ts";
import type { MessagePort } from "./part-034.ts";
import type { URL } from "./part-038.ts";
import type { ChannelCountMode, ChannelInterpretation } from "./part-041.ts";
import type { CookieListItem } from "./part-042.ts";
import type { GPUBlendFactor, GPUBlendOperation, GPUBufferBinding, GPUBufferBindingLayout, GPUExternalTextureBindingLayout, GPUSamplerBindingLayout } from "./part-044.ts";
import type { GPUStorageTextureBindingLayout, GPUTextureBindingLayout } from "./part-045.ts";
import type { PlaybackDirection } from "./part-050.ts";

export interface DragEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	view?: Window | null;
	detail?: number;
	which?: number;
	sourceCapabilities?: InputDeviceCapabilities | null;
	ctrlKey?: boolean;
	shiftKey?: boolean;
	altKey?: boolean;
	metaKey?: boolean;
	modifierAltGraph?: boolean;
	modifierCapsLock?: boolean;
	modifierFn?: boolean;
	modifierFnLock?: boolean;
	modifierHyper?: boolean;
	modifierNumLock?: boolean;
	modifierScrollLock?: boolean;
	modifierSuper?: boolean;
	modifierSymbol?: boolean;
	modifierSymbolLock?: boolean;
	screenX?: number;
	screenY?: number;
	clientX?: number;
	clientY?: number;
	button?: number;
	buttons?: number;
	relatedTarget?: EventTarget | null;
	movementX?: number;
	movementY?: number;
	dataTransfer?: DataTransfer | null;
}

export interface DynamicsCompressorOptions {
	channelCount?: number;
	channelCountMode?: ChannelCountMode;
	channelInterpretation?: ChannelInterpretation;
	attack?: number;
	knee?: number;
	ratio?: number;
	release?: number;
	threshold?: number;
}

export interface EditContextInit {
	text?: string;
	selectionStart?: number;
	selectionEnd?: number;
}

export interface EffectTiming {
	fill?: FillMode;
	iterationStart?: number;
	iterations?: number;
	direction?: PlaybackDirection;
	easing?: string;
	delay?: number;
	endDelay?: number;
	playbackRate?: number;
	duration?: number | CSSNumericValue | string;
}

export type EffectiveConnectionType = "2g" | "3g" | "4g" | "slow-2g";

export interface ElementCreationOptions {
	customElementRegistry?: CustomElementRegistry | null;
	is?: string;
}

export interface ElementDefinitionOptions {
	extends?: string;
}

export interface EncodedAudioChunkInit {
	type: EncodedAudioChunkType;
	timestamp: number;
	duration?: number;
	data: ArrayBufferLike | ArrayBufferView;
	transfer?: Iterable<unknown>;
}

export type EncodedAudioChunkType = "key" | "delta";

export interface EncodedVideoChunkInit {
	type: EncodedVideoChunkType;
	timestamp: number;
	duration?: number;
	data: ArrayBufferLike | ArrayBufferView;
	transfer?: Iterable<unknown>;
}

export type EncodedVideoChunkType = "key" | "delta";

export type EndOfStreamError = "network" | "decode";

export type EndingType = "transparent" | "native";

export interface ErrorEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	message?: string;
	filename?: string | URL;
	lineno?: number;
	colno?: number;
	error?: unknown;
}

export interface EventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
}

export interface EventListenerOptions {
	capture?: boolean;
}

export interface EventSourceInit {
	withCredentials?: boolean;
}

export interface ExtendableCookieChangeEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	changed?: Iterable<CookieListItem>;
	deleted?: Iterable<CookieListItem>;
}

export interface ExtendableEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
}

export interface ExtendableMessageEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	data?: unknown;
	origin?: string | URL;
	lastEventId?: string;
	source?: Client | ServiceWorker | MessagePort | null;
	ports?: Iterable<MessagePort>;
}

export interface FederatedCredentialInit {
	id: string | URL;
	name?: string | URL;
	iconURL?: string | URL;
	origin: string | URL;
	provider: string | URL;
	protocol?: string;
}

export interface FederatedCredentialRequestOptions {
	providers?: Iterable<string | URL>;
	protocols?: Iterable<string>;
}

export interface FenceEvent {
	eventType?: string;
	eventData?: string;
	destination?: Iterable<FenceReportingDestination>;
	crossOriginExposed?: boolean;
	once?: boolean;
	destinationURL?: string | URL;
}

export type FenceReportingDestination = "buyer" | "seller" | "component-seller" | "direct-seller" | "shared-storage-select-url";

export interface FetchEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	request: Request;
	clientId?: string;
	resultingClientId?: string;
	replacesClientId?: string;
}

export interface FilePickerAcceptType {
	description?: string | URL;
	accept?: Record<string, string | URL | Iterable<string | URL>>;
}

export interface FilePropertyBag {
	type?: string;
	endings?: EndingType;
	lastModified?: number;
}

export interface FileSystemCreateWritableOptions {
	keepExistingData?: boolean;
}

export interface FileSystemFlags {
	create?: boolean;
	exclusive?: boolean;
}

export interface FileSystemGetDirectoryOptions {
	create?: boolean;
}

export interface FileSystemGetFileOptions {
	create?: boolean;
}

export type FileSystemHandleKind = "file" | "directory";

export interface FileSystemHandlePermissionDescriptor {
	mode?: FileSystemPermissionMode;
}

export type FileSystemPermissionMode = "read" | "readwrite";

export interface FileSystemReadWriteOptions {
	at?: number;
}

export interface FileSystemRemoveOptions {
	recursive?: boolean;
}

export type FillLightMode = "auto" | "off" | "flash";

export type FillMode = "none" | "forwards" | "backwards" | "both" | "auto";

export interface FlacEncoderConfig {
	blockSize?: number;
	compressLevel?: number;
}

export type FlowControlType = "none" | "hardware";

export interface FocusEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	view?: Window | null;
	detail?: number;
	which?: number;
	sourceCapabilities?: InputDeviceCapabilities | null;
	relatedTarget?: EventTarget | null;
}

export interface FocusOptions {
	preventScroll?: boolean;
	focusVisible?: boolean;
}

export interface FontFaceDescriptors {
	style?: string;
	weight?: string;
	stretch?: string;
	unicodeRange?: string;
	featureSettings?: string;
	variationSettings?: string;
	display?: string;
	ascentOverride?: string;
	descentOverride?: string;
	lineGapOverride?: string;
}

export type FontFaceLoadStatus = "unloaded" | "loading" | "loaded" | "error";

export interface FontFaceSetLoadEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	fontfaces?: Iterable<FontFace>;
}

export type FontFaceSetLoadStatus = "loading" | "loaded";

export interface FormDataEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	formData: FormData;
}

export type FrameType = "auxiliary" | "top-level" | "nested" | "none";

export type FullscreenKeyboardLock = "browser" | "none";

export type FullscreenNavigationUI = "auto" | "show" | "hide";

export interface FullscreenOptions {
	keyboardLock?: FullscreenKeyboardLock;
	navigationUI?: FullscreenNavigationUI;
	screen?: ScreenDetailed;
}

export interface FunctionParameter {
	name: string;
	type: string;
	defaultValue?: string;
}

export type GPUAddressMode = "clamp-to-edge" | "repeat" | "mirror-repeat";

export type GPUAutoLayoutMode = "auto";

export interface GPUBindGroupDescriptor {
	label?: string | URL;
	layout: GPUBindGroupLayout;
	entries: Iterable<GPUBindGroupEntry>;
}

export interface GPUBindGroupEntry {
	binding: number;
	resource: GPUSampler | GPUTexture | GPUTextureView | GPUBuffer | GPUBufferBinding | GPUExternalTexture;
}

export interface GPUBindGroupLayoutDescriptor {
	label?: string | URL;
	entries: Iterable<GPUBindGroupLayoutEntry>;
}

export interface GPUBindGroupLayoutEntry {
	binding: number;
	visibility: number;
	buffer?: GPUBufferBindingLayout;
	sampler?: GPUSamplerBindingLayout;
	texture?: GPUTextureBindingLayout;
	storageTexture?: GPUStorageTextureBindingLayout;
	externalTexture?: GPUExternalTextureBindingLayout;
}

export interface GPUBlendComponent {
	operation?: GPUBlendOperation;
	srcFactor?: GPUBlendFactor;
	dstFactor?: GPUBlendFactor;
}

