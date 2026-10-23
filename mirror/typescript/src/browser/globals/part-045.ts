// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Highlight } from "./part-006.ts";
import type { ShadowRoot } from "./part-009.ts";
import type { AbstractRange } from "./part-010.ts";
import type { Gamepad } from "./part-013.ts";
import type { HIDDevice } from "./part-014.ts";
import type { URL } from "./part-029.ts";
import type { GPUBuffer, GPUError, GPUPipelineLayout, GPUShaderModule, GPUTexture } from "./part-035.ts";
import type { ChannelCountMode, ChannelInterpretation } from "./part-041.ts";
import type { GPUAutoLayoutMode } from "./part-043.ts";
import type { GPUCompareFunction, GPUExtent3DDict, GPUOrigin3DDict } from "./part-044.ts";
import type { MediaTrackConstraintSet } from "./part-048.ts";

export interface GPUShaderModuleCompilationHint {
	entryPoint: string | URL;
	layout?: GPUPipelineLayout | GPUAutoLayoutMode;
}

export interface GPUShaderModuleDescriptor {
	label?: string | URL;
	code: string | URL;
	compilationHints?: Iterable<GPUShaderModuleCompilationHint>;
}

export interface GPUStencilFaceState {
	compare?: GPUCompareFunction;
	failOp?: GPUStencilOperation;
	depthFailOp?: GPUStencilOperation;
	passOp?: GPUStencilOperation;
}

export type GPUStencilOperation = "keep" | "zero" | "replace" | "invert" | "increment-clamp" | "decrement-clamp" | "increment-wrap" | "decrement-wrap";

export type GPUStorageTextureAccess = "write-only" | "read-only" | "read-write";

export interface GPUStorageTextureBindingLayout {
	access?: GPUStorageTextureAccess;
	format: GPUTextureFormat;
	viewDimension?: GPUTextureViewDimension;
}

export type GPUStoreOp = "store" | "discard";

export interface GPUTexelCopyBufferInfo {
	offset?: number;
	bytesPerRow?: number;
	rowsPerImage?: number;
	buffer: GPUBuffer;
}

export interface GPUTexelCopyBufferLayout {
	offset?: number;
	bytesPerRow?: number;
	rowsPerImage?: number;
}

export interface GPUTexelCopyTextureInfo {
	texture: GPUTexture;
	mipLevel?: number;
	origin?: Iterable<number> | GPUOrigin3DDict;
	aspect?: GPUTextureAspect;
}

export type GPUTextureAspect = "all" | "stencil-only" | "depth-only";

export interface GPUTextureBindingLayout {
	sampleType?: GPUTextureSampleType;
	viewDimension?: GPUTextureViewDimension;
	multisampled?: boolean;
}

export interface GPUTextureDescriptor {
	label?: string | URL;
	size: Iterable<number> | GPUExtent3DDict;
	mipLevelCount?: number;
	sampleCount?: number;
	dimension?: GPUTextureDimension;
	format: GPUTextureFormat;
	usage: number;
	viewFormats?: Iterable<GPUTextureFormat>;
	textureBindingViewDimension?: GPUTextureViewDimension;
}

export type GPUTextureDimension = "1d" | "2d" | "3d";

export type GPUTextureFormat = "r8unorm" | "r8snorm" | "r8uint" | "r8sint" | "r16unorm" | "r16snorm" | "r16uint" | "r16sint" | "r16float" | "rg8unorm" | "rg8snorm" | "rg8uint" | "rg8sint" | "r32uint" | "r32sint" | "r32float" | "rg16unorm" | "rg16snorm" | "rg16uint" | "rg16sint" | "rg16float" | "rgba8unorm" | "rgba8unorm-srgb" | "rgba8snorm" | "rgba8uint" | "rgba8sint" | "bgra8unorm" | "bgra8unorm-srgb" | "rgb9e5ufloat" | "rgb10a2uint" | "rgb10a2unorm" | "rg11b10ufloat" | "rg32uint" | "rg32sint" | "rg32float" | "rgba16unorm" | "rgba16snorm" | "rgba16uint" | "rgba16sint" | "rgba16float" | "rgba32uint" | "rgba32sint" | "rgba32float" | "stencil8" | "depth16unorm" | "depth24plus" | "depth24plus-stencil8" | "depth32float" | "depth32float-stencil8" | "bc1-rgba-unorm" | "bc1-rgba-unorm-srgb" | "bc2-rgba-unorm" | "bc2-rgba-unorm-srgb" | "bc3-rgba-unorm" | "bc3-rgba-unorm-srgb" | "bc4-r-unorm" | "bc4-r-snorm" | "bc5-rg-unorm" | "bc5-rg-snorm" | "bc6h-rgb-ufloat" | "bc6h-rgb-float" | "bc7-rgba-unorm" | "bc7-rgba-unorm-srgb" | "etc2-rgb8unorm" | "etc2-rgb8unorm-srgb" | "etc2-rgb8a1unorm" | "etc2-rgb8a1unorm-srgb" | "etc2-rgba8unorm" | "etc2-rgba8unorm-srgb" | "eac-r11unorm" | "eac-r11snorm" | "eac-rg11unorm" | "eac-rg11snorm" | "astc-4x4-unorm" | "astc-4x4-unorm-srgb" | "astc-5x4-unorm" | "astc-5x4-unorm-srgb" | "astc-5x5-unorm" | "astc-5x5-unorm-srgb" | "astc-6x5-unorm" | "astc-6x5-unorm-srgb" | "astc-6x6-unorm" | "astc-6x6-unorm-srgb" | "astc-8x5-unorm" | "astc-8x5-unorm-srgb" | "astc-8x6-unorm" | "astc-8x6-unorm-srgb" | "astc-8x8-unorm" | "astc-8x8-unorm-srgb" | "astc-10x5-unorm" | "astc-10x5-unorm-srgb" | "astc-10x6-unorm" | "astc-10x6-unorm-srgb" | "astc-10x8-unorm" | "astc-10x8-unorm-srgb" | "astc-10x10-unorm" | "astc-10x10-unorm-srgb" | "astc-12x10-unorm" | "astc-12x10-unorm-srgb" | "astc-12x12-unorm" | "astc-12x12-unorm-srgb";

export type GPUTextureSampleType = "float" | "unfilterable-float" | "depth" | "sint" | "uint";

export interface GPUTextureViewDescriptor {
	label?: string | URL;
	format?: GPUTextureFormat;
	dimension?: GPUTextureViewDimension;
	usage?: number;
	aspect?: GPUTextureAspect;
	baseMipLevel?: number;
	mipLevelCount?: number;
	baseArrayLayer?: number;
	arrayLayerCount?: number;
	swizzle?: string;
}

export type GPUTextureViewDimension = "1d" | "2d" | "2d-array" | "cube" | "cube-array" | "3d";

export interface GPUUncapturedErrorEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	error: GPUError;
}

export interface GPUVertexAttribute {
	format: GPUVertexFormat;
	offset: number;
	shaderLocation: number;
}

export interface GPUVertexBufferLayout {
	arrayStride: number;
	stepMode?: GPUVertexStepMode;
	attributes: Iterable<GPUVertexAttribute>;
}

export type GPUVertexFormat = "uint8" | "uint8x2" | "uint8x4" | "sint8" | "sint8x2" | "sint8x4" | "unorm8" | "unorm8x2" | "unorm8x4" | "snorm8" | "snorm8x2" | "snorm8x4" | "uint16" | "uint16x2" | "uint16x4" | "sint16" | "sint16x2" | "sint16x4" | "unorm16" | "unorm16x2" | "unorm16x4" | "snorm16" | "snorm16x2" | "snorm16x4" | "float16" | "float16x2" | "float16x4" | "float32" | "float32x2" | "float32x3" | "float32x4" | "uint32" | "uint32x2" | "uint32x3" | "uint32x4" | "sint32" | "sint32x2" | "sint32x3" | "sint32x4" | "unorm10-10-10-2" | "unorm8x4-bgra" | "snorm10-10-10-2";

export interface GPUVertexState {
	module: GPUShaderModule;
	entryPoint?: string | URL;
	constants?: Record<string, number>;
	buffers?: Iterable<GPUVertexBufferLayout | null>;
}

export type GPUVertexStepMode = "vertex" | "instance";

export interface GainOptions {
	channelCount?: number;
	channelCountMode?: ChannelCountMode;
	channelInterpretation?: ChannelInterpretation;
	gain?: number;
}

export interface GamepadEffectParameters {
	duration?: number;
	startDelay?: number;
	strongMagnitude?: number;
	weakMagnitude?: number;
	leftTrigger?: number;
	rightTrigger?: number;
}

export interface GamepadEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	gamepad?: Gamepad | null;
}

export type GamepadHand = "" | "left" | "right";

export type GamepadHapticEffectType = "dual-rumble" | "trigger-rumble";

export type GamepadHapticsResult = "complete" | "preempted";

export type GamepadMappingType = "" | "standard" | "xr-standard";

export interface GetAnimationsOptions {
	subtree?: boolean;
	pseudoElement?: string | null;
}

export interface GetComposedRangesOptions {
	shadowRoots?: Iterable<ShadowRoot>;
}

export interface GetHTMLOptions {
	serializableShadowRoots?: boolean;
	shadowRoots?: Iterable<ShadowRoot>;
}

export interface GetNotificationOptions {
	tag?: string;
}

export interface GetRootNodeOptions {
	composed?: boolean;
}

export type GetUserMediaSemantics = "browser-chooses" | "user-chooses";

export type GyroscopeLocalCoordinateSystem = "device" | "screen";

export interface GyroscopeSensorOptions {
	frequency?: number;
	referenceFrame?: GyroscopeLocalCoordinateSystem;
}

export interface HIDCollectionInfo {
	usagePage?: number;
	usage?: number;
	type?: number;
	children?: Iterable<HIDCollectionInfo>;
	inputReports?: Iterable<HIDReportInfo>;
	outputReports?: Iterable<HIDReportInfo>;
	featureReports?: Iterable<HIDReportInfo>;
}

export interface HIDConnectionEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	device: HIDDevice;
}

export interface HIDDeviceFilter {
	vendorId?: number;
	productId?: number;
	usagePage?: number;
	usage?: number;
}

export interface HIDDeviceRequestOptions {
	filters: Iterable<HIDDeviceFilter>;
	exclusionFilters?: Iterable<HIDDeviceFilter>;
}

export interface HIDReportInfo {
	reportId?: number;
	items?: Iterable<HIDReportItem>;
}

export interface HIDReportItem {
	isAbsolute?: boolean;
	isArray?: boolean;
	isBufferedBytes?: boolean;
	isConstant?: boolean;
	isLinear?: boolean;
	isRange?: boolean;
	isVolatile?: boolean;
	hasNull?: boolean;
	hasPreferredState?: boolean;
	wrap?: boolean;
	usages?: Iterable<number>;
	usageMinimum?: number;
	usageMaximum?: number;
	reportSize?: number;
	reportCount?: number;
	unitExponent?: number;
	unitSystem?: HIDUnitSystem;
	unitFactorLengthExponent?: number;
	unitFactorMassExponent?: number;
	unitFactorTimeExponent?: number;
	unitFactorTemperatureExponent?: number;
	unitFactorCurrentExponent?: number;
	unitFactorLuminousIntensityExponent?: number;
	logicalMinimum?: number;
	logicalMaximum?: number;
	physicalMinimum?: number;
	physicalMaximum?: number;
	strings?: Iterable<string>;
}

export type HIDUnitSystem = "none" | "si-linear" | "si-rotation" | "english-linear" | "english-rotation" | "vendor-defined" | "reserved";

export interface HMACGetSecretInput {
	salt1: ArrayBuffer;
	salt2?: ArrayBuffer;
}

export interface HMACGetSecretOutput {
	output1: ArrayBuffer;
	output2?: ArrayBuffer;
}

export interface HTMLMediaStreamConstraints {
	video?: MediaTrackConstraintSet;
	audio?: MediaTrackConstraintSet;
}

export type HardwareAcceleration = "no-preference" | "prefer-hardware" | "prefer-software";

export interface HashChangeEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	oldURL?: string | URL;
	newURL?: string | URL;
}

export type HdrMetadataType = "smpteSt2086" | "smpteSt2094-10" | "smpteSt2094-40";

export type HevcBitstreamFormat = "annexb" | "hevc";

export interface HevcEncoderConfig {
	format?: HevcBitstreamFormat;
}

export interface HighlightHitResult {
	highlight?: Highlight;
	ranges?: Iterable<AbstractRange>;
}

export type HighlightType = "highlight" | "spelling-error" | "grammar-error";

export interface HighlightsFromPointOptions {
	shadowRoots?: Iterable<ShadowRoot>;
}

export type IDBCursorDirection = "next" | "nextunique" | "prev" | "prevunique";

export interface IDBDatabaseInfo {
	name?: string;
	version?: number;
}

export interface IDBGetAllOptions {
	query?: unknown;
	count?: number;
	direction?: IDBCursorDirection;
}

export interface IDBIndexParameters {
	unique?: boolean;
	multiEntry?: boolean;
}

export interface IDBObjectStoreParameters {
	keyPath?: string | Iterable<string> | null;
	autoIncrement?: boolean;
}

export type IDBRequestReadyState = "pending" | "done";

export type IDBTransactionDurability = "default" | "strict" | "relaxed";

export type IDBTransactionMode = "readonly" | "readwrite" | "versionchange";

export interface IDBTransactionOptions {
	durability?: IDBTransactionDurability;
}

