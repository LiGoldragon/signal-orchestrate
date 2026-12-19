use ethos_zero::{Actualizing, File, Generating, Potential};

fn main() {
    println!("cargo:rerun-if-changed=signal.ethos");
    println!("cargo:rerun-if-changed=src/lib.rs");
    let root = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("manifest"));
    let source = std::fs::read_to_string(root.join("signal.ethos")).expect("source");
    let file = Potential::<File>::from(source)
        .actualize()
        .expect("checked Ethos");
    let generated = file.generate().expect("generated contract");
    assert!(
        generated.handwritten.is_empty(),
        "contract names hand-written types: {:?}",
        generated.handwritten
    );
    assert_eq!(
        generated.rust,
        std::fs::read_to_string(root.join("src/lib.rs")).expect("committed generation")
    );
}
