run:
    cargo run

build:
    cargo build

rbuild:
    RUSTFLAGS="-C target-cpu=native" cargo build --release

test:
    cargo nextest run

clean:
    cargo clean
