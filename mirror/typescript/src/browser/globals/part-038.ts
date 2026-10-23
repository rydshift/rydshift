// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { XRAnchor } from "./part-003.ts";
import type { Event, EventTarget } from "./part-008.ts";
import type { DOMPointReadOnly, Gamepad } from "./part-013.ts";
import type { WebGLFramebuffer, WebGLRenderingContext, WebGLTexture } from "./part-033.ts";
import type { WebGL2RenderingContext } from "./part-034.ts";
import type { XRFrame, XRReferenceSpace, XRSession, XRSpace, XRView } from "./part-037.ts";
import type { DOMPointInit } from "./part-042.ts";
import type { XREye, XRHandJoint, XRHandedness, XRInputSourceEventInit, XRInputSourcesChangeEventInit, XRLayerLayout } from "./part-055.ts";
import type { XRPlaneOrientation, XRRayDirectionInit, XRReferenceSpaceEventInit, XRSessionEventInit, XRTargetRayMode, XRVisibilityMaskChangeEventInit, XRWebGLLayerInit } from "./part-056.ts";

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

export interface XRDepthInformation {
	readonly width: number;
	readonly height: number;
	readonly normDepthBufferFromNormView: XRRigidTransform;
	readonly rawValueToMeters: number;
	readonly projectionMatrix?: unknown;
	readonly transform?: XRRigidTransform;
}

export interface XRDepthInformationConstructor extends Function {
	readonly prototype: XRDepthInformation;
}

export interface XRCPUDepthInformation extends XRDepthInformation {
	readonly data: ArrayBuffer;
	getDepthInMeters(x: number, y: number): number;
}

export interface XRCPUDepthInformationConstructor extends Function {
	readonly prototype: XRCPUDepthInformation;
}

export interface XRWebGLDepthInformation extends XRDepthInformation {
	readonly texture: WebGLTexture;
}

export interface XRWebGLDepthInformationConstructor extends Function {
	readonly prototype: XRWebGLDepthInformation;
}

export interface XRHand {
	keys(): IterableIterator<XRHandJoint>;
	values(): IterableIterator<XRJointSpace>;
	readonly size: number;
	get(key: XRHandJoint): XRJointSpace;
}

export interface XRHandConstructor extends Function {
	readonly prototype: XRHand;
}

export interface XRJointSpace extends XRSpace {
	readonly jointName: XRHandJoint;
}

export interface XRJointSpaceConstructor extends Function {
	readonly prototype: XRJointSpace;
}

export interface XRJointPose extends XRPose {
	readonly radius: number;
}

export interface XRJointPoseConstructor extends Function {
	readonly prototype: XRJointPose;
}

export interface XRHitTestSource {
	cancel(): void;
}

export interface XRHitTestSourceConstructor extends Function {
	readonly prototype: XRHitTestSource;
}

export interface XRTransientInputHitTestSource {
	cancel(): void;
}

export interface XRTransientInputHitTestSourceConstructor extends Function {
	readonly prototype: XRTransientInputHitTestSource;
}

export interface XRHitTestResult {
	getPose(baseSpace: XRSpace): XRPose | null;
	createAnchor?(): Promise<XRAnchor>;
}

export interface XRHitTestResultConstructor extends Function {
	readonly prototype: XRHitTestResult;
}

export interface XRTransientInputHitTestResult {
	readonly inputSource: XRInputSource;
	readonly results: Iterable<XRHitTestResult>;
}

export interface XRTransientInputHitTestResultConstructor extends Function {
	readonly prototype: XRTransientInputHitTestResult;
}

export interface XRRay {
	readonly origin: DOMPointReadOnly;
	readonly direction: DOMPointReadOnly;
	readonly matrix: unknown;
}

export interface XRRayConstructor extends Function {
	new (origin?: DOMPointInit, direction?: XRRayDirectionInit): XRRay;
	new (transform: XRRigidTransform): XRRay;
	readonly prototype: XRRay;
}

export interface XRLightProbe extends EventTarget {
	readonly probeSpace: XRSpace;
	onreflectionchange: unknown;
}

export interface XRLightProbeConstructor extends Function {
	readonly prototype: XRLightProbe;
}

export interface XRLightEstimate {
	readonly sphericalHarmonicsCoefficients: unknown;
	readonly primaryLightDirection: DOMPointReadOnly;
	readonly primaryLightIntensity: DOMPointReadOnly;
}

export interface XRLightEstimateConstructor extends Function {
	readonly prototype: XRLightEstimate;
}

export interface XRPlane {
	readonly planeSpace: XRSpace;
	readonly polygon: Iterable<DOMPointReadOnly>;
	readonly orientation: XRPlaneOrientation | null;
	readonly lastChangedTime: number;
	readonly semanticLabel: string | null;
}

export interface XRPlaneConstructor extends Function {
	readonly prototype: XRPlane;
}

export interface XRPlaneSet {
	readonly size: number;
	has(value: XRPlane): boolean;
	values(): IterableIterator<XRPlane>;
}

export interface XRPlaneSetConstructor extends Function {
	readonly prototype: XRPlaneSet;
}

export interface XRCompositionLayer extends XRLayer {
	readonly layout: XRLayerLayout;
	blendTextureSourceAlpha: boolean;
	forceMonoPresentation: boolean;
	opacity: number;
	readonly mipLevels: number;
	readonly needsRedraw: boolean;
	destroy(): void;
}

export interface XRCompositionLayerConstructor extends Function {
	readonly prototype: XRCompositionLayer;
}

export interface XRProjectionLayer extends XRCompositionLayer {
	readonly textureWidth: number;
	readonly textureHeight: number;
	readonly textureArrayLength: number;
	readonly ignoreDepthValues: boolean;
	fixedFoveation: number | null;
	deltaPose: XRRigidTransform | null;
}

export interface XRProjectionLayerConstructor extends Function {
	readonly prototype: XRProjectionLayer;
}

export interface XRQuadLayer extends XRCompositionLayer {
	space: XRSpace;
	transform: XRRigidTransform;
	width: number;
	height: number;
	onredraw: unknown;
}

export interface XRQuadLayerConstructor extends Function {
	readonly prototype: XRQuadLayer;
}

export interface XRCylinderLayer extends XRCompositionLayer {
	space: XRSpace;
	transform: XRRigidTransform;
	radius: number;
	centralAngle: number;
	aspectRatio: number;
	onredraw: unknown;
}

export interface XRCylinderLayerConstructor extends Function {
	readonly prototype: XRCylinderLayer;
}

export interface XREquirectLayer extends XRCompositionLayer {
	space: XRSpace;
	transform: XRRigidTransform;
	radius: number;
	centralHorizontalAngle: number;
	upperVerticalAngle: number;
	lowerVerticalAngle: number;
	onredraw: unknown;
}

export interface XREquirectLayerConstructor extends Function {
	readonly prototype: XREquirectLayer;
}

export interface XRCubeLayer extends XRCompositionLayer {
	space: XRSpace;
	orientation: DOMPointReadOnly;
	onredraw: unknown;
}

export interface XRCubeLayerConstructor extends Function {
	readonly prototype: XRCubeLayer;
}

