// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Event } from "./part-008.ts";
import type { HTMLCanvasElement, OffscreenCanvas } from "./part-018.ts";
import type { URL } from "./part-029.ts";
import type { MIDIInput } from "./part-036.ts";
import type { GPUBufferMapState, GPUCanvasConfiguration, GPUColorDict, GPUCommandBufferDescriptor, GPUCompilationMessageType, GPUComputePassDescriptor, GPUCopyExternalImageDestInfo, GPUCopyExternalImageSourceInfo, GPUDeviceLostReason, GPUExtent3DDict, GPUIndexFormat, GPUPipelineErrorInit, GPUPipelineErrorReason, GPUQueryType, GPURenderBundleDescriptor, GPURenderPassDescriptor } from "./part-044.ts";
import type { GPUTexelCopyBufferInfo, GPUTexelCopyBufferLayout, GPUTexelCopyTextureInfo, GPUTextureDimension, GPUTextureFormat, GPUTextureViewDescriptor, GPUTextureViewDimension, GPUUncapturedErrorEventInit } from "./part-045.ts";
import type { QuotaExceededErrorOptions } from "./part-051.ts";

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

export interface GPURenderPipeline {
	label: string;
	getBindGroupLayout(index: number): GPUBindGroupLayout;
}

export interface GPURenderPipelineConstructor extends Function {
	readonly prototype: GPURenderPipeline;
}

export interface GPUCommandBuffer {
	label: string;
}

export interface GPUCommandBufferConstructor extends Function {
	readonly prototype: GPUCommandBuffer;
}

export interface GPUCommandEncoder {
	beginRenderPass(descriptor: GPURenderPassDescriptor): GPURenderPassEncoder;
	beginComputePass(descriptor?: GPUComputePassDescriptor): GPUComputePassEncoder;
	copyBufferToBuffer(source: GPUBuffer, destination: GPUBuffer, size?: number): void;
	copyBufferToBuffer(source: GPUBuffer, sourceOffset: number, destination: GPUBuffer, destinationOffset: number, size?: number): void;
	copyBufferToTexture(source: GPUTexelCopyBufferInfo, destination: GPUTexelCopyTextureInfo, copySize: Iterable<number> | GPUExtent3DDict): void;
	copyTextureToBuffer(source: GPUTexelCopyTextureInfo, destination: GPUTexelCopyBufferInfo, copySize: Iterable<number> | GPUExtent3DDict): void;
	copyTextureToTexture(source: GPUTexelCopyTextureInfo, destination: GPUTexelCopyTextureInfo, copySize: Iterable<number> | GPUExtent3DDict): void;
	clearBuffer(buffer: GPUBuffer, offset?: number, size?: number): void;
	resolveQuerySet(querySet: GPUQuerySet, firstQuery: number, queryCount: number, destination: GPUBuffer, destinationOffset: number): void;
	finish(descriptor?: GPUCommandBufferDescriptor): GPUCommandBuffer;
	label: string;
	pushDebugGroup(groupLabel: string | URL): void;
	popDebugGroup(): void;
	insertDebugMarker(markerLabel: string | URL): void;
}

export interface GPUCommandEncoderConstructor extends Function {
	readonly prototype: GPUCommandEncoder;
}

export interface GPUComputePassEncoder {
	setPipeline(pipeline: GPUComputePipeline): void;
	dispatchWorkgroups(workgroupCountX: number, workgroupCountY?: number, workgroupCountZ?: number): void;
	dispatchWorkgroupsIndirect(indirectBuffer: GPUBuffer, indirectOffset: number): void;
	end(): void;
	label: string;
	pushDebugGroup(groupLabel: string | URL): void;
	popDebugGroup(): void;
	insertDebugMarker(markerLabel: string | URL): void;
	setBindGroup(index: number, bindGroup: GPUBindGroup | null, dynamicOffsets?: Iterable<number>): void;
	setBindGroup(index: number, bindGroup: GPUBindGroup | null, dynamicOffsetsData: unknown, dynamicOffsetsDataStart: number, dynamicOffsetsDataLength: number): void;
	setImmediates?(rangeOffset: number, data: ArrayBufferLike | ArrayBufferView, dataOffset?: number, dataSize?: number): void;
}

export interface GPUComputePassEncoderConstructor extends Function {
	readonly prototype: GPUComputePassEncoder;
}

export interface GPURenderPassEncoder {
	setViewport(x: number, y: number, width: number, height: number, minDepth: number, maxDepth: number): void;
	setScissorRect(x: number, y: number, width: number, height: number): void;
	setBlendConstant(color: Iterable<number> | GPUColorDict): void;
	setStencilReference(reference: number): void;
	beginOcclusionQuery(queryIndex: number): void;
	endOcclusionQuery(): void;
	executeBundles(bundles: Iterable<GPURenderBundle>): void;
	end(): void;
	label: string;
	pushDebugGroup(groupLabel: string | URL): void;
	popDebugGroup(): void;
	insertDebugMarker(markerLabel: string | URL): void;
	setBindGroup(index: number, bindGroup: GPUBindGroup | null, dynamicOffsets?: Iterable<number>): void;
	setBindGroup(index: number, bindGroup: GPUBindGroup | null, dynamicOffsetsData: unknown, dynamicOffsetsDataStart: number, dynamicOffsetsDataLength: number): void;
	setImmediates?(rangeOffset: number, data: ArrayBufferLike | ArrayBufferView, dataOffset?: number, dataSize?: number): void;
	setPipeline(pipeline: GPURenderPipeline): void;
	setIndexBuffer(buffer: GPUBuffer, indexFormat: GPUIndexFormat, offset?: number, size?: number): void;
	setVertexBuffer(slot: number, buffer: GPUBuffer | null, offset?: number, size?: number): void;
	draw(vertexCount: number, instanceCount?: number, firstVertex?: number, firstInstance?: number): void;
	drawIndexed(indexCount: number, instanceCount?: number, firstIndex?: number, baseVertex?: number, firstInstance?: number): void;
	drawIndirect(indirectBuffer: GPUBuffer, indirectOffset: number): void;
	drawIndexedIndirect(indirectBuffer: GPUBuffer, indirectOffset: number): void;
}

export interface GPURenderPassEncoderConstructor extends Function {
	readonly prototype: GPURenderPassEncoder;
}

export interface GPURenderBundle {
	label: string;
}

export interface GPURenderBundleConstructor extends Function {
	readonly prototype: GPURenderBundle;
}

export interface GPURenderBundleEncoder {
	finish(descriptor?: GPURenderBundleDescriptor): GPURenderBundle;
	label: string;
	pushDebugGroup(groupLabel: string | URL): void;
	popDebugGroup(): void;
	insertDebugMarker(markerLabel: string | URL): void;
	setBindGroup(index: number, bindGroup: GPUBindGroup | null, dynamicOffsets?: Iterable<number>): void;
	setBindGroup(index: number, bindGroup: GPUBindGroup | null, dynamicOffsetsData: unknown, dynamicOffsetsDataStart: number, dynamicOffsetsDataLength: number): void;
	setImmediates?(rangeOffset: number, data: ArrayBufferLike | ArrayBufferView, dataOffset?: number, dataSize?: number): void;
	setPipeline(pipeline: GPURenderPipeline): void;
	setIndexBuffer(buffer: GPUBuffer, indexFormat: GPUIndexFormat, offset?: number, size?: number): void;
	setVertexBuffer(slot: number, buffer: GPUBuffer | null, offset?: number, size?: number): void;
	draw(vertexCount: number, instanceCount?: number, firstVertex?: number, firstInstance?: number): void;
	drawIndexed(indexCount: number, instanceCount?: number, firstIndex?: number, baseVertex?: number, firstInstance?: number): void;
	drawIndirect(indirectBuffer: GPUBuffer, indirectOffset: number): void;
	drawIndexedIndirect(indirectBuffer: GPUBuffer, indirectOffset: number): void;
}

export interface GPURenderBundleEncoderConstructor extends Function {
	readonly prototype: GPURenderBundleEncoder;
}

export interface GPUQueue {
	submit(commandBuffers: Iterable<GPUCommandBuffer>): void;
	onSubmittedWorkDone(): Promise<void>;
	writeBuffer(buffer: GPUBuffer, bufferOffset: number, data: ArrayBufferLike | ArrayBufferView, dataOffset?: number, size?: number): void;
	writeTexture(destination: GPUTexelCopyTextureInfo, data: ArrayBufferLike | ArrayBufferView, dataLayout: GPUTexelCopyBufferLayout, size: Iterable<number> | GPUExtent3DDict): void;
	copyExternalImageToTexture(source: GPUCopyExternalImageSourceInfo, destination: GPUCopyExternalImageDestInfo, copySize: Iterable<number> | GPUExtent3DDict): void;
	label: string;
}

export interface GPUQueueConstructor extends Function {
	readonly prototype: GPUQueue;
}

export interface GPUQuerySet {
	destroy(): void;
	readonly type: GPUQueryType;
	readonly count: number;
	label: string;
}

export interface GPUQuerySetConstructor extends Function {
	readonly prototype: GPUQuerySet;
}

export interface GPUCanvasContext {
	readonly canvas: HTMLCanvasElement | OffscreenCanvas;
	configure(configuration: GPUCanvasConfiguration): void;
	unconfigure(): void;
	getConfiguration?(): GPUCanvasConfiguration | null;
	getCurrentTexture(): GPUTexture;
}

export interface GPUCanvasContextConstructor extends Function {
	readonly prototype: GPUCanvasContext;
}

export interface GPUDeviceLostInfo {
	readonly reason: GPUDeviceLostReason;
	readonly message: string;
}

export interface GPUDeviceLostInfoConstructor extends Function {
	readonly prototype: GPUDeviceLostInfo;
}

export interface GPUError {
	readonly message: string;
}

export interface GPUErrorConstructor extends Function {
	readonly prototype: GPUError;
}

export interface GPUValidationError extends GPUError {

}

export interface GPUValidationErrorConstructor extends Function {
	new (message: string): GPUValidationError;
	readonly prototype: GPUValidationError;
}

export interface GPUOutOfMemoryError extends GPUError {

}

export interface GPUOutOfMemoryErrorConstructor extends Function {
	new (message: string): GPUOutOfMemoryError;
	readonly prototype: GPUOutOfMemoryError;
}

export interface GPUInternalError extends GPUError {

}

export interface GPUInternalErrorConstructor extends Function {
	new (message: string): GPUInternalError;
	readonly prototype: GPUInternalError;
}

export interface GPUUncapturedErrorEvent extends Event {
	readonly error: unknown;
}

export interface GPUUncapturedErrorEventConstructor extends Function {
	new (type: string, gpuUncapturedErrorEventInitDict: GPUUncapturedErrorEventInit): GPUUncapturedErrorEvent;
	readonly prototype: GPUUncapturedErrorEvent;
}

export interface QuotaExceededError extends DOMException {
	readonly quota: number | null;
	readonly requested: number | null;
}

export interface QuotaExceededErrorConstructor extends Function {
	new (message?: string, options?: QuotaExceededErrorOptions): QuotaExceededError;
	readonly prototype: QuotaExceededError;
}

export interface DOMException {
	readonly name: string;
	readonly message: string;
	readonly code: number;
}

export interface DOMExceptionConstructor extends Function {
	new (message?: string, name?: string): DOMException;
	readonly prototype: DOMException;
}

export interface MIDIInputMap {
	readonly size: number;
	get(key: string): MIDIInput | undefined;
	has(key: string): boolean;
	entries(): IterableIterator<[string, MIDIInput]>;
	keys(): IterableIterator<string>;
	values(): IterableIterator<MIDIInput>;
}

export interface MIDIInputMapConstructor extends Function {
	readonly prototype: MIDIInputMap;
}

