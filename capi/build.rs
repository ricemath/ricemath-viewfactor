//! Pass Cargo's host and target triples to integration tests.

fn main() {
    println!("cargo:rustc-env=CARGO_TEST_HOST={}", std::env::var("HOST").unwrap());
    println!("cargo:rustc-env=CARGO_TEST_TARGET={}", std::env::var("TARGET").unwrap());
}
