// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { GPUBindGroupLayout, GPUBuffer, GPUDevice, GPUPipelineLayout, GPUShaderModule, GPUTexture, GPUTextureView } from "./part-001.ts";
import type { GPUQuerySet } from "./part-002.ts";
import type { VideoFrame } from "./part-027.ts";
import type { HTMLImageElement, HTMLVideoElement } from "./part-029.ts";
import type { HTMLCanvasElement } from "./part-031.ts";
import type { OffscreenCanvas } from "./part-032.ts";
import type { ImageBitmap, ImageData } from "./part-034.ts";
import type { URL } from "./part-038.ts";
import type { GPUAddressMode, GPUAutoLayoutMode, GPUBlendComponent } from "./part-043.ts";
import type { GPUStoreOp, GPUTextureAspect, GPUTextureFormat, GPUVertexState } from "./part-045.ts";
import type { PredefinedColorSpace } from "./part-050.ts";

export type GPUBlendFactor = "zero" | "one" | "src" | "one-minus-src" | "src-alpha" | "one-minus-src-alpha" | "dst" | "one-minus-dst" | "dst-alpha" | "one-minus-dst-alpha" | "src-alpha-saturated" | "constant" | "one-minus-constant" | "src1" | "one-minus-src1" | "src1-alpha" | "one-minus-src1-alpha";

export type GPUBlendOperation = "add" | "subtract" | "reverse-subtract" | "min" | "max";

export interface GPUBlendState {
	color: GPUBlendComponent;
	alpha: GPUBlendComponent;
}

export interface GPUBufferBinding {
	buffer: GPUBuffer;
	offset?: number;
	size?: number;
}

export interface GPUBufferBindingLayout {
	type?: GPUBufferBindingType;
	hasDynamicOffset?: boolean;
	minBindingSize?: number;
}

export type GPUBufferBindingType = "uniform" | "storage" | "read-only-storage";

export interface GPUBufferDescriptor {
	label?: string | URL;
	size: number;
	usage: number;
	mappedAtCreation?: boolean;
}

export type GPUBufferMapState = "unmapped" | "pending" | "mapped";

export type GPUCanvasAlphaMode = "opaque" | "premultiplied";

export interface GPUCanvasConfiguration {
	device: GPUDevice;
	format: GPUTextureFormat;
	usage?: number;
	viewFormats?: Iterable<GPUTextureFormat>;
	colorSpace?: PredefinedColorSpace;
	toneMapping?: GPUCanvasToneMapping;
	alphaMode?: GPUCanvasAlphaMode;
}

export interface GPUCanvasToneMapping {
	mode?: GPUCanvasToneMappingMode;
}

export type GPUCanvasToneMappingMode = "standard" | "extended";

export interface GPUColorDict {
	r: number;
	g: number;
	b: number;
	a: number;
}

export interface GPUColorTargetState {
	format: GPUTextureFormat;
	blend?: GPUBlendState;
	writeMask?: number;
}

export interface GPUCommandBufferDescriptor {
	label?: string | URL;
}

export interface GPUCommandEncoderDescriptor {
	label?: string | URL;
}

export type GPUCompareFunction = "never" | "less" | "equal" | "less-equal" | "greater" | "not-equal" | "greater-equal" | "always";

export type GPUCompilationMessageType = "error" | "warning" | "info";

export interface GPUComputePassDescriptor {
	label?: string | URL;
	timestampWrites?: GPUComputePassTimestampWrites;
}

export interface GPUComputePassTimestampWrites {
	querySet: GPUQuerySet;
	beginningOfPassWriteIndex?: number;
	endOfPassWriteIndex?: number;
}

export interface GPUComputePipelineDescriptor {
	label?: string | URL;
	layout: GPUPipelineLayout | GPUAutoLayoutMode;
	compute: GPUProgrammableStage;
}

export interface GPUCopyExternalImageDestInfo {
	texture: GPUTexture;
	mipLevel?: number;
	origin?: Iterable<number> | GPUOrigin3DDict;
	aspect?: GPUTextureAspect;
	colorSpace?: PredefinedColorSpace;
	premultipliedAlpha?: boolean;
}

export interface GPUCopyExternalImageSourceInfo {
	source: ImageBitmap | ImageData | HTMLImageElement | HTMLVideoElement | VideoFrame | HTMLCanvasElement | OffscreenCanvas;
	origin?: Iterable<number> | GPUOrigin2DDict;
	flipY?: boolean;
}

export type GPUCullMode = "none" | "front" | "back";

export interface GPUDepthStencilState {
	format: GPUTextureFormat;
	depthWriteEnabled?: boolean;
	depthCompare?: GPUCompareFunction;
	stencilFront?: GPUStencilFaceState;
	stencilBack?: GPUStencilFaceState;
	stencilReadMask?: number;
	stencilWriteMask?: number;
	depthBias?: number;
	depthBiasSlopeScale?: number;
	depthBiasClamp?: number;
}

export interface GPUDeviceDescriptor {
	label?: string | URL;
	requiredFeatures?: Iterable<GPUFeatureName>;
	defaultQueue?: GPUQueueDescriptor;
}

export type GPUDeviceLostReason = "unknown" | "destroyed";

export type GPUErrorFilter = "validation" | "out-of-memory" | "internal";

export interface GPUExtent3DDict {
	width: number;
	height?: number;
	depthOrArrayLayers?: number;
}

export interface GPUExternalTextureBindingLayout {

}

export interface GPUExternalTextureDescriptor {
	label?: string | URL;
	source: HTMLVideoElement | VideoFrame;
	colorSpace?: PredefinedColorSpace;
}

export type GPUFeatureName = "atomic-vec2u-min-max" | "core-features-and-limits" | "depth-clip-control" | "depth32float-stencil8" | "texture-compression-bc" | "texture-compression-bc-sliced-3d" | "texture-compression-etc2" | "texture-compression-astc" | "texture-compression-astc-sliced-3d" | "timestamp-query" | "indirect-first-instance" | "shader-f16" | "rg11b10ufloat-renderable" | "bgra8unorm-storage" | "float32-filterable" | "float32-blendable" | "clip-distances" | "dual-source-blending" | "subgroups" | "texture-formats-tier1" | "texture-formats-tier2" | "primitive-index" | "texture-component-swizzle" | "subgroup-size-control" | "texture-compression-unaligned";

export type GPUFilterMode = "nearest" | "linear";

export interface GPUFragmentState {
	module: GPUShaderModule;
	entryPoint?: string | URL;
	constants?: Record<string, number>;
	targets: Iterable<GPUColorTargetState | null>;
}

export type GPUFrontFace = "ccw" | "cw";

export type GPUIndexFormat = "uint16" | "uint32";

export type GPULoadOp = "load" | "clear";

export type GPUMipmapFilterMode = "nearest" | "linear";

export interface GPUMultisampleState {
	count?: number;
	mask?: number;
	alphaToCoverageEnabled?: boolean;
}

export interface GPUOrigin2DDict {
	x?: number;
	y?: number;
}

export interface GPUOrigin3DDict {
	x?: number;
	y?: number;
	z?: number;
}

export interface GPUPipelineErrorInit {
	reason: GPUPipelineErrorReason;
}

export type GPUPipelineErrorReason = "validation" | "internal";

export interface GPUPipelineLayoutDescriptor {
	label?: string | URL;
	bindGroupLayouts: Iterable<GPUBindGroupLayout | null>;
	immediateSize?: number;
}

export type GPUPowerPreference = "low-power" | "high-performance";

export interface GPUPrimitiveState {
	topology?: GPUPrimitiveTopology;
	stripIndexFormat?: GPUIndexFormat;
	frontFace?: GPUFrontFace;
	cullMode?: GPUCullMode;
	unclippedDepth?: boolean;
}

export type GPUPrimitiveTopology = "point-list" | "line-list" | "line-strip" | "triangle-list" | "triangle-strip";

export interface GPUProgrammableStage {
	module: GPUShaderModule;
	entryPoint?: string | URL;
	constants?: Record<string, number>;
}

export interface GPUQuerySetDescriptor {
	label?: string | URL;
	type: GPUQueryType;
	count: number;
}

export type GPUQueryType = "occlusion" | "timestamp";

export interface GPUQueueDescriptor {
	label?: string | URL;
}

export interface GPURenderBundleDescriptor {
	label?: string | URL;
}

export interface GPURenderBundleEncoderDescriptor {
	label?: string | URL;
	colorFormats: Iterable<GPUTextureFormat | null>;
	depthStencilFormat?: GPUTextureFormat;
	sampleCount?: number;
	depthReadOnly?: boolean;
	stencilReadOnly?: boolean;
}

export interface GPURenderPassColorAttachment {
	view: GPUTexture | GPUTextureView;
	depthSlice?: number;
	resolveTarget?: GPUTexture | GPUTextureView;
	clearValue?: Iterable<number> | GPUColorDict;
	loadOp: GPULoadOp;
	storeOp: GPUStoreOp;
}

export interface GPURenderPassDepthStencilAttachment {
	view: GPUTexture | GPUTextureView;
	depthClearValue?: number;
	depthLoadOp?: GPULoadOp;
	depthStoreOp?: GPUStoreOp;
	depthReadOnly?: boolean;
	stencilClearValue?: number;
	stencilLoadOp?: GPULoadOp;
	stencilStoreOp?: GPUStoreOp;
	stencilReadOnly?: boolean;
}

export interface GPURenderPassDescriptor {
	label?: string | URL;
	colorAttachments: Iterable<GPURenderPassColorAttachment | null>;
	depthStencilAttachment?: GPURenderPassDepthStencilAttachment;
	occlusionQuerySet?: GPUQuerySet;
	timestampWrites?: GPURenderPassTimestampWrites;
	maxDrawCount?: number;
}

export interface GPURenderPassTimestampWrites {
	querySet: GPUQuerySet;
	beginningOfPassWriteIndex?: number;
	endOfPassWriteIndex?: number;
}

export interface GPURenderPipelineDescriptor {
	label?: string | URL;
	layout: GPUPipelineLayout | GPUAutoLayoutMode;
	vertex: GPUVertexState;
	primitive?: GPUPrimitiveState;
	depthStencil?: GPUDepthStencilState;
	multisample?: GPUMultisampleState;
	fragment?: GPUFragmentState;
}

export interface GPURequestAdapterOptions {
	featureLevel?: string;
	powerPreference?: GPUPowerPreference;
	forceFallbackAdapter?: boolean;
	xrCompatible?: boolean;
}

export interface GPUSamplerBindingLayout {
	type?: GPUSamplerBindingType;
}

export type GPUSamplerBindingType = "filtering" | "non-filtering" | "comparison";

export interface GPUSamplerDescriptor {
	label?: string | URL;
	addressModeU?: GPUAddressMode;
	addressModeV?: GPUAddressMode;
	addressModeW?: GPUAddressMode;
	magFilter?: GPUFilterMode;
	minFilter?: GPUFilterMode;
	mipmapFilter?: GPUMipmapFilterMode;
	lodMinClamp?: number;
	lodMaxClamp?: number;
	compare?: GPUCompareFunction;
	maxAnisotropy?: number;
}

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

