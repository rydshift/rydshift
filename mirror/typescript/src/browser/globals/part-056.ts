// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { XRReferenceSpace, XRSession, XRSpace } from "./part-037.ts";
import type { XRLayer, XRRay, XRRigidTransform, XRWebGLLayer } from "./part-038.ts";
import type { XRDOMOverlayInit, XRDepthStateInit, XREye, XRHitTestTrackableType, XRLayerLayout } from "./part-055.ts";

export interface XRLightProbeInit {
	reflectionFormat?: XRReflectionFormat;
}

export type XRPlaneOrientation = "horizontal" | "vertical";

export interface XRProjectionLayerInit {
	textureType?: XRTextureType;
	colorFormat?: number;
	depthFormat?: number;
	scaleFactor?: number;
	clearOnAccess?: boolean;
}

export interface XRQuadLayerInit {
	space: XRSpace;
	textureType?: XRTextureType;
	colorFormat?: number;
	depthFormat?: number | null;
	mipLevels?: number;
	viewPixelWidth: number;
	viewPixelHeight: number;
	layout?: XRLayerLayout;
	isStatic?: boolean;
	clearOnAccess?: boolean;
	transform?: XRRigidTransform | null;
	width?: number;
	height?: number;
}

export interface XRRayDirectionInit {
	x?: number;
	y?: number;
	z?: number;
	w?: number;
}

export interface XRReferenceSpaceEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	referenceSpace: XRReferenceSpace;
	transform?: XRRigidTransform | null;
}

export type XRReferenceSpaceType = "viewer" | "local" | "local-floor" | "bounded-floor" | "unbounded";

export type XRReflectionFormat = "srgba8" | "rgba16f";

export interface XRRenderStateInit {
	depthNear?: number;
	depthFar?: number;
	passthroughFullyObscured?: boolean;
	inlineVerticalFieldOfView?: number;
	baseLayer?: XRWebGLLayer | null;
	layers?: Iterable<XRLayer> | null;
}

export interface XRSessionEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	session: XRSession;
}

export interface XRSessionInit {
	requiredFeatures?: Iterable<string>;
	optionalFeatures?: Iterable<string>;
	depthSensing?: XRDepthStateInit;
	domOverlay?: XRDOMOverlayInit | null;
}

export type XRSessionMode = "inline" | "immersive-vr" | "immersive-ar";

export type XRTargetRayMode = "gaze" | "tracked-pointer" | "screen" | "transient-pointer";

export type XRTextureType = "texture" | "texture-array";

export interface XRTransientInputHitTestOptionsInit {
	profile: string;
	entityTypes?: Iterable<XRHitTestTrackableType>;
	offsetRay?: XRRay;
}

export interface XRVisibilityMaskChangeEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	session: XRSession;
	eye: XREye;
	index: number;
	vertices: unknown;
	indices: unknown;
}

export type XRVisibilityState = "visible" | "visible-blurred" | "hidden";

export interface XRWebGLLayerInit {
	antialias?: boolean;
	depth?: boolean;
	stencil?: boolean;
	alpha?: boolean;
	ignoreDepthValues?: boolean;
	framebufferScaleFactor?: number;
}

