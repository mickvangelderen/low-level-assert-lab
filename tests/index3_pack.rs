use std::path::PathBuf;
use std::process::Output;

#[test]
fn index3_pack_panics_in_debug_build() {
    const EXAMPLE: &str = "index3_pack";
    const NO_PANIC_MESSAGE: &str = "ERROR[no-panic]: detected panic in function `index3_pack`";

    let output = build_example(false);

    assert!(
        !output.status.success(),
        "expected `{EXAMPLE}` to fail to build in debug, but it succeeded",
    );

    let output_text = output_text(&output);

    assert!(
        output_text.contains(NO_PANIC_MESSAGE),
        "expected `{EXAMPLE}` to fail because of no-panic\noutput:\n{output_text}",
    );
}

#[test]
fn index3_pack_does_not_panic_in_release_build() {
    const EXAMPLE: &str = "index3_pack";

    let output = build_example(true);

    assert!(
        output.status.success(),
        "expected `{EXAMPLE}` to build successfully in release\noutput:\n{}",
        output_text(&output),
    );
}

fn build_example(release: bool) -> Output {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let manifest_path = root.join("tests/fixtures/no_panic/Cargo.toml");

    let mut build = escargot::CargoBuild::new();
    build = build
        .example("index3_pack")
        .current_target()
        .manifest_path(&manifest_path);
    if release {
        build = build.release();
    }

    build
        .arg("--color=never")
        .into_command()
        .output()
        .expect("failed to run cargo for no-panic fixture")
}

fn output_text(output: &Output) -> String {
    format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    )
}
