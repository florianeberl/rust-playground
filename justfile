default:
    @just --list

run:
    cargo run

check:
    cargo check

test:
    cargo test

coverage:
    cargo llvm-cov --workspace --all-features --text
