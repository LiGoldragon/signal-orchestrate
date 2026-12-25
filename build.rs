use ethos_zero::{Actualizing, File, Generating, Potential};

fn main() {
    let root = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("manifest"));
    let source = std::fs::read_to_string(root.join("signal.ethos")).expect("authored contract");
    let generated = Potential::<File>::from(source)
        .actualize()
        .expect("checked Ethos")
        .generate()
        .expect("generated contract");
    assert!(generated.omitted.is_empty(), "omitted contract imports");
    assert_eq!(
        generated.rust,
        std::fs::read_to_string(root.join("src/generated/signal.rs"))
            .expect("committed generation")
    );
}
