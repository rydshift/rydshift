// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Animation } from "./part-003.ts";
import type { DOMException, XRHitTestResult, XRHitTestSource, XRTransientInputHitTestResult, XRTransientInputHitTestSource } from "./part-005.ts";
import type { XRCamera } from "./part-007.ts";
import type { CSSGroupingRule, CSSRule, CSSStyleDeclaration } from "./part-008.ts";
import type { XRCPUDepthInformation } from "./part-009.ts";
import type { XRAnchor, XRAnchorSet } from "./part-012.ts";
import type { XRLightEstimate, XRLightProbe } from "./part-014.ts";
import type { XRPlaneSet } from "./part-015.ts";
import type { Blob, WebGL2RenderingContext } from "./part-016.ts";
import type { WebGLFramebuffer, WebGLRenderingContext } from "./part-020.ts";
import type { Event, EventTarget } from "./part-021.ts";
import type { DOMPointReadOnly } from "./part-024.ts";
import type { XRHand, XRJointPose, XRJointSpace } from "./part-027.ts";
import type { Gamepad } from "./part-038.ts";
import type { ContentVisibilityAutoStateChangeEventInit, DOMPointInit } from "./part-042.ts";
import type { FunctionParameter } from "./part-043.ts";
import type { XRDOMOverlayState, XRDepthDataFormat, XRDepthType, XRDepthUsage, XREnvironmentBlendMode, XREye, XRHandedness, XRHitTestOptionsInit, XRInputSourceEventInit, XRInputSourcesChangeEventInit, XRInteractionMode, XRLightProbeInit, XRReferenceSpaceEventInit, XRReferenceSpaceType, XRReflectionFormat } from "./part-055.ts";
import type { XRRenderStateInit, XRSessionEventInit, XRSessionInit, XRSessionMode, XRTargetRayMode, XRTransientInputHitTestOptionsInit, XRVisibilityMaskChangeEventInit, XRVisibilityState, XRWebGLLayerInit } from "./part-056.ts";

export interface FileReader extends EventTarget {
	readAsArrayBuffer(blob: Blob): void;
	readAsBinaryString(blob: Blob): void;
	readAsText(blob: Blob, encoding?: string): void;
	readAsDataURL(blob: Blob): void;
	abort(): void;
	readonly readyState: number;
	readonly result: unknown;
	readonly error: DOMException | null;
	onloadstart: unknown;
	onprogress: unknown;
	onload: unknown;
	onabort: unknown;
	onerror: unknown;
	onloadend: unknown;
}

export interface FileReaderConstructor extends Function {
	new (): FileReader;
	readonly prototype: FileReader;
}

export interface FileReaderSync {
	readAsArrayBuffer(blob: Blob): ArrayBuffer;
	readAsBinaryString(blob: Blob): string;
	readAsText(blob: Blob, encoding?: string): string;
	readAsDataURL(blob: Blob): string;
}

export interface FileReaderSyncConstructor extends Function {
	new (): FileReaderSync;
	readonly prototype: FileReaderSync;
}

export interface XRSystem extends EventTarget {
	isSessionSupported(mode: XRSessionMode): Promise<boolean>;
	requestSession(mode: XRSessionMode, options?: XRSessionInit): Promise<XRSession>;
	ondevicechange: unknown;
}

export interface XRSystemConstructor extends Function {
	readonly prototype: XRSystem;
}

export interface XRSession extends EventTarget {
	readonly visibilityState: XRVisibilityState;
	readonly renderState: XRRenderState;
	readonly inputSources: XRInputSourceArray;
	readonly enabledFeatures?: Iterable<string>;
	updateRenderState(state?: XRRenderStateInit): void;
	requestReferenceSpace(type: XRReferenceSpaceType): Promise<XRReferenceSpace>;
	requestAnimationFrame(callback: Function): number;
	cancelAnimationFrame(handle: number): void;
	end(): Promise<void>;
	onend: unknown;
	oninputsourceschange: unknown;
	onselect: unknown;
	onselectstart: unknown;
	onselectend: unknown;
	onsqueeze?: unknown;
	onsqueezestart?: unknown;
	onsqueezeend?: unknown;
	onvisibilitychange: unknown;
	requestHitTestSource?(options: XRHitTestOptionsInit): Promise<XRHitTestSource>;
	requestHitTestSourceForTransientInput?(options: XRTransientInputHitTestOptionsInit): Promise<XRTransientInputHitTestSource>;
	readonly domOverlayState?: XRDOMOverlayState | null;
	readonly depthUsage?: XRDepthUsage;
	readonly depthDataFormat?: XRDepthDataFormat;
	readonly depthType?: XRDepthType | null;
	readonly depthActive?: boolean | null;
	pauseDepthSensing?(): void;
	resumeDepthSensing?(): void;
	requestLightProbe?(options?: XRLightProbeInit): Promise<XRLightProbe>;
	readonly preferredReflectionFormat?: XRReflectionFormat;
	initiateRoomCapture?(): Promise<void>;
	readonly environmentBlendMode?: XREnvironmentBlendMode;
	readonly interactionMode?: XRInteractionMode;
	readonly maxRenderLayers?: number;
}

export interface XRSessionConstructor extends Function {
	readonly prototype: XRSession;
}

export interface XRRenderState {
	readonly depthNear: number;
	readonly depthFar: number;
	readonly inlineVerticalFieldOfView: number | null;
	readonly baseLayer: XRWebGLLayer | null;
	readonly layers?: Iterable<XRLayer>;
}

export interface XRRenderStateConstructor extends Function {
	readonly prototype: XRRenderState;
}

export interface XRFrame {
	readonly session: XRSession;
	getViewerPose(referenceSpace: XRReferenceSpace): XRViewerPose | null;
	getPose(space: XRSpace, baseSpace: XRSpace): XRPose | null;
	getHitTestResults?(hitTestSource: XRHitTestSource): Iterable<XRHitTestResult>;
	getHitTestResultsForTransientInput?(hitTestSource: XRTransientInputHitTestSource): Iterable<XRTransientInputHitTestResult>;
	getDepthInformation?(view: XRView): XRCPUDepthInformation | null;
	createAnchor?(pose: XRRigidTransform, space: XRSpace): Promise<XRAnchor>;
	readonly trackedAnchors?: XRAnchorSet;
	getLightEstimate?(lightProbe: XRLightProbe): XRLightEstimate | null;
	readonly detectedPlanes?: XRPlaneSet;
	getJointPose?(joint: XRJointSpace, baseSpace: XRSpace): XRJointPose | null;
	fillJointRadii?(jointSpaces: Iterable<XRJointSpace>, radii: unknown): boolean;
	fillPoses?(spaces: Iterable<XRSpace>, baseSpace: XRSpace, transforms: unknown): boolean;
}

export interface XRFrameConstructor extends Function {
	readonly prototype: XRFrame;
}

export interface XRSpace extends EventTarget {

}

export interface XRSpaceConstructor extends Function {
	readonly prototype: XRSpace;
}

export interface XRReferenceSpace extends XRSpace {
	getOffsetReferenceSpace(originOffset: XRRigidTransform): XRReferenceSpace;
	onreset: unknown;
}

export interface XRReferenceSpaceConstructor extends Function {
	readonly prototype: XRReferenceSpace;
}

export interface XRBoundedReferenceSpace extends XRReferenceSpace {
	readonly boundsGeometry: Iterable<DOMPointReadOnly>;
}

export interface XRBoundedReferenceSpaceConstructor extends Function {
	readonly prototype: XRBoundedReferenceSpace;
}

export interface XRView {
	readonly eye: XREye;
	readonly index?: number;
	readonly recommendedViewportScale?: number | null;
	requestViewportScale?(scale: number | null): void;
	readonly camera?: XRCamera | null;
	readonly isFirstPersonObserver?: boolean;
	readonly projectionMatrix: unknown;
	readonly transform: XRRigidTransform;
}

export interface XRViewConstructor extends Function {
	readonly prototype: XRView;
}

export interface XRViewport {
	readonly x: number;
	readonly y: number;
	readonly width: number;
	readonly height: number;
}

export interface XRViewportConstructor extends Function {
	readonly prototype: XRViewport;
}

export interface XRRigidTransform {
	readonly position: DOMPointReadOnly;
	readonly orientation: DOMPointReadOnly;
	readonly matrix: unknown;
	readonly inverse: XRRigidTransform;
}

export interface XRRigidTransformConstructor extends Function {
	new (position?: DOMPointInit, orientation?: DOMPointInit): XRRigidTransform;
	readonly prototype: XRRigidTransform;
}

export interface XRPose {
	readonly transform: XRRigidTransform;
	readonly emulatedPosition: boolean;
}

export interface XRPoseConstructor extends Function {
	readonly prototype: XRPose;
}

export interface XRViewerPose extends XRPose {
	readonly views: Iterable<XRView>;
}

export interface XRViewerPoseConstructor extends Function {
	readonly prototype: XRViewerPose;
}

export interface XRInputSource {
	readonly handedness: XRHandedness;
	readonly targetRayMode: XRTargetRayMode;
	readonly targetRaySpace: XRSpace;
	readonly gripSpace: XRSpace | null;
	readonly profiles: Iterable<string>;
	readonly gamepad: Gamepad | null;
	readonly hand?: XRHand | null;
}

export interface XRInputSourceConstructor extends Function {
	readonly prototype: XRInputSource;
}

export interface XRInputSourceArray {
	values(): IterableIterator<XRInputSource>;
	readonly length: number;
}

export interface XRInputSourceArrayConstructor extends Function {
	readonly prototype: XRInputSourceArray;
}

export interface XRLayer extends EventTarget {

}

export interface XRLayerConstructor extends Function {
	readonly prototype: XRLayer;
}

export interface XRWebGLLayer extends XRLayer {
	readonly antialias: boolean;
	readonly ignoreDepthValues: boolean;
	readonly framebuffer: WebGLFramebuffer | null;
	readonly framebufferWidth: number;
	readonly framebufferHeight: number;
	getViewport(view: XRView): XRViewport | null;
}

export interface XRWebGLLayerConstructor extends Function {
	new (session: XRSession, context: WebGLRenderingContext | WebGL2RenderingContext, layerInit?: XRWebGLLayerInit): XRWebGLLayer;
	readonly prototype: XRWebGLLayer;
	getNativeFramebufferScaleFactor(session: XRSession): number;
}

export interface XRSessionEvent extends Event {
	readonly session: XRSession;
}

export interface XRSessionEventConstructor extends Function {
	new (type: string, eventInitDict: XRSessionEventInit): XRSessionEvent;
	readonly prototype: XRSessionEvent;
}

export interface XRInputSourceEvent extends Event {
	readonly frame: XRFrame;
	readonly inputSource: XRInputSource;
}

export interface XRInputSourceEventConstructor extends Function {
	new (type: string, eventInitDict: XRInputSourceEventInit): XRInputSourceEvent;
	readonly prototype: XRInputSourceEvent;
}

export interface XRInputSourcesChangeEvent extends Event {
	readonly session: XRSession;
	readonly added: Iterable<XRInputSource>;
	readonly removed: Iterable<XRInputSource>;
}

export interface XRInputSourcesChangeEventConstructor extends Function {
	new (type: string, eventInitDict: XRInputSourcesChangeEventInit): XRInputSourcesChangeEvent;
	readonly prototype: XRInputSourcesChangeEvent;
}

export interface XRReferenceSpaceEvent extends Event {
	readonly referenceSpace: XRReferenceSpace;
	readonly transform: XRRigidTransform | null;
}

export interface XRReferenceSpaceEventConstructor extends Function {
	new (type: string, eventInitDict: XRReferenceSpaceEventInit): XRReferenceSpaceEvent;
	readonly prototype: XRReferenceSpaceEvent;
}

export interface XRVisibilityMaskChangeEvent extends Event {
	readonly session: XRSession;
	readonly eye: XREye;
	readonly index: number;
	readonly vertices: unknown;
	readonly indices: unknown;
}

export interface XRVisibilityMaskChangeEventConstructor extends Function {
	new (type: string, eventInitDict: XRVisibilityMaskChangeEventInit): XRVisibilityMaskChangeEvent;
	readonly prototype: XRVisibilityMaskChangeEvent;
}

export interface ContentVisibilityAutoStateChangeEvent extends Event {
	readonly skipped: boolean;
}

export interface ContentVisibilityAutoStateChangeEventConstructor extends Function {
	new (type: string, eventInitDict?: ContentVisibilityAutoStateChangeEventInit): ContentVisibilityAutoStateChangeEvent;
	readonly prototype: ContentVisibilityAutoStateChangeEvent;
}

export interface CSSAnimation extends Animation {
	readonly animationName: string;
}

export interface CSSAnimationConstructor extends Function {
	readonly prototype: CSSAnimation;
}

export interface OES_texture_half_float_linear {

}

export interface OES_texture_half_float_linearConstructor extends Function {
	readonly prototype: OES_texture_half_float_linear;
}

export interface EXT_blend_minmax {

}

export interface EXT_blend_minmaxConstructor extends Function {
	readonly prototype: EXT_blend_minmax;
}

export interface CSSFunctionRule extends CSSGroupingRule {
	readonly name: string;
	getParameters(): Iterable<FunctionParameter>;
	readonly returnType: string;
}

export interface CSSFunctionRuleConstructor extends Function {
	readonly prototype: CSSFunctionRule;
}

export interface CSSFunctionDescriptors extends CSSStyleDeclaration {
	result: string;
}

export interface CSSFunctionDescriptorsConstructor extends Function {
	readonly prototype: CSSFunctionDescriptors;
}

export interface CSSFunctionDeclarations extends CSSRule {
	readonly style: CSSFunctionDescriptors;
}

export interface CSSFunctionDeclarationsConstructor extends Function {
	readonly prototype: CSSFunctionDeclarations;
}

export interface AnimationTrigger {

}

export interface AnimationTriggerConstructor extends Function {
	readonly prototype: AnimationTrigger;
}

