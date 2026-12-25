//! `import-icons` on a small package.

use flate2::{Compression, write::GzEncoder};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fmt::Write as _,
    fs,
    path::Path,
    process::{Command, Output},
};
use tempfile::TempDir;

/// A package with one library, `open-icons`.
fn package() -> Vec<u8> {
    let library = r##"{"info": {"name": "Open Icons", "author": {"name": "Ada"},
        "license": {"title": "CC BY 4.0", "spdx": "CC-BY-4.0"}, "palette": true},
        "icons": {"dot": {"body": "<path fill=\"#f00\" d=\"M4 4h8v8H4z\"/>"}}}"##;
    let mut archive = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::fast()));
    for (path, content) in [
        ("package/json/open-icons.json", library),
        ("package/json/unwanted.json", "not JSON"),
        ("package/index.json", "{}"),
    ] {
        let mut header = tar::Header::new_gnu();
        header.set_size(content.len().try_into().expect("a small file"));
        header.set_mode(0o644);
        archive
            .append_data(&mut header, path, content.as_bytes())
            .expect("the file is added");
    }
    archive
        .into_inner()
        .and_then(GzEncoder::finish)
        .expect("the package is written")
}

fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut text, byte| {
            write!(text, "{byte:02x}").expect("text can grow");
            text
        })
}

fn workspace(digest: &str, bytes: &[u8], set: &str) -> TempDir {
    let directory = tempfile::tempdir().expect("a directory");
    let write = |path: &str, content: &[u8]| {
        fs::write(directory.path().join(path), content).expect("the file is written");
    };
    write("package.tgz", bytes);
    write(
        "sets.toml",
        format!(
            "[package]\nversion = \"1\"\nurl = \"\"\nsha256 = \"{digest}\"\n\n[[sets]]\nname = \
             \"{set}\"\nmaker = \"Ada\"\ncategory = \"UI icons\"\n"
        )
        .as_bytes(),
    );
    fs::create_dir(directory.path().join("licences")).expect("a directory");
    write("licences/open-icons.txt", b"Be kind.\n");
    directory
}

fn run(directory: &Path, more: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_import-icons"))
        .current_dir(directory)
        .args([
            "package.tgz",
            "--sets",
            "sets.toml",
            "--licences",
            "licences",
        ])
        .args(more)
        .output()
        .expect("the command runs")
}

#[test]
fn a_package_becomes_the_files_of_the_registry() {
    let bytes = package();
    let directory = workspace(&digest(&bytes), &bytes, "open-icons");
    let output = run(directory.path(), &[]);
    let printed = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{output:?}");
    assert!(
        printed.contains("Wrote 1 icons of 1 libraries"),
        "{printed}"
    );
    let json = |path: &str| -> Value {
        let path = directory.path().join("dist/v1/icons").join(path);
        serde_json::from_slice(&fs::read(path).expect("the file is there")).expect("JSON")
    };
    let index = json("index.json");
    assert_eq!(index["schema"], 1);
    assert_eq!(index["sets"][0]["maker"], "Ada");
    assert_eq!(index["sets"][0]["colorful"], true);
    assert_eq!(index["sets"][0]["conditions"], "Credit the author.");
    assert_eq!(json("names.json")["sets"]["open-icons"][0], "dot");
    let set = json("open-icons/index.json");
    assert_eq!(set["notice"], "Be kind.\n");
    assert_eq!(set["pieces"][0], "dot");
    assert_eq!(json("open-icons/0.json")["dot"]["width"], 16.0);
}

#[test]
fn problems_are_explained() {
    let bytes = package();
    let fails = |directory: &TempDir, more: &[&str], expected: &str| {
        let output = run(directory.path(), more);
        let printed = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success());
        assert!(printed.contains(expected), "{printed}");
        assert!(!directory.path().join("dist").exists());
    };
    fails(&workspace("00", &bytes, "open-icons"), &[], "instead of 00");
    let digest = digest(&bytes);
    fails(
        &workspace(&digest, &bytes, "other"),
        &[],
        "no library \"other\"",
    );
    fails(
        &workspace(&digest, &bytes, "unwanted"),
        &[],
        "cannot understand the library \"unwanted\"",
    );
    fails(
        &workspace(&digest, &bytes, "open-icons"),
        &["--only", "lucide"],
        "\"lucide\" is not a library in the list",
    );
}
