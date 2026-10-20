// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { ReadableStream } from "./part-003.ts";
import type { WebGLQuery, WebGLSampler, WebGLSync, WebGLTransformFeedback, WebGLVertexArrayObject } from "./part-015.ts";
import type { WebGLActiveInfo, WebGLBuffer, WebGLFramebuffer, WebGLProgram, WebGLRenderbuffer, WebGLShader, WebGLShaderPrecisionFormat, WebGLTexture, WebGLUniformLocation } from "./part-020.ts";
import type { EventTarget } from "./part-021.ts";
import type { ExtendableEvent } from "./part-025.ts";
import type { VideoFrame } from "./part-027.ts";
import type { HTMLImageElement, HTMLVideoElement } from "./part-029.ts";
import type { HTMLCanvasElement } from "./part-031.ts";
import type { OffscreenCanvas } from "./part-032.ts";
import type { ImageBitmap, ImageData } from "./part-034.ts";
import type { URL } from "./part-038.ts";
import type { BlobPropertyBag } from "./part-041.ts";
import type { FilePropertyBag } from "./part-043.ts";
import type { PermissionState } from "./part-049.ts";
import type { PredefinedColorSpace, PushEncryptionKeyName, PushEventInit, PushSubscriptionChangeEventInit, PushSubscriptionJSON, PushSubscriptionOptionsInit } from "./part-050.ts";
import type { WebGLContextAttributes } from "./part-054.ts";

export interface WebGL2RenderingContext {
	makeXRCompatible?(): Promise<void>;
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

export interface WEBGL_multi_draw {
	multiDrawArraysWEBGL(mode: number, firstsList: unknown | Iterable<number>, firstsOffset: number, countsList: unknown | Iterable<number>, countsOffset: number, drawcount: number): void;
	multiDrawElementsWEBGL(mode: number, countsList: unknown | Iterable<number>, countsOffset: number, type: number, offsetsList: unknown | Iterable<number>, offsetsOffset: number, drawcount: number): void;
	multiDrawArraysInstancedWEBGL(mode: number, firstsList: unknown | Iterable<number>, firstsOffset: number, countsList: unknown | Iterable<number>, countsOffset: number, instanceCountsList: unknown | Iterable<number>, instanceCountsOffset: number, drawcount: number): void;
	multiDrawElementsInstancedWEBGL(mode: number, countsList: unknown | Iterable<number>, countsOffset: number, type: number, offsetsList: unknown | Iterable<number>, offsetsOffset: number, instanceCountsList: unknown | Iterable<number>, instanceCountsOffset: number, drawcount: number): void;
}

export interface WEBGL_multi_drawConstructor extends Function {
	readonly prototype: WEBGL_multi_draw;
}

export interface PushManager {
	subscribe(options?: PushSubscriptionOptionsInit): Promise<PushSubscription>;
	getSubscription(): Promise<PushSubscription | null>;
	permissionState(options?: PushSubscriptionOptionsInit): Promise<PermissionState>;
}

export interface PushManagerConstructor extends Function {
	readonly prototype: PushManager;
	readonly supportedContentEncodings?: Iterable<string>;
}

export interface PushSubscriptionOptions {
	readonly userVisibleOnly?: boolean;
	readonly applicationServerKey: ArrayBuffer | null;
}

export interface PushSubscriptionOptionsConstructor extends Function {
	readonly prototype: PushSubscriptionOptions;
}

export interface PushSubscription {
	readonly endpoint: string;
	readonly expirationTime: number | null;
	readonly options: PushSubscriptionOptions;
	getKey(name: PushEncryptionKeyName): ArrayBuffer | null;
	unsubscribe(): Promise<boolean>;
	toJSON(): PushSubscriptionJSON;
}

export interface PushSubscriptionConstructor extends Function {
	readonly prototype: PushSubscription;
}

export interface PushMessageData {
	arrayBuffer(): ArrayBuffer;
	blob(): Blob;
	bytes?(): Uint8Array;
	json(): unknown;
	text(): string;
}

export interface PushMessageDataConstructor extends Function {
	readonly prototype: PushMessageData;
}

export interface PushEvent extends ExtendableEvent {
	readonly data: PushMessageData | null;
	readonly notification?: EventTarget | null;
}

export interface PushEventConstructor extends Function {
	new (type: string, eventInitDict?: PushEventInit): PushEvent;
	readonly prototype: PushEvent;
}

export interface PushSubscriptionChangeEvent extends ExtendableEvent {
	readonly newSubscription: PushSubscription | null;
	readonly oldSubscription: PushSubscription | null;
}

export interface PushSubscriptionChangeEventConstructor extends Function {
	new (type: string, eventInitDict?: PushSubscriptionChangeEventInit): PushSubscriptionChangeEvent;
	readonly prototype: PushSubscriptionChangeEvent;
}

export interface Blob {
	readonly size: number;
	readonly type: string;
	slice(start?: number, end?: number, contentType?: string): Blob;
	stream(): ReadableStream;
	text(): Promise<string>;
	arrayBuffer(): Promise<ArrayBuffer>;
	textStream?(): ReadableStream;
	bytes?(): Promise<Uint8Array>;
}

export interface BlobConstructor extends Function {
	new (blobParts?: Iterable<ArrayBuffer | ArrayBufferView | Blob | string | URL>, options?: BlobPropertyBag): Blob;
	readonly prototype: Blob;
}

export interface File extends Blob {
	readonly name: string;
	readonly lastModified: number;
	readonly webkitRelativePath?: string;
}

export interface FileConstructor extends Function {
	new (fileBits: Iterable<ArrayBuffer | ArrayBufferView | Blob | string | URL>, fileName: string | URL, options?: FilePropertyBag): File;
	readonly prototype: File;
}

export interface FileList {
	item(index: number): File | null;
	readonly length: number;
}

export interface FileListConstructor extends Function {
	readonly prototype: FileList;
}

