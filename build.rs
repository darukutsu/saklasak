//! Set `SAKLASAK_VERSION`, which `saklasak --version` prints: the package
//! version, followed by `git describe` when built from a checkout that is not
//! that release.

use std::path::Path;
use std::process::Command;

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    let version = env!("CARGO_PKG_VERSION");
    let shown = match describe() {
        Some(d) if d != format!("v{version}") => format!("{version} ({d})"),
        _ => version.to_string(),
    };
    println!("cargo::rustc-env=SAKLASAK_VERSION={shown}");
}

/// `git describe` of this package's own checkout. `None` without one, as in a
/// crates.io package or a source archive, without git, or without a release
/// tag in reach, as in a shallow clone.
fn describe() -> Option<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    // git would search upwards, and could report a repository around us.
    if !root.join(".git").exists() {
        return None;
    }
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            // As set inside a git hook, they would name another repository.
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .output()
            .ok()?;
        let text = String::from_utf8(out.stdout).ok()?;
        out.status.success().then(|| text.trim().to_string())
    };

    // What a commit, a tag, a checkout or an edit to the program changes. Not
    // the index, which git rewrites just to check the status.
    for name in ["HEAD", "refs", "packed-refs"] {
        // A missing path would rerun this script on every build.
        if let Some(path) = git(&["rev-parse", "--git-path", name])
            && root.join(&path).exists()
        {
            println!("cargo::rerun-if-changed={path}");
        }
    }
    for path in ["src", "Cargo.toml", "Cargo.lock"] {
        println!("cargo::rerun-if-changed={path}");
    }

    git(&["describe", "--tags", "--match", "v[0-9]*", "--dirty"])
}
