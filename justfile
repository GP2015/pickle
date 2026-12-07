
serve crate:
    cd {{crate}} && trunk serve

build crate:
    cd {{crate}} && trunk build --release
    
check crate:
    cargo clippy -p {{crate}} --target wasm32-unknown-unknown

clean:
    cargo clean
