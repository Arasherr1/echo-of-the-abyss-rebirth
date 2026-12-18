//! Pure Rust by default, even under cargo test --workspace.
#[cfg(all(
    feature = "bindings",
    not(any(target_family = "wasm", target_os = "ios", target_os = "android"))
))]
mod bindings;
