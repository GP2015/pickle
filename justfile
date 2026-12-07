build crate:
    wasm-pack build {{crate}} --target web --no-opt

build-rel crate:
    wasm-pack build {{crate}} --release --target web

host:
    python3 -m http.server 8080

run crate: (build crate) host
run-rel crate: (build-rel crate) host
    

check crate:
    cargo clippy -p {{crate}} --target wasm32-unknown-unknown

clean:
    cargo clean
