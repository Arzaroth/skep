use std::{
    env,
    path::{Path, PathBuf},
    process::Command,
};

const PARTS: [&str; 7] = [
    "index.html",
    "package.json",
    "package-lock.json",
    "public",
    "src",
    "tsconfig.json",
    "vite.config.ts",
];

fn main() {
    let web = Path::new("web");
    for part in PARTS {
        println!("cargo::rerun-if-changed={}", web.join(part).display());
    }
    let page = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("page");
    npm(web, &["ci", "--no-fund", "--no-audit", "--ignore-scripts"]);
    let page = page.to_str().unwrap();
    npm(
        web,
        &["run", "build", "--", "--emptyOutDir", "--outDir", page],
    );
}

fn npm(web: &Path, arguments: &[&str]) {
    let output = Command::new("npm")
        .args(arguments)
        .current_dir(web)
        .output();
    let output = output.unwrap_or_else(|error| panic!("the page needs npm to build: {error}"));
    assert!(
        output.status.success(),
        "npm {} failed\n{}{}",
        arguments.join(" "),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
