//! Feature proofs erased toward the platform and reconstructed toward Rust.

pub enum Absent {}

#[cfg_attr(rydshift, rydshift_tool::web(interface = "RTCPeerConnection"))]
pub struct FeatureOwner {
    absent: Absent,
}

#[cfg_attr(rydshift, rydshift_tool::web(function))]
pub struct JsFunction {
    pub absent: Absent,
}

#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy)]
pub struct Proof {
    detected: (),
}

#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
pub struct Proven {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "proof"))]
    pub proof: Proof,
}

impl FeatureOwner {
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getConfiguration"))]
    pub fn proven(&self) -> Proven {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::web(method = "setConfiguration"))]
    pub fn prove(&self, proven: &Proven) {
        let _ = proven;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::web(runtime = "callback"))]
    pub fn callback(&self, closure: Box<dyn FnMut(Proven)>) -> JsFunction {
        let _ = closure;
        match self.absent {}
    }
}

pub fn is_proven(proven: Proven) -> bool {
    let Proof { detected: () } = proven.proof;
    true
}
