// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { GPUBindGroup, GPUBindGroupLayout, GPUBuffer, GPUComputePipeline, GPUTexture } from "./part-001.ts";
import type { PressureRecord } from "./part-003.ts";
import type { RestrictionTarget } from "./part-004.ts";
import type { SVGAnimatedString, SVGElement, SVGStringList } from "./part-018.ts";
import type { Event, EventTarget } from "./part-021.ts";
import type { Element } from "./part-023.ts";
import type { HTMLCanvasElement } from "./part-031.ts";
import type { OffscreenCanvas } from "./part-032.ts";
import type { Window } from "./part-033.ts";
import type { URL } from "./part-038.ts";
import type { MediaStreamTrack } from "./part-039.ts";
import type { DeviceMotionEventInit, DeviceOrientationEventInit } from "./part-042.ts";
import type { GPUCanvasConfiguration, GPUColorDict, GPUCommandBufferDescriptor, GPUComputePassDescriptor, GPUCopyExternalImageDestInfo, GPUCopyExternalImageSourceInfo, GPUDeviceLostReason, GPUExtent3DDict, GPUIndexFormat, GPUQueryType, GPURenderBundleDescriptor, GPURenderPassDescriptor } from "./part-044.ts";
import type { GPUTexelCopyBufferInfo, GPUTexelCopyBufferLayout, GPUTexelCopyTextureInfo, GPUUncapturedErrorEventInit } from "./part-045.ts";
import type { PermissionState } from "./part-049.ts";
import type { PressureObserverOptions, PressureSource, ProfilerInitOptions, ProfilerTrace } from "./part-050.ts";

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

export interface DeviceOrientationEvent extends Event {
	readonly alpha: number | null;
	readonly beta: number | null;
	readonly gamma: number | null;
	readonly absolute?: boolean;
}

export interface DeviceOrientationEventConstructor extends Function {
	new (type: string, eventInitDict?: DeviceOrientationEventInit): DeviceOrientationEvent;
	readonly prototype: DeviceOrientationEvent;
	requestPermission?(absolute?: boolean): Promise<PermissionState>;
}

export interface DeviceMotionEventAcceleration {
	readonly x: number | null;
	readonly y: number | null;
	readonly z: number | null;
}

export interface DeviceMotionEventAccelerationConstructor extends Function {
	readonly prototype: DeviceMotionEventAcceleration;
}

export interface DeviceMotionEventRotationRate {
	readonly alpha: number | null;
	readonly beta: number | null;
	readonly gamma: number | null;
}

export interface DeviceMotionEventRotationRateConstructor extends Function {
	readonly prototype: DeviceMotionEventRotationRate;
}

export interface DeviceMotionEvent extends Event {
	readonly acceleration: unknown;
	readonly accelerationIncludingGravity: unknown;
	readonly rotationRate: unknown;
	readonly interval: number;
}

export interface DeviceMotionEventConstructor extends Function {
	new (type: string, eventInitDict?: DeviceMotionEventInit): DeviceMotionEvent;
	readonly prototype: DeviceMotionEvent;
	requestPermission?(): Promise<PermissionState>;
}

export interface WEBGL_compressed_texture_s3tc_srgb {

}

export interface WEBGL_compressed_texture_s3tc_srgbConstructor extends Function {
	readonly prototype: WEBGL_compressed_texture_s3tc_srgb;
}

export interface CropTarget {

}

export interface CropTargetConstructor extends Function {
	readonly prototype: CropTarget;
	fromElement(element: Element): Promise<CropTarget>;
}

export interface BrowserCaptureMediaStreamTrack extends Omit<MediaStreamTrack, "clone"> {
	cropTo?(cropTarget: CropTarget | null): Promise<void>;
	clone(): BrowserCaptureMediaStreamTrack;
	restrictTo?(RestrictionTarget: RestrictionTarget | null): Promise<void>;
}

export interface BrowserCaptureMediaStreamTrackConstructor extends Function {
	readonly prototype: BrowserCaptureMediaStreamTrack;
}

export interface Profiler extends EventTarget {
	readonly sampleInterval: number;
	readonly stopped: boolean;
	stop(): Promise<ProfilerTrace>;
}

export interface ProfilerConstructor extends Function {
	new (options: ProfilerInitOptions): Profiler;
	readonly prototype: Profiler;
}

export interface TimeEvent extends Event {
	readonly detail: number;
	initTimeEvent(typeArg: string, viewArg?: Window | null, detailArg?: number): void;
}

export interface TimeEventConstructor extends Function {
	readonly prototype: TimeEvent;
}

export interface SVGAnimationElement extends SVGElement {
	readonly targetElement: SVGElement | null;
	getStartTime(): number;
	getCurrentTime(): number;
	getSimpleDuration(): number;
	beginElement(): void;
	beginElementAt(offset: number): void;
	endElement(): void;
	endElementAt(offset: number): void;
	readonly requiredExtensions: SVGStringList;
	readonly systemLanguage: SVGStringList;
}

export interface SVGAnimationElementConstructor extends Function {
	readonly prototype: SVGAnimationElement;
}

export interface SVGAnimateElement extends SVGAnimationElement {

}

export interface SVGAnimateElementConstructor extends Function {
	readonly prototype: SVGAnimateElement;
}

export interface SVGSetElement extends SVGAnimationElement {

}

export interface SVGSetElementConstructor extends Function {
	readonly prototype: SVGSetElement;
}

export interface SVGAnimateMotionElement extends SVGAnimationElement {

}

export interface SVGAnimateMotionElementConstructor extends Function {
	readonly prototype: SVGAnimateMotionElement;
}

export interface SVGMPathElement extends SVGElement {
	readonly href: SVGAnimatedString;
}

export interface SVGMPathElementConstructor extends Function {
	readonly prototype: SVGMPathElement;
}

export interface SVGAnimateTransformElement extends SVGAnimationElement {

}

export interface SVGAnimateTransformElementConstructor extends Function {
	readonly prototype: SVGAnimateTransformElement;
}

export interface PressureObserver {
	observe(source: PressureSource, options?: PressureObserverOptions): Promise<void>;
	unobserve(source: PressureSource): void;
	disconnect(): void;
	takeRecords(): Iterable<PressureRecord>;
}

export interface PressureObserverConstructor extends Function {
	new (callback: Function): PressureObserver;
	readonly prototype: PressureObserver;
	readonly knownSources: Iterable<PressureSource>;
}

