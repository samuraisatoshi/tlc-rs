use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

fn make_temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "tlcrs-dist-test-{label}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn write_sample_sums(path: &Path, tag: &str) {
    let content = format!(
        "{}  tlc-rs-{tag}-aarch64-apple-darwin.tar.gz\n\
         {}  tlc-rs-{tag}-x86_64-apple-darwin.tar.gz\n\
         {}  tlc-rs-{tag}-x86_64-unknown-linux-gnu.tar.gz\n\
         {}  tlc-rs-{tag}-aarch64-unknown-linux-gnu.tar.gz\n\
         {}  tlc-rs-{tag}-x86_64-pc-windows-msvc.zip\n",
        "1".repeat(64),
        "2".repeat(64),
        "3".repeat(64),
        "4".repeat(64),
        "5".repeat(64),
    );
    fs::write(path, content).expect("write SHA256SUMS.txt");
}

#[test]
fn cargo_binstall_metadata_matches_release_archive_layout() {
    let root = repo_root();
    let manifest = fs::read_to_string(root.join("tla-cli/Cargo.toml")).expect("tla-cli/Cargo.toml");
    let release_yml = fs::read_to_string(root.join(".github/workflows/release.yml"))
        .expect(".github/workflows/release.yml");

    for expected in [
        "license = \"MIT\"",
        "repository = \"https://github.com/samuraisatoshi/tlc-rs\"",
        "[package.metadata.binstall]",
        "pkg-url = \"{ repo }/releases/download/v{ version }/tlc-rs-v{ version }-{ target }{ archive-suffix }\"",
        "bin-dir = \"tlc-rs-v{ version }-{ target }/{ bin }{ binary-ext }\"",
        "pkg-fmt = \"tgz\"",
        "[package.metadata.binstall.overrides.x86_64-pc-windows-msvc]",
        "pkg-fmt = \"zip\"",
    ] {
        assert!(
            manifest.contains(expected),
            "tla-cli/Cargo.toml missing expected line: {expected}"
        );
    }

    assert!(
        release_yml.contains("PKG=\"tlc-rs-${TAG}-${BUILD_TARGET}\""),
        "release.yml archive layout changed"
    );
    assert!(
        release_yml.contains("python3 addons/conda/render-recipe.py"),
        "release.yml must invoke addons/conda/render-recipe.py"
    );
}

#[test]
fn conda_recipe_renderer_emits_verified_v1_recipes_for_all_five_platforms() {
    let root = repo_root();
    let tmp = make_temp_dir("render");
    let sums = tmp.join("SHA256SUMS.txt");
    let out_dir = tmp.join("recipes");
    let source_sha = "a".repeat(64);
    write_sample_sums(&sums, "v0.10.1");

    let status = Command::new("python3")
        .arg(root.join("addons/conda/render-recipe.py"))
        .args([
            "--repo",
            "samuraisatoshi/tlc-rs",
            "--tag",
            "v0.10.1",
            "--sums",
            sums.to_str().expect("sums utf8"),
            "--out-dir",
            out_dir.to_str().expect("out utf8"),
            "--source-sha256",
            &source_sha,
        ])
        .status()
        .expect("run render-recipe.py");
    assert!(status.success(), "render-recipe.py must succeed");

    let binary =
        fs::read_to_string(out_dir.join("binary/recipe.yaml")).expect("binary/recipe.yaml");
    for needle in [
        "schema_version: 1",
        "version: \"0.10.1\"",
        "target_platform == \"osx-arm64\"",
        "target_platform == \"osx-64\"",
        "target_platform == \"linux-64\"",
        "target_platform == \"linux-aarch64\"",
        "target_platform == \"win-64\"",
        &"1".repeat(64),
        &"2".repeat(64),
        &"3".repeat(64),
        &"4".repeat(64),
        &"5".repeat(64),
        "license: MIT",
        "tlc-rs --help-llm general",
        "samuraisatoshi",
    ] {
        assert!(
            binary.contains(needle),
            "binary/recipe.yaml missing expected token: {needle}"
        );
    }

    let forge = fs::read_to_string(out_dir.join("conda-forge/recipe.yaml"))
        .expect("conda-forge/recipe.yaml");
    for needle in [
        "schema_version: 1",
        "refs/tags/v0.10.1.tar.gz",
        &source_sha,
        "compiler('rust')",
        "compiler('c')",
        "stdlib('c')",
        "cargo-bundle-licenses",
        "license: MIT",
        "tlc-rs --help-llm general",
        "samuraisatoshi",
    ] {
        assert!(
            forge.contains(needle),
            "conda-forge/recipe.yaml missing expected token: {needle}"
        );
    }

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn conda_recipe_renderer_rejects_invalid_inputs_and_symlinks() {
    let root = repo_root();
    let script = root.join("addons/conda/render-recipe.py");
    let tmp = make_temp_dir("reject");
    let sums = tmp.join("SHA256SUMS.txt");
    write_sample_sums(&sums, "v0.10.1");

    let bad_tag = Command::new("python3")
        .arg(&script)
        .args([
            "--tag",
            "0.10.1",
            "--sums",
            sums.to_str().expect("utf8"),
            "--out-dir",
            tmp.join("out1").to_str().expect("utf8"),
        ])
        .status()
        .expect("run bad tag");
    assert!(!bad_tag.success(), "missing 'v' prefix must fail");

    let bad_repo = Command::new("python3")
        .arg(&script)
        .args([
            "--repo",
            "invalid-repo",
            "--tag",
            "v0.10.1",
            "--sums",
            sums.to_str().expect("utf8"),
            "--out-dir",
            tmp.join("out2").to_str().expect("utf8"),
        ])
        .status()
        .expect("run bad repo");
    assert!(!bad_repo.success(), "invalid repo must fail");

    let incomplete_sums = tmp.join("incomplete.txt");
    fs::write(
        &incomplete_sums,
        format!(
            "{}  tlc-rs-v0.10.1-aarch64-apple-darwin.tar.gz\n",
            "1".repeat(64)
        ),
    )
    .expect("write incomplete sums");
    let missing_asset = Command::new("python3")
        .arg(&script)
        .args([
            "--tag",
            "v0.10.1",
            "--sums",
            incomplete_sums.to_str().expect("utf8"),
            "--out-dir",
            tmp.join("out3").to_str().expect("utf8"),
        ])
        .status()
        .expect("run incomplete sums");
    assert!(
        !missing_asset.success(),
        "missing platform SHA-256 must fail"
    );

    #[cfg(unix)]
    {
        let real_out = tmp.join("real_out");
        fs::create_dir_all(&real_out).expect("create real_out");
        let link_out = tmp.join("link_out");
        std::os::unix::fs::symlink(&real_out, &link_out).expect("create symlink");
        let sym_res = Command::new("python3")
            .arg(&script)
            .args([
                "--tag",
                "v0.10.1",
                "--sums",
                sums.to_str().expect("utf8"),
                "--out-dir",
                link_out.to_str().expect("utf8"),
            ])
            .status()
            .expect("run symlink out");
        assert!(!sym_res.success(), "symlink output directory must fail");
    }

    let _ = fs::remove_dir_all(&tmp);
}
