// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { GPUCommandEncoder, GPUDeviceLostInfo, GPUQuerySet, GPUQueue, GPURenderBundleEncoder, GPURenderPipeline } from "./part-002.ts";
import type { WritableStream } from "./part-003.ts";
import type { DOMException } from "./part-005.ts";
import type { Blob, File } from "./part-016.ts";
import type { EventTarget } from "./part-021.ts";
import type { DOMMatrix } from "./part-024.ts";
import type { URL } from "./part-038.ts";
import type { Sensor } from "./part-039.ts";
import type { FileSystemCreateWritableOptions, FileSystemGetDirectoryOptions, FileSystemGetFileOptions, FileSystemHandleKind, FileSystemHandlePermissionDescriptor, FileSystemReadWriteOptions, FileSystemRemoveOptions, GPUBindGroupDescriptor, GPUBindGroupLayoutDescriptor } from "./part-043.ts";
import type { GPUBufferDescriptor, GPUBufferMapState, GPUCommandEncoderDescriptor, GPUCompilationMessageType, GPUComputePipelineDescriptor, GPUDeviceDescriptor, GPUErrorFilter, GPUExternalTextureDescriptor, GPUPipelineErrorInit, GPUPipelineErrorReason, GPUPipelineLayoutDescriptor, GPUQuerySetDescriptor, GPURenderBundleEncoderDescriptor, GPURenderPipelineDescriptor, GPURequestAdapterOptions, GPUSamplerDescriptor, GPUShaderModuleDescriptor } from "./part-044.ts";
import type { GPUTextureDescriptor, GPUTextureDimension, GPUTextureFormat, GPUTextureViewDescriptor, GPUTextureViewDimension } from "./part-045.ts";
import type { LockManagerSnapshot, LockMode, LockOptions } from "./part-047.ts";
import type { OrientationSensorOptions, PermissionState } from "./part-049.ts";
import type { WriteParams } from "./part-055.ts";

export interface FileSystemHandle {
	readonly kind: FileSystemHandleKind;
	readonly name: string;
	isSameEntry(other: FileSystemHandle): Promise<boolean>;
	queryPermission?(descriptor?: FileSystemHandlePermissionDescriptor): Promise<PermissionState>;
	requestPermission?(descriptor?: FileSystemHandlePermissionDescriptor): Promise<PermissionState>;
}

export interface FileSystemHandleConstructor extends Function {
	readonly prototype: FileSystemHandle;
}

export interface FileSystemFileHandle extends FileSystemHandle {
	getFile(): Promise<File>;
	createWritable?(options?: FileSystemCreateWritableOptions): Promise<FileSystemWritableFileStream>;
}

export interface FileSystemFileHandleConstructor extends Function {
	readonly prototype: FileSystemFileHandle;
}

export interface FileSystemDirectoryHandle extends FileSystemHandle {
	getFileHandle(name: string | URL, options?: FileSystemGetFileOptions): Promise<FileSystemFileHandle>;
	getDirectoryHandle(name: string | URL, options?: FileSystemGetDirectoryOptions): Promise<FileSystemDirectoryHandle>;
	removeEntry(name: string | URL, options?: FileSystemRemoveOptions): Promise<void>;
	resolve(possibleDescendant: FileSystemHandle): Promise<Iterable<string> | null>;
}

export interface FileSystemDirectoryHandleConstructor extends Function {
	readonly prototype: FileSystemDirectoryHandle;
}

export interface FileSystemWritableFileStream extends WritableStream {
	write(data: ArrayBuffer | ArrayBufferView | Blob | string | URL | WriteParams): Promise<void>;
	seek(position: number): Promise<void>;
	truncate(size: number): Promise<void>;
}

export interface FileSystemWritableFileStreamConstructor extends Function {
	readonly prototype: FileSystemWritableFileStream;
}

export interface FileSystemSyncAccessHandle {
	read(buffer: ArrayBufferLike | ArrayBufferView, options?: FileSystemReadWriteOptions): number;
	write(buffer: ArrayBufferLike | ArrayBufferView, options?: FileSystemReadWriteOptions): number;
	truncate(newSize: number): void;
	getSize(): number;
	flush(): void;
	close(): void;
}

export interface FileSystemSyncAccessHandleConstructor extends Function {
	readonly prototype: FileSystemSyncAccessHandle;
}

export interface OrientationSensor extends Sensor {
	readonly quaternion: Iterable<number> | null;
	populateMatrix(targetMatrix: unknown | unknown | DOMMatrix): void;
}

export interface OrientationSensorConstructor extends Function {
	readonly prototype: OrientationSensor;
}

export interface AbsoluteOrientationSensor extends OrientationSensor {

}

export interface AbsoluteOrientationSensorConstructor extends Function {
	new (sensorOptions?: OrientationSensorOptions): AbsoluteOrientationSensor;
	readonly prototype: AbsoluteOrientationSensor;
}

export interface RelativeOrientationSensor extends OrientationSensor {

}

export interface RelativeOrientationSensorConstructor extends Function {
	new (sensorOptions?: OrientationSensorOptions): RelativeOrientationSensor;
	readonly prototype: RelativeOrientationSensor;
}

export interface LockManager {
	request(name: string, callback: Function): Promise<unknown>;
	request(name: string, options: LockOptions, callback: Function): Promise<unknown>;
	query(): Promise<LockManagerSnapshot>;
}

export interface LockManagerConstructor extends Function {
	readonly prototype: LockManager;
}

export interface Lock {
	readonly name: string;
	readonly mode: LockMode;
}

export interface LockConstructor extends Function {
	readonly prototype: Lock;
}

export interface EXT_frag_depth {

}

export interface EXT_frag_depthConstructor extends Function {
	readonly prototype: EXT_frag_depth;
}

export interface GPUSupportedLimits {
	readonly maxTextureDimension1D: number;
	readonly maxTextureDimension2D: number;
	readonly maxTextureDimension3D: number;
	readonly maxTextureArrayLayers: number;
	readonly maxBindGroups: number;
	readonly maxBindGroupsPlusVertexBuffers: number;
	readonly maxImmediateSize?: number;
	readonly maxBindingsPerBindGroup: number;
	readonly maxDynamicUniformBuffersPerPipelineLayout: number;
	readonly maxDynamicStorageBuffersPerPipelineLayout: number;
	readonly maxSampledTexturesPerShaderStage: number;
	readonly maxSamplersPerShaderStage: number;
	readonly maxStorageBuffersPerShaderStage: number;
	readonly maxStorageBuffersInVertexStage?: number;
	readonly maxStorageBuffersInFragmentStage?: number;
	readonly maxStorageTexturesPerShaderStage: number;
	readonly maxStorageTexturesInVertexStage?: number;
	readonly maxStorageTexturesInFragmentStage?: number;
	readonly maxUniformBuffersPerShaderStage: number;
	readonly maxUniformBufferBindingSize: number;
	readonly maxStorageBufferBindingSize: number;
	readonly minUniformBufferOffsetAlignment: number;
	readonly minStorageBufferOffsetAlignment: number;
	readonly maxVertexBuffers: number;
	readonly maxBufferSize: number;
	readonly maxVertexAttributes: number;
	readonly maxVertexBufferArrayStride: number;
	readonly maxInterStageShaderVariables: number;
	readonly maxColorAttachments: number;
	readonly maxColorAttachmentBytesPerSample: number;
	readonly maxComputeWorkgroupStorageSize: number;
	readonly maxComputeInvocationsPerWorkgroup: number;
	readonly maxComputeWorkgroupSizeX: number;
	readonly maxComputeWorkgroupSizeY: number;
	readonly maxComputeWorkgroupSizeZ: number;
	readonly maxComputeWorkgroupsPerDimension: number;
}

export interface GPUSupportedLimitsConstructor extends Function {
	readonly prototype: GPUSupportedLimits;
}

export interface GPUSupportedFeatures {
	readonly size: number;
	has(value: string): boolean;
	values(): IterableIterator<string>;
}

export interface GPUSupportedFeaturesConstructor extends Function {
	readonly prototype: GPUSupportedFeatures;
}

export interface WGSLLanguageFeatures {
	readonly size: number;
	has(value: string): boolean;
	values(): IterableIterator<string>;
}

export interface WGSLLanguageFeaturesConstructor extends Function {
	readonly prototype: WGSLLanguageFeatures;
}

export interface GPUAdapterInfo {
	readonly vendor: string;
	readonly architecture: string;
	readonly device: string;
	readonly description: string;
	readonly subgroupMinSize?: number;
	readonly subgroupMaxSize?: number;
	readonly isFallbackAdapter?: boolean;
}

export interface GPUAdapterInfoConstructor extends Function {
	readonly prototype: GPUAdapterInfo;
}

export interface GPU {
	requestAdapter(options?: GPURequestAdapterOptions): Promise<GPUAdapter | null>;
	getPreferredCanvasFormat(): GPUTextureFormat;
	readonly wgslLanguageFeatures: WGSLLanguageFeatures;
}

export interface GPUConstructor extends Function {
	readonly prototype: GPU;
}

export interface GPUAdapter {
	readonly features: GPUSupportedFeatures;
	readonly limits: GPUSupportedLimits;
	readonly info?: GPUAdapterInfo;
	requestDevice(descriptor?: GPUDeviceDescriptor): Promise<GPUDevice>;
}

export interface GPUAdapterConstructor extends Function {
	readonly prototype: GPUAdapter;
}

export interface GPUDevice extends EventTarget {
	readonly features: GPUSupportedFeatures;
	readonly limits: GPUSupportedLimits;
	readonly adapterInfo?: GPUAdapterInfo;
	readonly queue: GPUQueue;
	destroy(): void;
	createBuffer(descriptor: GPUBufferDescriptor): GPUBuffer;
	createTexture(descriptor: GPUTextureDescriptor): GPUTexture;
	createSampler(descriptor?: GPUSamplerDescriptor): GPUSampler;
	importExternalTexture(descriptor: GPUExternalTextureDescriptor): GPUExternalTexture;
	createBindGroupLayout(descriptor: GPUBindGroupLayoutDescriptor): GPUBindGroupLayout;
	createPipelineLayout(descriptor: GPUPipelineLayoutDescriptor): GPUPipelineLayout;
	createBindGroup(descriptor: GPUBindGroupDescriptor): GPUBindGroup;
	createShaderModule(descriptor: GPUShaderModuleDescriptor): GPUShaderModule;
	createComputePipeline(descriptor: GPUComputePipelineDescriptor): GPUComputePipeline;
	createRenderPipeline(descriptor: GPURenderPipelineDescriptor): GPURenderPipeline;
	createComputePipelineAsync(descriptor: GPUComputePipelineDescriptor): Promise<GPUComputePipeline>;
	createRenderPipelineAsync(descriptor: GPURenderPipelineDescriptor): Promise<GPURenderPipeline>;
	createCommandEncoder(descriptor?: GPUCommandEncoderDescriptor): GPUCommandEncoder;
	createRenderBundleEncoder(descriptor: GPURenderBundleEncoderDescriptor): GPURenderBundleEncoder;
	createQuerySet(descriptor: GPUQuerySetDescriptor): GPUQuerySet;
	readonly lost: Promise<GPUDeviceLostInfo>;
	pushErrorScope(filter: GPUErrorFilter): void;
	popErrorScope(): Promise<unknown>;
	onuncapturederror?: unknown;
	label: string;
}

export interface GPUDeviceConstructor extends Function {
	readonly prototype: GPUDevice;
}

export interface GPUBuffer {
	readonly size: number;
	readonly usage: number;
	readonly mapState: GPUBufferMapState;
	mapAsync(mode: number, offset?: number, size?: number): Promise<void>;
	getMappedRange(offset?: number, size?: number): ArrayBuffer;
	unmap(): void;
	destroy(): void;
	label: string;
}

export interface GPUBufferConstructor extends Function {
	readonly prototype: GPUBuffer;
}

export interface GPUTexture {
	createView(descriptor?: GPUTextureViewDescriptor): GPUTextureView;
	destroy(): void;
	readonly width: number;
	readonly height: number;
	readonly depthOrArrayLayers: number;
	readonly mipLevelCount: number;
	readonly sampleCount: number;
	readonly dimension: GPUTextureDimension;
	readonly format: GPUTextureFormat;
	readonly usage: number;
	readonly textureBindingViewDimension?: GPUTextureViewDimension | undefined;
	label: string;
}

export interface GPUTextureConstructor extends Function {
	readonly prototype: GPUTexture;
}

export interface GPUTextureView {
	label: string;
}

export interface GPUTextureViewConstructor extends Function {
	readonly prototype: GPUTextureView;
}

export interface GPUExternalTexture {
	label: string;
}

export interface GPUExternalTextureConstructor extends Function {
	readonly prototype: GPUExternalTexture;
}

export interface GPUSampler {
	label: string;
}

export interface GPUSamplerConstructor extends Function {
	readonly prototype: GPUSampler;
}

export interface GPUBindGroupLayout {
	label: string;
}

export interface GPUBindGroupLayoutConstructor extends Function {
	readonly prototype: GPUBindGroupLayout;
}

export interface GPUBindGroup {
	label: string;
}

export interface GPUBindGroupConstructor extends Function {
	readonly prototype: GPUBindGroup;
}

export interface GPUPipelineLayout {
	label: string;
}

export interface GPUPipelineLayoutConstructor extends Function {
	readonly prototype: GPUPipelineLayout;
}

export interface GPUShaderModule {
	getCompilationInfo(): Promise<GPUCompilationInfo>;
	label: string;
}

export interface GPUShaderModuleConstructor extends Function {
	readonly prototype: GPUShaderModule;
}

export interface GPUCompilationMessage {
	readonly message: string;
	readonly type: GPUCompilationMessageType;
	readonly lineNum: number;
	readonly linePos: number;
	readonly offset: number;
	readonly length: number;
}

export interface GPUCompilationMessageConstructor extends Function {
	readonly prototype: GPUCompilationMessage;
}

export interface GPUCompilationInfo {
	readonly messages: Iterable<GPUCompilationMessage>;
}

export interface GPUCompilationInfoConstructor extends Function {
	readonly prototype: GPUCompilationInfo;
}

export interface GPUPipelineError extends DOMException {
	readonly reason: GPUPipelineErrorReason;
}

export interface GPUPipelineErrorConstructor extends Function {
	new (message?: string, options?: GPUPipelineErrorInit): GPUPipelineError;
	readonly prototype: GPUPipelineError;
}

export interface GPUComputePipeline {
	label: string;
	getBindGroupLayout(index: number): GPUBindGroupLayout;
}

export interface GPUComputePipelineConstructor extends Function {
	readonly prototype: GPUComputePipeline;
}

