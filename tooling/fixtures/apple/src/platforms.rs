//! What a crate matches on to say what code is for which platform: the `rydshift_platform` cfg of
//! each platform its back end reaches, which a build without rydshift has none of.

pub fn main() {
    #[cfg(rydshift_platform = "apple")]
    println!("for Apple's platforms");
    #[cfg(rydshift_platform = "web")]
    println!("for the web");
    #[cfg(not(rydshift))]
    println!("native");
}
