//! Covers: fixtures::unpin_projected_fields.
//! A value pinned and taken back out, `Pin::new` and `Pin::get_mut` asking that its type is
//! `Unpin`, whose field is an associated type an impl gives through a parameter it binds only by
//! an associated type's equality, as reqwest's response future holds tower-http's: the builtin
//! `Unpin` of the type lists that field normalized through the impl.

use std::pin::Pin;

trait Service<Request> {
    type Response;
    type Future;

    fn call(&self, request: Request) -> Self::Future;
}

struct Response<Body>(Body);

struct Inner;

impl Service<u8> for Inner {
    type Response = Response<u16>;
    type Future = Response<u16>;

    fn call(&self, request: u8) -> Response<u16> {
        Response(u16::from(request) * 3)
    }
}

struct Ready<Body>(Body);

struct Follow<S>(S);

/// `Body` is bound only by what `S` answers.
impl<S, Body> Service<u8> for Follow<S>
where
    S: Service<u8, Response = Response<Body>, Future = Response<Body>>,
{
    type Response = Body;
    type Future = Ready<Body>;

    fn call(&self, request: u8) -> Ready<Body> {
        let Response(body) = self.0.call(request);
        Ready(body)
    }
}

type Layered = <Follow<Inner> as Service<u8>>::Future;

enum Pending {
    Waiting(Layered),
    Done,
}

/// What `pending` holds, read through a pin of it that `Pin::get_mut` takes back.
fn taken(pending: &mut Pending) -> String {
    match Pin::new(pending).get_mut() {
        Pending::Waiting(Ready(body)) => format!("ready {body}"),
        Pending::Done => "done".to_string(),
    }
}

pub fn main() {
    let mut waiting = Pending::Waiting(Follow(Inner).call(14));
    println!("{}", taken(&mut waiting));
    let mut done = Pending::Done;
    println!("{}", taken(&mut done));
}
