// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Blob } from "./part-000.ts";
import type { Event, EventTarget } from "./part-008.ts";
import type { MediaStream, MediaStreamTrack } from "./part-024.ts";
import type { URL } from "./part-029.ts";
import type { MIDIInputMap } from "./part-035.ts";
import type { RTCStatsReport } from "./part-037.ts";
import type { BinaryType } from "./part-041.ts";
import type { MIDIConnectionEventInit, MIDIMessageEventInit, MIDIPortConnectionState, MIDIPortDeviceState, MIDIPortType } from "./part-047.ts";
import type { RTCAnswerOptions, RTCConfiguration, RTCDTMFToneChangeEventInit, RTCDataChannelEventInit, RTCDataChannelInit, RTCDataChannelState, RTCDtlsFingerprint, RTCDtlsTransportState, RTCIceCandidateInit, RTCIceCandidateType, RTCIceComponent, RTCIceConnectionState, RTCIceGathererState, RTCIceGatheringState, RTCIceParameters, RTCIceProtocol, RTCIceRole, RTCIceServerTransportProtocol, RTCIceTcpCandidateType, RTCIceTransportState, RTCIdentityProviderOptions, RTCLocalIceCandidateInit, RTCLocalSessionDescriptionInit, RTCOfferOptions, RTCPeerConnectionIceErrorEventInit, RTCPeerConnectionIceEventInit, RTCPeerConnectionState, RTCPriorityType, RTCRtpCapabilities, RTCRtpCodec, RTCRtpContributingSource, RTCRtpReceiveParameters, RTCRtpSendParameters, RTCRtpSynchronizationSource, RTCRtpTransceiverDirection, RTCRtpTransceiverInit } from "./part-051.ts";
import type { RTCSctpTransportState, RTCSdpType, RTCSessionDescriptionInit, RTCSetParameterOptions, RTCSignalingState, RTCTrackEventInit } from "./part-052.ts";

export interface MIDIOutputMap {
	readonly size: number;
	get(key: string): MIDIOutput | undefined;
	has(key: string): boolean;
	entries(): IterableIterator<[string, MIDIOutput]>;
	keys(): IterableIterator<string>;
	values(): IterableIterator<MIDIOutput>;
}

export interface MIDIOutputMapConstructor extends Function {
	readonly prototype: MIDIOutputMap;
}

export interface MIDIAccess extends EventTarget {
	readonly inputs: MIDIInputMap;
	readonly outputs: MIDIOutputMap;
	onstatechange?: unknown;
	readonly sysexEnabled: boolean;
}

export interface MIDIAccessConstructor extends Function {
	readonly prototype: MIDIAccess;
}

export interface MIDIPort extends EventTarget {
	readonly id: string;
	readonly manufacturer: string | null;
	readonly name: string | null;
	readonly type: MIDIPortType;
	readonly version: string | null;
	readonly state: MIDIPortDeviceState;
	readonly connection: MIDIPortConnectionState;
	onstatechange: unknown;
	open(): Promise<MIDIPort>;
	close(): Promise<MIDIPort>;
}

export interface MIDIPortConstructor extends Function {
	readonly prototype: MIDIPort;
}

export interface MIDIInput extends MIDIPort {
	onmidimessage: unknown;
}

export interface MIDIInputConstructor extends Function {
	readonly prototype: MIDIInput;
}

export interface MIDIOutput extends MIDIPort {
	send(data: Iterable<number>, timestamp?: number): void;
	clear?(): void;
}

export interface MIDIOutputConstructor extends Function {
	readonly prototype: MIDIOutput;
}

export interface MIDIMessageEvent extends Event {
	readonly data: Uint8Array | null;
}

export interface MIDIMessageEventConstructor extends Function {
	new (type: string, eventInitDict?: MIDIMessageEventInit): MIDIMessageEvent;
	readonly prototype: MIDIMessageEvent;
}

export interface MIDIConnectionEvent extends Event {
	readonly port: MIDIPort | null;
}

export interface MIDIConnectionEventConstructor extends Function {
	new (type: string, eventInitDict?: MIDIConnectionEventInit): MIDIConnectionEvent;
	readonly prototype: MIDIConnectionEvent;
}

export interface RTCPeerConnection extends EventTarget {
	createOffer(options?: RTCOfferOptions): Promise<RTCSessionDescriptionInit>;
	createOffer(successCallback: Function, failureCallback: Function, options?: RTCOfferOptions): Promise<void>;
	createAnswer(options?: RTCAnswerOptions): Promise<RTCSessionDescriptionInit>;
	createAnswer(successCallback: Function, failureCallback: Function): Promise<void>;
	setLocalDescription(description?: RTCLocalSessionDescriptionInit): Promise<void>;
	setLocalDescription(description: RTCLocalSessionDescriptionInit, successCallback: Function, failureCallback: Function): Promise<void>;
	readonly localDescription: RTCSessionDescription | null;
	readonly currentLocalDescription: RTCSessionDescription | null;
	readonly pendingLocalDescription: RTCSessionDescription | null;
	setRemoteDescription(description: RTCSessionDescriptionInit): Promise<void>;
	setRemoteDescription(description: RTCSessionDescriptionInit, successCallback: Function, failureCallback: Function): Promise<void>;
	readonly remoteDescription: RTCSessionDescription | null;
	readonly currentRemoteDescription: RTCSessionDescription | null;
	readonly pendingRemoteDescription: RTCSessionDescription | null;
	addIceCandidate(candidate?: RTCIceCandidateInit): Promise<void>;
	addIceCandidate(candidate: RTCIceCandidateInit, successCallback: Function, failureCallback: Function): Promise<void>;
	readonly signalingState: RTCSignalingState;
	readonly iceGatheringState: RTCIceGatheringState;
	readonly iceConnectionState: RTCIceConnectionState;
	readonly connectionState: RTCPeerConnectionState;
	readonly canTrickleIceCandidates: boolean | null;
	restartIce(): void;
	getConfiguration(): RTCConfiguration;
	setConfiguration(configuration?: RTCConfiguration): void;
	close(): void;
	onnegotiationneeded: unknown;
	onicecandidate: unknown;
	onicecandidateerror?: unknown;
	onsignalingstatechange: unknown;
	oniceconnectionstatechange: unknown;
	onicegatheringstatechange: unknown;
	onconnectionstatechange: unknown;
	getSenders(): Iterable<RTCRtpSender>;
	getReceivers(): Iterable<RTCRtpReceiver>;
	getTransceivers(): Iterable<RTCRtpTransceiver>;
	addTrack(track: MediaStreamTrack, ...streams: MediaStream[]): RTCRtpSender;
	removeTrack(sender: RTCRtpSender): void;
	addTransceiver(trackOrKind: MediaStreamTrack | string, init?: RTCRtpTransceiverInit): RTCRtpTransceiver;
	ontrack: unknown;
	readonly sctp: RTCSctpTransport | null;
	createDataChannel(label: string | URL, dataChannelDict?: RTCDataChannelInit): RTCDataChannel;
	ondatachannel: unknown;
	getStats(selector?: MediaStreamTrack | null): Promise<RTCStatsReport>;
	setIdentityProvider?(provider: string, options?: RTCIdentityProviderOptions): void;
	getIdentityAssertion?(): Promise<string>;
	readonly peerIdentity?: Promise<unknown>;
	readonly idpLoginUrl?: string | null;
}

export interface RTCPeerConnectionConstructor extends Function {
	new (configuration?: RTCConfiguration): RTCPeerConnection;
	readonly prototype: RTCPeerConnection;
	generateCertificate(keygenAlgorithm: unknown | string): Promise<RTCCertificate>;
}

export interface RTCSessionDescription {
	readonly type: RTCSdpType;
	readonly sdp: string;
	toJSON(): RTCSessionDescriptionInit;
}

export interface RTCSessionDescriptionConstructor extends Function {
	new (descriptionInitDict: RTCSessionDescriptionInit): RTCSessionDescription;
	readonly prototype: RTCSessionDescription;
}

export interface RTCIceCandidate {
	readonly candidate: string;
	readonly sdpMid: string | null;
	readonly sdpMLineIndex: number | null;
	readonly foundation?: string | null;
	readonly component?: RTCIceComponent | null;
	readonly priority?: number | null;
	readonly address?: string | null;
	readonly protocol?: RTCIceProtocol | null;
	readonly port?: number | null;
	readonly type?: RTCIceCandidateType | null;
	readonly tcpType?: RTCIceTcpCandidateType | null;
	readonly relatedAddress?: string | null;
	readonly relatedPort?: number | null;
	readonly usernameFragment: string | null;
	readonly relayProtocol?: RTCIceServerTransportProtocol | null;
	readonly url?: string | null;
	toJSON(): RTCIceCandidateInit;
}

export interface RTCIceCandidateConstructor extends Function {
	new (candidateInitDict?: RTCLocalIceCandidateInit): RTCIceCandidate;
	readonly prototype: RTCIceCandidate;
}

export interface RTCPeerConnectionIceEvent extends Event {
	readonly candidate: RTCIceCandidate | null;
	readonly url?: string | null;
}

export interface RTCPeerConnectionIceEventConstructor extends Function {
	new (type: string, eventInitDict?: RTCPeerConnectionIceEventInit): RTCPeerConnectionIceEvent;
	readonly prototype: RTCPeerConnectionIceEvent;
}

export interface RTCPeerConnectionIceErrorEvent extends Event {
	readonly address?: string | null;
	readonly port?: number | null;
	readonly url: string;
	readonly errorCode: number;
	readonly errorText: string;
}

export interface RTCPeerConnectionIceErrorEventConstructor extends Function {
	new (type: string, eventInitDict: RTCPeerConnectionIceErrorEventInit): RTCPeerConnectionIceErrorEvent;
	readonly prototype: RTCPeerConnectionIceErrorEvent;
}

export interface RTCCertificate {
	readonly expires: number;
	getFingerprints?(): Iterable<RTCDtlsFingerprint>;
}

export interface RTCCertificateConstructor extends Function {
	readonly prototype: RTCCertificate;
}

export interface RTCRtpSender {
	readonly track: MediaStreamTrack | null;
	readonly transport: RTCDtlsTransport | null;
	setParameters(parameters: RTCRtpSendParameters, setParameterOptions?: RTCSetParameterOptions): Promise<void>;
	getParameters(): RTCRtpSendParameters;
	replaceTrack(withTrack: MediaStreamTrack | null): Promise<void>;
	setStreams(...streams: MediaStream[]): void;
	getStats(): Promise<RTCStatsReport>;
	readonly dtmf: RTCDTMFSender | null;
}

export interface RTCRtpSenderConstructor extends Function {
	readonly prototype: RTCRtpSender;
	getCapabilities(kind: string): RTCRtpCapabilities | null;
}

export interface RTCRtpReceiver {
	readonly track: MediaStreamTrack;
	readonly transport: RTCDtlsTransport | null;
	getParameters?(): RTCRtpReceiveParameters;
	getContributingSources(): Iterable<RTCRtpContributingSource>;
	getSynchronizationSources(): Iterable<RTCRtpSynchronizationSource>;
	getStats(): Promise<RTCStatsReport>;
	jitterBufferTarget?: number | null;
}

export interface RTCRtpReceiverConstructor extends Function {
	readonly prototype: RTCRtpReceiver;
	getCapabilities(kind: string): RTCRtpCapabilities | null;
}

export interface RTCRtpTransceiver {
	readonly mid: string | null;
	readonly sender: RTCRtpSender;
	readonly receiver: RTCRtpReceiver;
	direction: RTCRtpTransceiverDirection;
	readonly currentDirection: RTCRtpTransceiverDirection | null;
	stop(): void;
	setCodecPreferences?(codecs: Iterable<RTCRtpCodec>): void;
}

export interface RTCRtpTransceiverConstructor extends Function {
	readonly prototype: RTCRtpTransceiver;
}

export interface RTCDtlsTransport extends EventTarget {
	readonly iceTransport?: EventTarget;
	readonly state: RTCDtlsTransportState;
	getRemoteCertificates?(): Iterable<ArrayBuffer>;
	onstatechange: unknown;
	onerror?: unknown;
}

export interface RTCDtlsTransportConstructor extends Function {
	readonly prototype: RTCDtlsTransport;
}

export interface RTCIceTransport extends EventTarget {
	readonly role?: RTCIceRole;
	readonly state: RTCIceTransportState;
	readonly gatheringState?: RTCIceGathererState;
	getLocalCandidates?(): Iterable<RTCIceCandidate>;
	getRemoteCandidates?(): Iterable<RTCIceCandidate>;
	getSelectedCandidatePair?(): unknown;
	getLocalParameters?(): RTCIceParameters | null;
	getRemoteParameters?(): RTCIceParameters | null;
	onstatechange?: unknown;
	ongatheringstatechange?: unknown;
	onselectedcandidatepairchange?: unknown;
}

export interface RTCIceTransportConstructor extends Function {
	readonly prototype: RTCIceTransport;
}

export interface RTCIceCandidatePair {
	readonly local: RTCIceCandidate;
	readonly remote: RTCIceCandidate;
}

export interface RTCIceCandidatePairConstructor extends Function {
	readonly prototype: RTCIceCandidatePair;
}

export interface RTCTrackEvent extends Event {
	readonly receiver: RTCRtpReceiver;
	readonly track: MediaStreamTrack;
	readonly streams: Iterable<MediaStream>;
	readonly transceiver: RTCRtpTransceiver;
}

export interface RTCTrackEventConstructor extends Function {
	new (type: string, eventInitDict: RTCTrackEventInit): RTCTrackEvent;
	readonly prototype: RTCTrackEvent;
}

export interface RTCSctpTransport extends EventTarget {
	readonly transport: RTCDtlsTransport;
	readonly state: RTCSctpTransportState;
	readonly maxMessageSize: number | null;
	readonly maxChannels: number | null;
	onstatechange: unknown;
}

export interface RTCSctpTransportConstructor extends Function {
	readonly prototype: RTCSctpTransport;
}

export interface RTCDataChannel extends EventTarget {
	readonly label: string;
	readonly ordered: boolean;
	readonly maxPacketLifeTime: number | null;
	readonly maxRetransmits: number | null;
	readonly protocol: string;
	readonly negotiated: boolean;
	readonly id: number | null;
	readonly readyState: RTCDataChannelState;
	readonly bufferedAmount: number;
	bufferedAmountLowThreshold: number;
	onopen: unknown;
	onbufferedamountlow: unknown;
	onerror: unknown;
	onclosing?: unknown;
	onclose: unknown;
	close(): void;
	onmessage: unknown;
	binaryType: BinaryType;
	send(data: string | URL): void;
	send(data: Blob): void;
	send(data: unknown): void;
	send(data: ArrayBufferView): void;
	readonly priority?: RTCPriorityType;
}

export interface RTCDataChannelConstructor extends Function {
	readonly prototype: RTCDataChannel;
}

export interface RTCDataChannelEvent extends Event {
	readonly channel: RTCDataChannel;
}

export interface RTCDataChannelEventConstructor extends Function {
	new (type: string, eventInitDict: RTCDataChannelEventInit): RTCDataChannelEvent;
	readonly prototype: RTCDataChannelEvent;
}

export interface RTCDTMFSender extends EventTarget {
	insertDTMF(tones: string, duration?: number, interToneGap?: number): void;
	ontonechange: unknown;
	readonly canInsertDTMF?: boolean;
	readonly toneBuffer: string;
}

export interface RTCDTMFSenderConstructor extends Function {
	readonly prototype: RTCDTMFSender;
}

export interface RTCDTMFToneChangeEvent extends Event {
	readonly tone: string;
}

export interface RTCDTMFToneChangeEventConstructor extends Function {
	new (type: string, eventInitDict?: RTCDTMFToneChangeEventInit): RTCDTMFToneChangeEvent;
	readonly prototype: RTCDTMFToneChangeEvent;
}

