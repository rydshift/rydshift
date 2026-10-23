// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { EventTarget } from "./part-008.ts";
import type { HTMLImageElement } from "./part-015.ts";
import type { HTMLVideoElement } from "./part-016.ts";
import type { HTMLCanvasElement, OffscreenCanvas } from "./part-018.ts";
import type { ImageBitmap, ImageData } from "./part-021.ts";
import type { VideoFrame } from "./part-032.ts";
import type { WebGLActiveInfo, WebGLBuffer, WebGLFramebuffer, WebGLProgram, WebGLQuery, WebGLRenderbuffer, WebGLSampler, WebGLShader, WebGLShaderPrecisionFormat, WebGLSync, WebGLTexture, WebGLTransformFeedback, WebGLUniformLocation, WebGLVertexArrayObject } from "./part-033.ts";
import type { GPUBindGroup, GPUBindGroupLayout, GPUBuffer, GPUCommandEncoder, GPUComputePipeline, GPUDeviceLostInfo, GPUExternalTexture, GPUPipelineLayout, GPUQuerySet, GPUQueue, GPURenderBundleEncoder, GPURenderPipeline, GPUSampler, GPUShaderModule, GPUTexture } from "./part-035.ts";
import type { GPUBindGroupDescriptor } from "./part-043.ts";
import type { GPUBindGroupLayoutDescriptor, GPUBufferDescriptor, GPUCommandEncoderDescriptor, GPUComputePipelineDescriptor, GPUDeviceDescriptor, GPUErrorFilter, GPUExternalTextureDescriptor, GPUPipelineLayoutDescriptor, GPUQuerySetDescriptor, GPURenderBundleEncoderDescriptor, GPURenderPipelineDescriptor, GPURequestAdapterOptions, GPUSamplerDescriptor } from "./part-044.ts";
import type { GPUShaderModuleDescriptor, GPUTextureDescriptor, GPUTextureFormat } from "./part-045.ts";
import type { PredefinedColorSpace } from "./part-050.ts";
import type { WebGLContextAttributes } from "./part-055.ts";

export interface WebGL2RenderingContext {
	readonly canvas: HTMLCanvasElement | OffscreenCanvas;
	readonly drawingBufferWidth: number;
	readonly drawingBufferHeight: number;
	readonly drawingBufferFormat?: number;
	drawingBufferColorSpace?: PredefinedColorSpace;
	unpackColorSpace?: PredefinedColorSpace;
	getContextAttributes(): WebGLContextAttributes | null;
	isContextLost(): boolean;
	getSupportedExtensions(): Iterable<string> | null;
	getExtension(name: string): unknown;
	drawingBufferStorage?(sizedFormat: number, width: number, height: number): void;
	activeTexture(texture: number): void;
	attachShader(program: WebGLProgram, shader: WebGLShader): void;
	bindAttribLocation(program: WebGLProgram, index: number, name: string): void;
	bindBuffer(target: number, buffer: WebGLBuffer | null): void;
	bindFramebuffer(target: number, framebuffer: WebGLFramebuffer | null): void;
	bindRenderbuffer(target: number, renderbuffer: WebGLRenderbuffer | null): void;
	bindTexture(target: number, texture: WebGLTexture | null): void;
	blendColor(red: number, green: number, blue: number, alpha: number): void;
	blendEquation(mode: number): void;
	blendEquationSeparate(modeRGB: number, modeAlpha: number): void;
	blendFunc(sfactor: number, dfactor: number): void;
	blendFuncSeparate(srcRGB: number, dstRGB: number, srcAlpha: number, dstAlpha: number): void;
	checkFramebufferStatus(target: number): number;
	clear(mask: number): void;
	clearColor(red: number, green: number, blue: number, alpha: number): void;
	clearDepth(depth: number): void;
	clearStencil(s: number): void;
	colorMask(red: boolean, green: boolean, blue: boolean, alpha: boolean): void;
	compileShader(shader: WebGLShader): void;
	copyTexImage2D(target: number, level: number, internalformat: number, x: number, y: number, width: number, height: number, border: number): void;
	copyTexSubImage2D(target: number, level: number, xoffset: number, yoffset: number, x: number, y: number, width: number, height: number): void;
	createBuffer(): WebGLBuffer;
	createFramebuffer(): WebGLFramebuffer;
	createProgram(): WebGLProgram;
	createRenderbuffer(): WebGLRenderbuffer;
	createShader(type: number): WebGLShader | null;
	createTexture(): WebGLTexture;
	cullFace(mode: number): void;
	deleteBuffer(buffer: WebGLBuffer | null): void;
	deleteFramebuffer(framebuffer: WebGLFramebuffer | null): void;
	deleteProgram(program: WebGLProgram | null): void;
	deleteRenderbuffer(renderbuffer: WebGLRenderbuffer | null): void;
	deleteShader(shader: WebGLShader | null): void;
	deleteTexture(texture: WebGLTexture | null): void;
	depthFunc(func: number): void;
	depthMask(flag: boolean): void;
	depthRange(zNear: number, zFar: number): void;
	detachShader(program: WebGLProgram, shader: WebGLShader): void;
	disable(cap: number): void;
	disableVertexAttribArray(index: number): void;
	drawArrays(mode: number, first: number, count: number): void;
	drawElements(mode: number, count: number, type: number, offset: number): void;
	enable(cap: number): void;
	enableVertexAttribArray(index: number): void;
	finish(): void;
	flush(): void;
	framebufferRenderbuffer(target: number, attachment: number, renderbuffertarget: number, renderbuffer: WebGLRenderbuffer | null): void;
	framebufferTexture2D(target: number, attachment: number, textarget: number, texture: WebGLTexture | null, level: number): void;
	frontFace(mode: number): void;
	generateMipmap(target: number): void;
	getActiveAttrib(program: WebGLProgram, index: number): WebGLActiveInfo | null;
	getActiveUniform(program: WebGLProgram, index: number): WebGLActiveInfo | null;
	getAttachedShaders(program: WebGLProgram): Iterable<WebGLShader> | null;
	getAttribLocation(program: WebGLProgram, name: string): number;
	getBufferParameter(target: number, pname: number): unknown;
	getParameter(pname: number): unknown;
	getError(): number;
	getFramebufferAttachmentParameter(target: number, attachment: number, pname: number): unknown;
	getProgramParameter(program: WebGLProgram, pname: number): unknown;
	getProgramInfoLog(program: WebGLProgram): string | null;
	getRenderbufferParameter(target: number, pname: number): unknown;
	getShaderParameter(shader: WebGLShader, pname: number): unknown;
	getShaderPrecisionFormat(shadertype: number, precisiontype: number): WebGLShaderPrecisionFormat | null;
	getShaderInfoLog(shader: WebGLShader): string | null;
	getShaderSource(shader: WebGLShader): string | null;
	getTexParameter(target: number, pname: number): unknown;
	getUniform(program: WebGLProgram, location: WebGLUniformLocation): unknown;
	getUniformLocation(program: WebGLProgram, name: string): WebGLUniformLocation | null;
	getVertexAttrib(index: number, pname: number): unknown;
	getVertexAttribOffset(index: number, pname: number): number;
	hint(target: number, mode: number): void;
	isBuffer(buffer: WebGLBuffer | null): boolean;
	isEnabled(cap: number): boolean;
	isFramebuffer(framebuffer: WebGLFramebuffer | null): boolean;
	isProgram(program: WebGLProgram | null): boolean;
	isRenderbuffer(renderbuffer: WebGLRenderbuffer | null): boolean;
	isShader(shader: WebGLShader | null): boolean;
	isTexture(texture: WebGLTexture | null): boolean;
	lineWidth(width: number): void;
	linkProgram(program: WebGLProgram): void;
	pixelStorei(pname: number, param: number): void;
	polygonOffset(factor: number, units: number): void;
	renderbufferStorage(target: number, internalformat: number, width: number, height: number): void;
	sampleCoverage(value: number, invert: boolean): void;
	scissor(x: number, y: number, width: number, height: number): void;
	shaderSource(shader: WebGLShader, source: string): void;
	stencilFunc(func: number, ref: number, mask: number): void;
	stencilFuncSeparate(face: number, func: number, ref: number, mask: number): void;
	stencilMask(mask: number): void;
	stencilMaskSeparate(face: number, mask: number): void;
	stencilOp(fail: number, zfail: number, zpass: number): void;
	stencilOpSeparate(face: number, fail: number, zfail: number, zpass: number): void;
	texParameterf(target: number, pname: number, param: number): void;
	texParameteri(target: number, pname: number, param: number): void;
	uniform1f(location: WebGLUniformLocation | null, x: number): void;
	uniform2f(location: WebGLUniformLocation | null, x: number, y: number): void;
	uniform3f(location: WebGLUniformLocation | null, x: number, y: number, z: number): void;
	uniform4f(location: WebGLUniformLocation | null, x: number, y: number, z: number, w: number): void;
	uniform1i(location: WebGLUniformLocation | null, x: number): void;
	uniform2i(location: WebGLUniformLocation | null, x: number, y: number): void;
	uniform3i(location: WebGLUniformLocation | null, x: number, y: number, z: number): void;
	uniform4i(location: WebGLUniformLocation | null, x: number, y: number, z: number, w: number): void;
	useProgram(program: WebGLProgram | null): void;
	validateProgram(program: WebGLProgram): void;
	vertexAttrib1f(index: number, x: number): void;
	vertexAttrib2f(index: number, x: number, y: number): void;
	vertexAttrib3f(index: number, x: number, y: number, z: number): void;
	vertexAttrib4f(index: number, x: number, y: number, z: number, w: number): void;
	vertexAttrib1fv(index: number, values: unknown | Iterable<number>): void;
	vertexAttrib2fv(index: number, values: unknown | Iterable<number>): void;
	vertexAttrib3fv(index: number, values: unknown | Iterable<number>): void;
	vertexAttrib4fv(index: number, values: unknown | Iterable<number>): void;
	vertexAttribPointer(index: number, size: number, type: number, normalized: boolean, stride: number, offset: number): void;
	viewport(x: number, y: number, width: number, height: number): void;
	makeXRCompatible?(): Promise<void>;
	copyBufferSubData(readTarget: number, writeTarget: number, readOffset: number, writeOffset: number, size: number): void;
	getBufferSubData(target: number, srcByteOffset: number, dstBuffer: ArrayBufferView, dstOffset?: number, length?: number): void;
	blitFramebuffer(srcX0: number, srcY0: number, srcX1: number, srcY1: number, dstX0: number, dstY0: number, dstX1: number, dstY1: number, mask: number, filter: number): void;
	framebufferTextureLayer(target: number, attachment: number, texture: WebGLTexture | null, level: number, layer: number): void;
	invalidateFramebuffer(target: number, attachments: Iterable<number>): void;
	invalidateSubFramebuffer(target: number, attachments: Iterable<number>, x: number, y: number, width: number, height: number): void;
	readBuffer(src: number): void;
	getInternalformatParameter(target: number, internalformat: number, pname: number): unknown;
	renderbufferStorageMultisample(target: number, samples: number, internalformat: number, width: number, height: number): void;
	texStorage2D(target: number, levels: number, internalformat: number, width: number, height: number): void;
	texStorage3D(target: number, levels: number, internalformat: number, width: number, height: number, depth: number): void;
	texImage3D(target: number, level: number, internalformat: number, width: number, height: number, depth: number, border: number, format: number, type: number, pboOffset: number): void;
	texImage3D(target: number, level: number, internalformat: number, width: number, height: number, depth: number, border: number, format: number, type: number, source: ImageBitmap | ImageData | HTMLImageElement | HTMLCanvasElement | HTMLVideoElement | OffscreenCanvas | VideoFrame): void;
	texImage3D(target: number, level: number, internalformat: number, width: number, height: number, depth: number, border: number, format: number, type: number, srcData: ArrayBufferView | null): void;
	texImage3D(target: number, level: number, internalformat: number, width: number, height: number, depth: number, border: number, format: number, type: number, srcData: ArrayBufferView, srcOffset: number): void;
	texSubImage3D(target: number, level: number, xoffset: number, yoffset: number, zoffset: number, width: number, height: number, depth: number, format: number, type: number, pboOffset: number): void;
	texSubImage3D(target: number, level: number, xoffset: number, yoffset: number, zoffset: number, width: number, height: number, depth: number, format: number, type: number, source: ImageBitmap | ImageData | HTMLImageElement | HTMLCanvasElement | HTMLVideoElement | OffscreenCanvas | VideoFrame): void;
	texSubImage3D(target: number, level: number, xoffset: number, yoffset: number, zoffset: number, width: number, height: number, depth: number, format: number, type: number, srcData: ArrayBufferView | null, srcOffset?: number): void;
	copyTexSubImage3D(target: number, level: number, xoffset: number, yoffset: number, zoffset: number, x: number, y: number, width: number, height: number): void;
	compressedTexImage3D(target: number, level: number, internalformat: number, width: number, height: number, depth: number, border: number, imageSize: number, offset: number): void;
	compressedTexImage3D(target: number, level: number, internalformat: number, width: number, height: number, depth: number, border: number, srcData: ArrayBufferView, srcOffset?: number, srcLengthOverride?: number): void;
	compressedTexSubImage3D(target: number, level: number, xoffset: number, yoffset: number, zoffset: number, width: number, height: number, depth: number, format: number, imageSize: number, offset: number): void;
	compressedTexSubImage3D(target: number, level: number, xoffset: number, yoffset: number, zoffset: number, width: number, height: number, depth: number, format: number, srcData: ArrayBufferView, srcOffset?: number, srcLengthOverride?: number): void;
	getFragDataLocation(program: WebGLProgram, name: string): number;
	uniform1ui(location: WebGLUniformLocation | null, v0: number): void;
	uniform2ui(location: WebGLUniformLocation | null, v0: number, v1: number): void;
	uniform3ui(location: WebGLUniformLocation | null, v0: number, v1: number, v2: number): void;
	uniform4ui(location: WebGLUniformLocation | null, v0: number, v1: number, v2: number, v3: number): void;
	uniform1uiv(location: WebGLUniformLocation | null, data: unknown | Iterable<number>, srcOffset?: number, srcLength?: number): void;
	uniform2uiv(location: WebGLUniformLocation | null, data: unknown | Iterable<number>, srcOffset?: number, srcLength?: number): void;
	uniform3uiv(location: WebGLUniformLocation | null, data: unknown | Iterable<number>, srcOffset?: number, srcLength?: number): void;
	uniform4uiv(location: WebGLUniformLocation | null, data: unknown | Iterable<number>, srcOffset?: number, srcLength?: number): void;
	uniformMatrix3x2fv(location: WebGLUniformLocation | null, transpose: boolean, data: unknown | Iterable<number>, srcOffset?: number, srcLength?: number): void;
	uniformMatrix4x2fv(location: WebGLUniformLocation | null, transpose: boolean, data: unknown | Iterable<number>, srcOffset?: number, srcLength?: number): void;
	uniformMatrix2x3fv(location: WebGLUniformLocation | null, transpose: boolean, data: unknown | Iterable<number>, srcOffset?: number, srcLength?: number): void;
	uniformMatrix4x3fv(location: WebGLUniformLocation | null, transpose: boolean, data: unknown | Iterable<number>, srcOffset?: number, srcLength?: number): void;
	uniformMatrix2x4fv(location: WebGLUniformLocation | null, transpose: boolean, data: unknown | Iterable<number>, srcOffset?: number, srcLength?: number): void;
	uniformMatrix3x4fv(location: WebGLUniformLocation | null, transpose: boolean, data: unknown | Iterable<number>, srcOffset?: number, srcLength?: number): void;
	vertexAttribI4i(index: number, x: number, y: number, z: number, w: number): void;
	vertexAttribI4iv(index: number, values: unknown | Iterable<number>): void;
	vertexAttribI4ui(index: number, x: number, y: number, z: number, w: number): void;
	vertexAttribI4uiv(index: number, values: unknown | Iterable<number>): void;
	vertexAttribIPointer(index: number, size: number, type: number, stride: number, offset: number): void;
	vertexAttribDivisor(index: number, divisor: number): void;
	drawArraysInstanced(mode: number, first: number, count: number, instanceCount: number): void;
	drawElementsInstanced(mode: number, count: number, type: number, offset: number, instanceCount: number): void;
	drawRangeElements(mode: number, start: number, end: number, count: number, type: number, offset: number): void;
	drawBuffers(buffers: Iterable<number>): void;
	clearBufferfv(buffer: number, drawbuffer: number, values: unknown | Iterable<number>, srcOffset?: number): void;
	clearBufferiv(buffer: number, drawbuffer: number, values: unknown | Iterable<number>, srcOffset?: number): void;
	clearBufferuiv(buffer: number, drawbuffer: number, values: unknown | Iterable<number>, srcOffset?: number): void;
	clearBufferfi(buffer: number, drawbuffer: number, depth: number, stencil: number): void;
	createQuery(): WebGLQuery;
	deleteQuery(query: WebGLQuery | null): void;
	isQuery(query: WebGLQuery | null): boolean;
	beginQuery(target: number, query: WebGLQuery): void;
	endQuery(target: number): void;
	getQuery(target: number, pname: number): WebGLQuery | null;
	getQueryParameter(query: WebGLQuery, pname: number): unknown;
	createSampler(): WebGLSampler;
	deleteSampler(sampler: WebGLSampler | null): void;
	isSampler(sampler: WebGLSampler | null): boolean;
	bindSampler(unit: number, sampler: WebGLSampler | null): void;
	samplerParameteri(sampler: WebGLSampler, pname: number, param: number): void;
	samplerParameterf(sampler: WebGLSampler, pname: number, param: number): void;
	getSamplerParameter(sampler: WebGLSampler, pname: number): unknown;
	fenceSync(condition: number, flags: number): WebGLSync | null;
	isSync(sync: WebGLSync | null): boolean;
	deleteSync(sync: WebGLSync | null): void;
	clientWaitSync(sync: WebGLSync, flags: number, timeout: number): number;
	waitSync(sync: WebGLSync, flags: number, timeout: number): void;
	getSyncParameter(sync: WebGLSync, pname: number): unknown;
	createTransformFeedback(): WebGLTransformFeedback;
	deleteTransformFeedback(tf: WebGLTransformFeedback | null): void;
	isTransformFeedback(tf: WebGLTransformFeedback | null): boolean;
	bindTransformFeedback(target: number, tf: WebGLTransformFeedback | null): void;
	beginTransformFeedback(primitiveMode: number): void;
	endTransformFeedback(): void;
	transformFeedbackVaryings(program: WebGLProgram, varyings: Iterable<string>, bufferMode: number): void;
	getTransformFeedbackVarying(program: WebGLProgram, index: number): WebGLActiveInfo | null;
	pauseTransformFeedback(): void;
	resumeTransformFeedback(): void;
	bindBufferBase(target: number, index: number, buffer: WebGLBuffer | null): void;
	bindBufferRange(target: number, index: number, buffer: WebGLBuffer | null, offset: number, size: number): void;
	getIndexedParameter(target: number, index: number): unknown;
	getUniformIndices(program: WebGLProgram, uniformNames: Iterable<string>): Iterable<number> | null;
	getActiveUniforms(program: WebGLProgram, uniformIndices: Iterable<number>, pname: number): unknown;
	getUniformBlockIndex(program: WebGLProgram, uniformBlockName: string): number;
	getActiveUniformBlockParameter(program: WebGLProgram, uniformBlockIndex: number, pname: number): unknown;
	getActiveUniformBlockName(program: WebGLProgram, uniformBlockIndex: number): string | null;
	uniformBlockBinding(program: WebGLProgram, uniformBlockIndex: number, uniformBlockBinding: number): void;
	createVertexArray(): WebGLVertexArrayObject;
	deleteVertexArray(vertexArray: WebGLVertexArrayObject | null): void;
	isVertexArray(vertexArray: WebGLVertexArrayObject | null): boolean;
	bindVertexArray(array: WebGLVertexArrayObject | null): void;
	bufferData(target: number, size: number, usage: number): void;
	bufferData(target: number, srcData: ArrayBufferLike | ArrayBufferView | null, usage: number): void;
	bufferData(target: number, srcData: ArrayBufferView, usage: number, srcOffset: number, length?: number): void;
	bufferSubData(target: number, dstByteOffset: number, srcData: ArrayBufferLike | ArrayBufferView): void;
	bufferSubData(target: number, dstByteOffset: number, srcData: ArrayBufferView, srcOffset: number, length?: number): void;
	texImage2D?(target: number, level: number, internalformat: number, width: number, height: number, border: number, format: number, type: number, pixels: ArrayBufferView | null): void;
	texImage2D?(target: number, level: number, internalformat: number, format: number, type: number, source: ImageBitmap | ImageData | HTMLImageElement | HTMLCanvasElement | HTMLVideoElement | OffscreenCanvas | VideoFrame): void;
	texImage2D?(target: number, level: number, internalformat: number, width: number, height: number, border: number, format: number, type: number, pboOffset: number): void;
	texImage2D?(target: number, level: number, internalformat: number, width: number, height: number, border: number, format: number, type: number, source: ImageBitmap | ImageData | HTMLImageElement | HTMLCanvasElement | HTMLVideoElement | OffscreenCanvas | VideoFrame): void;
	texImage2D?(target: number, level: number, internalformat: number, width: number, height: number, border: number, format: number, type: number, srcData: ArrayBufferView, srcOffset: number): void;
	texSubImage2D?(target: number, level: number, xoffset: number, yoffset: number, width: number, height: number, format: number, type: number, pixels: ArrayBufferView | null): void;
	texSubImage2D?(target: number, level: number, xoffset: number, yoffset: number, format: number, type: number, source: ImageBitmap | ImageData | HTMLImageElement | HTMLCanvasElement | HTMLVideoElement | OffscreenCanvas | VideoFrame): void;
	texSubImage2D?(target: number, level: number, xoffset: number, yoffset: number, width: number, height: number, format: number, type: number, pboOffset: number): void;
	texSubImage2D?(target: number, level: number, xoffset: number, yoffset: number, width: number, height: number, format: number, type: number, source: ImageBitmap | ImageData | HTMLImageElement | HTMLCanvasElement | HTMLVideoElement | OffscreenCanvas | VideoFrame): void;
	texSubImage2D?(target: number, level: number, xoffset: number, yoffset: number, width: number, height: number, format: number, type: number, srcData: ArrayBufferView, srcOffset: number): void;
	compressedTexImage2D(target: number, level: number, internalformat: number, width: number, height: number, border: number, imageSize: number, offset: number): void;
	compressedTexImage2D(target: number, level: number, internalformat: number, width: number, height: number, border: number, srcData: ArrayBufferView, srcOffset?: number, srcLengthOverride?: number): void;
	compressedTexSubImage2D(target: number, level: number, xoffset: number, yoffset: number, width: number, height: number, format: number, imageSize: number, offset: number): void;
	compressedTexSubImage2D(target: number, level: number, xoffset: number, yoffset: number, width: number, height: number, format: number, srcData: ArrayBufferView, srcOffset?: number, srcLengthOverride?: number): void;
	uniform1fv(location: WebGLUniformLocation | null, data: unknown | Iterable<number>, srcOffset?: number, srcLength?: number): void;
	uniform2fv(location: WebGLUniformLocation | null, data: unknown | Iterable<number>, srcOffset?: number, srcLength?: number): void;
	uniform3fv(location: WebGLUniformLocation | null, data: unknown | Iterable<number>, srcOffset?: number, srcLength?: number): void;
	uniform4fv(location: WebGLUniformLocation | null, data: unknown | Iterable<number>, srcOffset?: number, srcLength?: number): void;
	uniform1iv(location: WebGLUniformLocation | null, data: unknown | Iterable<number>, srcOffset?: number, srcLength?: number): void;
	uniform2iv(location: WebGLUniformLocation | null, data: unknown | Iterable<number>, srcOffset?: number, srcLength?: number): void;
	uniform3iv(location: WebGLUniformLocation | null, data: unknown | Iterable<number>, srcOffset?: number, srcLength?: number): void;
	uniform4iv(location: WebGLUniformLocation | null, data: unknown | Iterable<number>, srcOffset?: number, srcLength?: number): void;
	uniformMatrix2fv(location: WebGLUniformLocation | null, transpose: boolean, data: unknown | Iterable<number>, srcOffset?: number, srcLength?: number): void;
	uniformMatrix3fv(location: WebGLUniformLocation | null, transpose: boolean, data: unknown | Iterable<number>, srcOffset?: number, srcLength?: number): void;
	uniformMatrix4fv(location: WebGLUniformLocation | null, transpose: boolean, data: unknown | Iterable<number>, srcOffset?: number, srcLength?: number): void;
	readPixels(x: number, y: number, width: number, height: number, format: number, type: number, dstData: ArrayBufferView | null): void;
	readPixels(x: number, y: number, width: number, height: number, format: number, type: number, offset: number): void;
	readPixels(x: number, y: number, width: number, height: number, format: number, type: number, dstData: ArrayBufferView, dstOffset: number): void;
}

export interface WebGL2RenderingContextConstructor extends Function {
	readonly prototype: WebGL2RenderingContext;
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

