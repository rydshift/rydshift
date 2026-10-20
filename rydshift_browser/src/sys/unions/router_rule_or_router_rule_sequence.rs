// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `RouterRuleOrRouterRuleSequence` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum RouterRuleOrRouterRuleSequence {
    RouterRule(Box<RouterRule>),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Array"))]
    RouterRuleSequence(Vec<RouterRule>),
}

impl From<RouterRule> for RouterRuleOrRouterRuleSequence {
    fn from(value: RouterRule) -> Self {
        RouterRuleOrRouterRuleSequence::RouterRule(Box::new(value))
    }
}

impl From<Vec<RouterRule>> for RouterRuleOrRouterRuleSequence {
    fn from(value: Vec<RouterRule>) -> Self {
        RouterRuleOrRouterRuleSequence::RouterRuleSequence(value)
    }
}

/// One of the platform's types the union `ClientOrServiceWorkerOrMessagePort` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum ClientOrServiceWorkerOrMessagePort {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Client"))]
    Client(Client),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "ServiceWorker"))]
    ServiceWorker(ServiceWorker),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "MessagePort"))]
    MessagePort(MessagePort),
}

impl From<Client> for ClientOrServiceWorkerOrMessagePort {
    fn from(value: Client) -> Self {
        ClientOrServiceWorkerOrMessagePort::Client(value)
    }
}

impl From<ServiceWorker> for ClientOrServiceWorkerOrMessagePort {
    fn from(value: ServiceWorker) -> Self {
        ClientOrServiceWorkerOrMessagePort::ServiceWorker(value)
    }
}

impl From<MessagePort> for ClientOrServiceWorkerOrMessagePort {
    fn from(value: MessagePort) -> Self {
        ClientOrServiceWorkerOrMessagePort::MessagePort(value)
    }
}

/// One of the platform's types the union `ObserverUnion` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum ObserverUnion {
    ObservableSubscriptionCallback(JsFunction),
    SubscriptionObserver(Box<SubscriptionObserver>),
}

impl From<JsFunction> for ObserverUnion {
    fn from(value: JsFunction) -> Self {
        ObserverUnion::ObservableSubscriptionCallback(value)
    }
}

impl From<SubscriptionObserver> for ObserverUnion {
    fn from(value: SubscriptionObserver) -> Self {
        ObserverUnion::SubscriptionObserver(Box::new(value))
    }
}

/// One of the platform's types the union `ObservableInspectorUnion` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum ObservableInspectorUnion {
    ObservableSubscriptionCallback(JsFunction),
    ObservableInspector(Box<ObservableInspector>),
}

impl From<JsFunction> for ObservableInspectorUnion {
    fn from(value: JsFunction) -> Self {
        ObservableInspectorUnion::ObservableSubscriptionCallback(value)
    }
}

impl From<ObservableInspector> for ObservableInspectorUnion {
    fn from(value: ObservableInspector) -> Self {
        ObservableInspectorUnion::ObservableInspector(Box::new(value))
    }
}

/// One of the platform's types the union `BlobOrMediaSource` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum BlobOrMediaSource {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Blob"))]
    Blob(Blob),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "MediaSource"))]
    MediaSource(MediaSource),
}

impl From<Blob> for BlobOrMediaSource {
    fn from(value: Blob) -> Self {
        BlobOrMediaSource::Blob(value)
    }
}

impl From<MediaSource> for BlobOrMediaSource {
    fn from(value: MediaSource) -> Self {
        BlobOrMediaSource::MediaSource(value)
    }
}

/// One of the platform's types the union `StringOrSharedWorkerOptions` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum StringOrSharedWorkerOptions {
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
    SharedWorkerOptions(Box<SharedWorkerOptions>),
}

impl From<String> for StringOrSharedWorkerOptions {
    fn from(value: String) -> Self {
        StringOrSharedWorkerOptions::String(value)
    }
}

impl From<&str> for StringOrSharedWorkerOptions {
    fn from(value: &str) -> Self {
        StringOrSharedWorkerOptions::String(value.to_string())
    }
}

impl From<SharedWorkerOptions> for StringOrSharedWorkerOptions {
    fn from(value: SharedWorkerOptions) -> Self {
        StringOrSharedWorkerOptions::SharedWorkerOptions(Box::new(value))
    }
}
