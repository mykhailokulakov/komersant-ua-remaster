//! Planted-violation tests for the architecture checks (docs/architecture.md § 9, test-strategy § 6.2).
//! Each test copies the workspace to a temp dir with its own target dir, runs a check on the unplanted copy (must pass),
//! plants one fault and asserts the check fails with the named output. Checks 4 and 5 have an extra case beyond DR-2's list.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Ws(PathBuf);

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap()
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let (src, dst) = (e.path(), to.join(e.file_name()));
        if e.file_type().unwrap().is_dir() {
            if e.file_name() != "target" {
                copy_dir(&src, &dst);
            }
        } else {
            fs::copy(&src, &dst).unwrap();
        }
    }
}

impl Ws {
    fn new(name: &str) -> Ws {
        let root = repo_root();
        let w = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("layering-{name}"));
        let _ = fs::remove_dir_all(&w);
        for d in ["remake", "tools/rec", "tools/printable", "tools/catalogue", "tools/stand", "tools/vclock", "tools/screen", "spec/catalogue"] {
            copy_dir(&root.join(d), &w.join(d));
        }
        for f in ["Cargo.lock", "rust-toolchain.toml", "tools/check_arch.sh"] {
            fs::copy(root.join(f), w.join(f)).unwrap();
        }
        fs::write(w.join("Cargo.toml"), "[workspace]\nresolver = \"2\"\nmembers = [\"remake/*\", \"tools/rec\", \"tools/printable\", \"tools/catalogue\", \"tools/stand\", \"tools/vclock\", \"tools/screen\"]\n").unwrap();
        Ws(w)
    }
    fn append(&self, file: &str, text: &str) {
        let p = self.0.join(file);
        let s = fs::read_to_string(&p).unwrap();
        fs::write(p, format!("{s}{text}")).unwrap();
    }
    fn replace(&self, file: &str, from: &str, to: &str) {
        let p = self.0.join(file);
        let s = fs::read_to_string(&p).unwrap();
        assert!(s.contains(from), "plant target `{from}` not in {file}");
        fs::write(p, s.replace(from, to)).unwrap();
    }
    fn write(&self, file: &str, text: &str) {
        let p = self.0.join(file);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, text).unwrap();
    }
    /// Runs `tools/check_arch.sh N` in the copy; returns (passed, stdout + stderr).
    fn check(&self, n: u8) -> (bool, String) {
        let path = format!("/opt/homebrew/opt/rustup/bin:{}", std::env::var("PATH").unwrap_or_default());
        let o = Command::new("sh")
            .args([self.0.join("tools/check_arch.sh").to_str().unwrap(), &n.to_string(), self.0.to_str().unwrap()])
            .env("PATH", path)
            .env("CARGO_TARGET_DIR", self.0.join("target"))
            .env("CARGO_NET_OFFLINE", "true")
            .env_remove("RUSTFLAGS")
            .output()
            .unwrap();
        let text = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
        (o.status.success(), text)
    }
    fn passes(&self, n: u8) {
        let (ok, t) = self.check(n);
        assert!(ok, "check {n} must pass on the unplanted copy:\n{t}");
    }
    /// The check fails and its output contains one of `needles`.
    fn fails_with(&self, n: u8, needles: &[&str]) {
        let (ok, t) = self.check(n);
        assert!(!ok, "check {n} must fail on the planted copy:\n{t}");
        assert!(needles.iter().any(|x| t.contains(x)), "check {n} output lacks {needles:?}:\n{t}");
    }
}

const DOMAIN_LIB: &str = "remake/domain/src/lib.rs";
const DOMAIN_TOML: &str = "remake/domain/Cargo.toml";

#[test]
fn a_outward_use_is_e0432() {
    let w = Ws::new("a1");
    w.passes(1);
    w.append(DOMAIN_LIB, "use adapter_clock::now;\n");
    w.fails_with(1, &["E0432"]);
}

#[test]
fn a_outward_manifest_dependency_is_cyclic() {
    let w = Ws::new("a2");
    w.passes(1);
    w.append(DOMAIN_TOML, "adapter-clock = { path = \"../adapter-clock\" }\n");
    w.fails_with(1, &["cyclic package dependency"]);
}

#[test]
fn b_std_use_fails_the_no_std_build() {
    let w = Ws::new("b");
    w.passes(2);
    w.append(DOMAIN_LIB, "use std::fs;\n");
    w.fails_with(2, &["E0463", "E0432"]);
}

#[test]
fn c_extern_crate_std_fails_check_2_and_hits_check_6() {
    let w = Ws::new("c1");
    w.passes(2);
    w.passes(6);
    w.append(DOMAIN_LIB, "extern crate std;\n");
    w.fails_with(2, &["E0463"]);
    w.fails_with(6, &["extern crate std;"]);
}

#[test]
fn c_other_extern_lines_hit_check_6_and_alloc_alone_does_not() {
    let w = Ws::new("c2");
    w.passes(6); // the unplanted lib.rs holds `extern crate alloc;` and nothing else extern
    w.append(DOMAIN_LIB, "extern crate alloc as a;\n");
    w.fails_with(6, &["alloc as a"]);
    let w = Ws::new("c2b");
    w.append(DOMAIN_LIB, "extern \"C\" {}\n");
    w.fails_with(6, &["extern \"C\""]);
}

#[test]
fn c_planted_domain_dependency_changes_check_3() {
    let w = Ws::new("c3");
    w.passes(3);
    w.write("remake/extra/Cargo.toml", "[package]\nname = \"extra\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    w.write("remake/extra/src/lib.rs", "");
    w.append(DOMAIN_TOML, "extra = { path = \"../extra\" }\n");
    w.fails_with(3, &["extra v0.1.0"]);
}

#[test]
fn p2_cfg_attr_host_std_is_missed_by_check_2_and_caught_by_4_and_6() {
    let w = Ws::new("p2");
    w.passes(4);
    w.passes(6);
    w.replace(DOMAIN_LIB, "#![no_std]", "#![cfg_attr(target_os = \"none\", no_std)]");
    w.append(
        DOMAIN_LIB,
        "#[cfg(not(target_os = \"none\"))]\npub fn now() -> std::time::SystemTime { std::time::SystemTime::now() }\n",
    );
    w.passes(2); // check 2 compiles the other configuration and never sees the code
    w.fails_with(4, &["remake/domain/src/lib.rs"]);
    w.fails_with(6, &["cfg_attr"]);
}

#[test]
fn p5_optional_feature_dependency_shows_in_check_3() {
    let w = Ws::new("p5");
    w.passes(3);
    w.write("remake/leak/Cargo.toml", "[package]\nname = \"leak\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    w.write("remake/leak/src/lib.rs", "");
    w.append(DOMAIN_TOML, "leak = { path = \"../leak\", optional = true }\n\n[features]\nclock = [\"dep:leak\"]\n");
    w.replace("remake/komersant/Cargo.toml", "domain = { path = \"../domain\" }", "domain = { path = \"../domain\", features = [\"clock\"] }");
    w.fails_with(3, &["leak v0.1.0"]);
}

#[test]
fn p8_spaced_include_of_outside_file_is_caught_only_by_check_6() {
    let w = Ws::new("p8");
    w.passes(6);
    w.write("outside.rs", "");
    w.append(DOMAIN_LIB, "include !(\"../../../outside.rs\");\n");
    w.passes(2);
    w.fails_with(6, &["include"]);
}

/// Extra test beyond DR-2's list (coordinator, R21): check 4 has never failed otherwise.
#[test]
fn extra_missing_no_std_line_fails_check_4() {
    let w = Ws::new("x4");
    w.passes(4);
    w.replace("remake/app/src/lib.rs", "#![no_std]\n", "");
    w.fails_with(4, &["remake/app/src/lib.rs"]);
}

/// Extra test beyond DR-2's list (coordinator, R21): check 5 has never failed otherwise.
#[test]
fn extra_build_script_fails_check_5() {
    let w = Ws::new("x5");
    w.passes(5);
    w.write("remake/domain/build.rs", "fn main() {}\n");
    w.fails_with(5, &["build.rs"]);
}
