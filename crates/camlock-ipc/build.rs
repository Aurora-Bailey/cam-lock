fn main() {
    let proto = "proto/camlock.proto";
    println!("cargo:rerun-if-changed={proto}");
    tonic_build::configure()
        .build_server(true)
        .build_client(true)
        .compile(&[proto], &["proto"])
        .expect("failed to compile gRPC definitions");
}
