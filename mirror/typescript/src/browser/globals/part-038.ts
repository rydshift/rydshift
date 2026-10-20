// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { FileSystemHandle } from "./part-001.ts";
import type { CSSRule, CSSStyleDeclaration } from "./part-008.ts";
import type { MediaSource } from "./part-012.ts";
import type { Blob } from "./part-016.ts";
import type { Event, EventTarget, Node } from "./part-021.ts";
import type { DOMRect } from "./part-024.ts";
import type { GamepadPose } from "./part-025.ts";
import type { URLSearchParams } from "./part-039.ts";
import type { GamepadEffectParameters, GamepadEventInit, GamepadHand, GamepadHapticEffectType, GamepadHapticsResult, GamepadMappingType } from "./part-045.ts";
import type { JsonWebKey, KeyFormat, KeyType, KeyUsage } from "./part-046.ts";
import type { MediaImage, MediaMetadataInit, MediaPositionState, MediaSessionAction, MediaSessionPlaybackState } from "./part-047.ts";

export interface CaretPosition {
	readonly offsetNode: Node;
	readonly offset: number;
	getClientRect?(): DOMRect | null;
}

export interface CaretPositionConstructor extends Function {
	readonly prototype: CaretPosition;
}

export interface VisualViewport extends EventTarget {
	readonly offsetLeft: number;
	readonly offsetTop: number;
	readonly pageLeft: number;
	readonly pageTop: number;
	readonly width: number;
	readonly height: number;
	readonly scale: number;
	onresize: unknown;
	onscroll: unknown;
	onscrollend?: unknown;
}

export interface VisualViewportConstructor extends Function {
	readonly prototype: VisualViewport;
}

export interface PermissionsPolicy {
	allowsFeature(feature: string, origin?: string): boolean;
	features(): Iterable<string>;
	allowedFeatures(): Iterable<string>;
	getAllowlistForFeature(feature: string): Iterable<string>;
}

export interface PermissionsPolicyConstructor extends Function {
	readonly prototype: PermissionsPolicy;
}

export interface Crypto {
	readonly subtle: SubtleCrypto;
	getRandomValues(array: ArrayBufferView): ArrayBufferView;
	randomUUID(): string;
}

export interface CryptoConstructor extends Function {
	readonly prototype: Crypto;
}

export interface CryptoKey {
	readonly type: KeyType;
	readonly extractable: boolean;
	readonly algorithm: unknown;
	readonly usages: unknown;
}

export interface CryptoKeyConstructor extends Function {
	readonly prototype: CryptoKey;
}

export interface SubtleCrypto {
	encrypt(algorithm: unknown | string, key: CryptoKey, data: ArrayBuffer | ArrayBufferView): Promise<ArrayBuffer>;
	decrypt(algorithm: unknown | string, key: CryptoKey, data: ArrayBuffer | ArrayBufferView): Promise<ArrayBuffer>;
	sign(algorithm: unknown | string, key: CryptoKey, data: ArrayBuffer | ArrayBufferView): Promise<ArrayBuffer>;
	verify(algorithm: unknown | string, key: CryptoKey, signature: ArrayBuffer | ArrayBufferView, data: ArrayBuffer | ArrayBufferView): Promise<boolean>;
	digest(algorithm: unknown | string, data: ArrayBuffer | ArrayBufferView): Promise<ArrayBuffer>;
	generateKey(algorithm: unknown | string, extractable: boolean, keyUsages: Iterable<KeyUsage>): Promise<unknown>;
	deriveKey(algorithm: unknown | string, baseKey: CryptoKey, derivedKeyType: unknown | string, extractable: boolean, keyUsages: Iterable<KeyUsage>): Promise<CryptoKey>;
	deriveBits(algorithm: unknown | string, baseKey: CryptoKey, length?: number | null): Promise<ArrayBuffer>;
	importKey(format: KeyFormat, keyData: ArrayBuffer | ArrayBufferView | JsonWebKey, algorithm: unknown | string, extractable: boolean, keyUsages: Iterable<KeyUsage>): Promise<CryptoKey>;
	exportKey(format: KeyFormat, key: CryptoKey): Promise<unknown>;
	wrapKey(format: KeyFormat, key: CryptoKey, wrappingKey: CryptoKey, wrapAlgorithm: unknown | string): Promise<ArrayBuffer>;
	unwrapKey(format: KeyFormat, wrappedKey: ArrayBuffer | ArrayBufferView, unwrappingKey: CryptoKey, unwrapAlgorithm: unknown | string, unwrappedKeyAlgorithm: unknown | string, extractable: boolean, keyUsages: Iterable<KeyUsage>): Promise<CryptoKey>;
}

export interface SubtleCryptoConstructor extends Function {
	readonly prototype: SubtleCrypto;
}

export interface MediaSession {
	metadata: MediaMetadata | null;
	playbackState: MediaSessionPlaybackState;
	setActionHandler(action: MediaSessionAction, handler: Function | null): void;
	setPositionState?(state?: MediaPositionState): void;
	setMicrophoneActive?(active: boolean): Promise<void>;
	setCameraActive?(active: boolean): Promise<void>;
	setScreenshareActive?(active: boolean): Promise<void>;
}

export interface MediaSessionConstructor extends Function {
	readonly prototype: MediaSession;
}

export interface MediaMetadata {
	title: string;
	artist: string;
	album: string;
	artwork: Iterable<unknown>;
	readonly chapterInfo?: Iterable<ChapterInformation>;
}

export interface MediaMetadataConstructor extends Function {
	new (init?: MediaMetadataInit): MediaMetadata;
	readonly prototype: MediaMetadata;
}

export interface ChapterInformation {
	readonly title: string;
	readonly startTime: number;
	readonly artwork: Iterable<MediaImage>;
}

export interface ChapterInformationConstructor extends Function {
	readonly prototype: ChapterInformation;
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

export interface LaunchParams {
	readonly targetURL?: string | null;
	readonly files: Iterable<FileSystemHandle>;
}

export interface LaunchParamsConstructor extends Function {
	readonly prototype: LaunchParams;
}

export interface LaunchQueue {
	setConsumer(consumer: Function): void;
}

export interface LaunchQueueConstructor extends Function {
	readonly prototype: LaunchQueue;
}

export interface EXT_texture_norm16 {

}

export interface EXT_texture_norm16Constructor extends Function {
	readonly prototype: EXT_texture_norm16;
}

export interface CSSFontFeatureValuesRule extends CSSRule {
	fontFamily: string;
	readonly annotation?: CSSFontFeatureValuesMap;
	readonly ornaments?: CSSFontFeatureValuesMap;
	readonly stylistic?: CSSFontFeatureValuesMap;
	readonly swash?: CSSFontFeatureValuesMap;
	readonly characterVariant?: CSSFontFeatureValuesMap;
	readonly styleset?: CSSFontFeatureValuesMap;
}

export interface CSSFontFeatureValuesRuleConstructor extends Function {
	readonly prototype: CSSFontFeatureValuesRule;
}

export interface CSSFontFeatureValuesMap {
	readonly size: number;
	get(key: string): Iterable<number> | undefined;
	has(key: string): boolean;
	entries(): IterableIterator<[string, Iterable<number>]>;
	keys(): IterableIterator<string>;
	values(): IterableIterator<Iterable<number>>;
	set(key: string, value: Iterable<number>): CSSFontFeatureValuesMap;
	set(featureValueName: string, values: number | Iterable<number>): void;
	delete(key: string): boolean;
	clear(): void;
}

export interface CSSFontFeatureValuesMapConstructor extends Function {
	readonly prototype: CSSFontFeatureValuesMap;
}

export interface CSSFontPaletteValuesRule extends CSSRule {
	readonly name: string;
	readonly fontFamily: string;
	readonly basePalette: string;
	readonly overrideColors: string;
}

export interface CSSFontPaletteValuesRuleConstructor extends Function {
	readonly prototype: CSSFontPaletteValuesRule;
}

export interface Gamepad {
	readonly id: string;
	readonly index: number;
	readonly connected: boolean;
	readonly timestamp: number;
	readonly mapping: GamepadMappingType;
	readonly axes: Iterable<number>;
	readonly buttons: Iterable<GamepadButton>;
	readonly vibrationActuator?: GamepadHapticActuator;
	readonly hand?: GamepadHand;
	readonly hapticActuators?: Iterable<GamepadHapticActuator>;
	readonly pose?: GamepadPose | null;
}

export interface GamepadConstructor extends Function {
	readonly prototype: Gamepad;
}

export interface GamepadButton {
	readonly pressed: boolean;
	readonly touched?: boolean;
	readonly value: number;
}

export interface GamepadButtonConstructor extends Function {
	readonly prototype: GamepadButton;
}

export interface GamepadHapticActuator {
	readonly effects?: Iterable<GamepadHapticEffectType>;
	playEffect?(type: GamepadHapticEffectType, params?: GamepadEffectParameters): Promise<GamepadHapticsResult>;
	reset?(): Promise<GamepadHapticsResult>;
	pulse?(value: number, duration: number): Promise<boolean>;
}

export interface GamepadHapticActuatorConstructor extends Function {
	readonly prototype: GamepadHapticActuator;
}

export interface GamepadEvent extends Event {
	readonly gamepad: Gamepad;
}

export interface GamepadEventConstructor extends Function {
	new (type: string, eventInitDict?: GamepadEventInit): GamepadEvent;
	readonly prototype: GamepadEvent;
}

export interface CSSPositionTryRule extends CSSRule {
	readonly name: string;
	readonly style: CSSPositionTryDescriptors;
}

export interface CSSPositionTryRuleConstructor extends Function {
	readonly prototype: CSSPositionTryRule;
}

export interface CSSPositionTryDescriptors extends CSSStyleDeclaration {
	margin: string;
	marginTop: string;
	marginRight: string;
	marginBottom: string;
	marginLeft: string;
	marginBlock: string;
	marginBlockStart: string;
	marginBlockEnd: string;
	marginInline: string;
	marginInlineStart: string;
	marginInlineEnd: string;
	"margin-top": string;
	"margin-right": string;
	"margin-bottom": string;
	"margin-left": string;
	"margin-block": string;
	"margin-block-start": string;
	"margin-block-end": string;
	"margin-inline": string;
	"margin-inline-start": string;
	"margin-inline-end": string;
	inset: string;
	insetBlock: string;
	insetBlockStart: string;
	insetBlockEnd: string;
	insetInline: string;
	insetInlineStart: string;
	insetInlineEnd: string;
	top: string;
	left: string;
	right: string;
	bottom: string;
	"inset-block": string;
	"inset-block-start": string;
	"inset-block-end": string;
	"inset-inline": string;
	"inset-inline-start": string;
	"inset-inline-end": string;
	width: string;
	minWidth: string;
	maxWidth: string;
	height: string;
	minHeight: string;
	maxHeight: string;
	blockSize: string;
	minBlockSize: string;
	maxBlockSize: string;
	inlineSize: string;
	minInlineSize: string;
	maxInlineSize: string;
	"min-width": string;
	"max-width": string;
	"min-height": string;
	"max-height": string;
	"block-size": string;
	"min-block-size": string;
	"max-block-size": string;
	"inline-size": string;
	"min-inline-size": string;
	"max-inline-size": string;
	placeSelf: string;
	alignSelf: string;
	justifySelf: string;
	"place-self": string;
	"align-self": string;
	"justify-self": string;
	positionAnchor: string;
	"position-anchor": string;
	positionArea?: string;
	"position-area"?: string;
}

export interface CSSPositionTryDescriptorsConstructor extends Function {
	readonly prototype: CSSPositionTryDescriptors;
}

export interface WEBGL_compressed_texture_etc {

}

export interface WEBGL_compressed_texture_etcConstructor extends Function {
	readonly prototype: WEBGL_compressed_texture_etc;
}

export interface URL {
	href: string;
	readonly origin: string;
	protocol: string;
	username: string;
	password: string;
	host: string;
	hostname: string;
	port: string;
	pathname: string;
	search: string;
	readonly searchParams: URLSearchParams;
	hash: string;
	toJSON(): string;
}

export interface URLConstructor extends Function {
	new (url: string | URL, base?: string | URL): URL;
	readonly prototype: URL;
	parse?(url: string | URL, base?: string | URL): URL | null;
	canParse(url: string | URL, base?: string | URL): boolean;
	createObjectURL(obj: Blob | MediaSource): string;
	revokeObjectURL(url: string): void;
}

