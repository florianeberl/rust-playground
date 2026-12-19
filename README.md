# Rust Playground

A minimal Rust hello-world binary.

Run it with `cargo run` or `just run`. Use `just check` to check the project and
`just test` to run its tests. Use `just coverage` to run the tests and print a
coverage report.

GitHub Actions builds and tests the project and prints a coverage report.

The project currently has no crate dependencies. The Rust devcontainer image
provides Rust and Cargo; its post-create setup installs `just`,
`cargo-llvm-cov`, and the `llvm-tools-preview` Rust component.
