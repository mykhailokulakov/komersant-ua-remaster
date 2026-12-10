#![cfg(unix)]
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const UNAME: &str = "#!/bin/sh\n[ \"$*\" = -s ] || exit 2\necho MINGW64_NT-10.0-26100\n";

const CYGPATH: &str = r#"#!/bin/sh
[ $# = 2 ] || exit 2
case $1 in
  -w)
    case $2 in
      /?/*) d=$(printf %s "$2" | cut -c2 | tr a-z A-Z); r=$(printf %s "$2" | cut -c3-) ;;
      /*) d=C; r=/msys64$2 ;;
      *) exit 2 ;;
    esac
    printf '%s:%s\n' "$d" "$(printf %s "$r" | tr / '\\')" ;;
  -u)
    case $2 in [A-Za-z]:*) ;; *) exit 2 ;; esac
    d=$(printf %s "$2" | cut -c1 | tr A-Z a-z)
    r=$(printf %s "$2" | cut -c3- | tr '\\' /)
    case $r in /msys64/*) printf '%s\n' "${r#/msys64}" ;; *) printf '/%s%s\n' "$d" "$r" ;; esac ;;
  *) exit 2 ;;
esac
"#;

fn checkout(name: &str, planted: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("release-build-{name}"));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("tools")).unwrap();
    fs::create_dir_all(root.join("bin")).unwrap();
    let root = root.canonicalize().unwrap();
    fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/release-build.sh"), root.join("tools/release-build.sh")).unwrap();
    let exe = root.join("komersant.exe");
    fs::write(&exe, format!("MZ\0{planted}\0")).unwrap();
    let named = format!("C:\\msys64{}", exe.display()).replace('/', "\\").replace('\\', "\\\\");
    let cargo = format!(
        "#!/bin/sh\n[ \"$*\" = 'build -q --release --locked -p komersant --bin komersant --message-format=json' ] || exit 2\n\
         printf '%s' \"$CARGO_ENCODED_RUSTFLAGS\" > '{}'\n\
         printf '%s\\n' '{{\"reason\":\"compiler-artifact\",\"executable\":\"{named}\"}}' '{{\"reason\":\"build-finished\",\"success\":true}}'\n",
        root.join("flags").display()
    );
    for (file, text) in [("uname", UNAME), ("cygpath", CYGPATH), ("cargo", cargo.as_str())] {
        fs::write(root.join("bin").join(file), text).unwrap();
        fs::set_permissions(root.join("bin").join(file), fs::Permissions::from_mode(0o755)).unwrap();
    }
    root
}

fn run(root: &Path) -> (bool, String) {
    let path = std::env::join_paths([root.join("bin")].into_iter().chain(std::env::split_paths(&std::env::var_os("PATH").unwrap()))).unwrap();
    let o = Command::new("sh")
        .arg(root.join("tools/release-build.sh"))
        .env("PATH", path)
        .env("HOME", "/c/Users/tester")
        .env_remove("CARGO_HOME")
        .output()
        .unwrap();
    (o.status.success(), format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)))
}

#[test]
fn the_stand_ins_refuse_other_calls() {
    let root = checkout("refuse", "");
    for (file, args, why) in [
        ("uname", &[][..], "uname with no flag"),
        ("uname", &["-s", "-r"][..], "uname with another flag"),
        ("cygpath", &["-w", "/c/x", "/c/y"][..], "cygpath with two paths"),
        ("cygpath", &["-m", "/c/x"][..], "cygpath -m"),
        ("cygpath", &["-w", "x"][..], "cygpath -w on a relative path"),
        ("cygpath", &["-u", "/c/x"][..], "cygpath -u on a path with no drive"),
        ("cargo", &["build", "--release"][..], "cargo with other arguments"),
    ] {
        let o = Command::new("sh").arg(root.join("bin").join(file)).args(args).output().unwrap();
        assert_eq!(o.status.code(), Some(2), "{why}: {}", String::from_utf8_lossy(&o.stdout));
    }
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_clean_windows_binary_passes_with_the_windows_flags() {
    let root = checkout("clean", "/cargo\\registry\\src\\x\\lib.rs");
    let (ok, said) = run(&root);
    assert!(ok && said == "release-build ok\n", "{said}");
    assert_eq!(fs::read(root.join("target/release-build/komersant.exe")).unwrap(), fs::read(root.join("komersant.exe")).unwrap());
    let flags: Vec<String> = fs::read_to_string(root.join("flags")).unwrap().split('\u{1f}').map(String::from).collect();
    let checkout = format!("C:\\msys64{}", root.display()).replace('/', "\\");
    assert_eq!(
        flags,
        [
            "--remap-path-prefix=C:\\Users\\tester\\.cargo=/cargo".to_owned(),
            format!("--remap-path-prefix={checkout}=."),
            "-Clink-arg=/PDBALTPATH:%_PDB%".to_owned(),
            "-Ctarget-feature=+crt-static".to_owned(),
        ]
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_remap_rewritten_by_msys_fails_the_scan() {
    let root = checkout("msys", "C:/msys64/cargo\\registry\\src\\x\\lib.rs");
    let (ok, said) = run(&root);
    assert!(!ok && said == "release-build: the binary holds Git Bash's folder on 1 lines\n", "{said}");
    assert!(!root.join("target/release-build").exists(), "a failed run leaves no copy");
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_planted_windows_form_path_fails_the_scan() {
    for (name, planted, kind) in [
        ("back", "C:\\Users\\tester\\src", "the home folder"),
        ("forward", "C:/Users/tester/src", "the home folder"),
        ("case", "c:\\users\\TESTER\\src", "the home folder"),
        ("posix", "/c/Users/tester/src", "the home folder"),
        ("cargo", "C:\\Users\\tester\\.cargo\\registry", "cargo's home"),
    ] {
        let root = checkout(name, planted);
        fs::create_dir_all(root.join("target/release-build")).unwrap();
        fs::write(root.join("target/release-build/komersant.exe"), "MZ\0stale\0").unwrap();
        let (ok, said) = run(&root);
        assert!(!ok && said.contains(&format!("release-build: the binary holds {kind} on 1 lines")), "{planted}: {said}");
        assert!(!said.contains("tester"), "the output names no path: {said}");
        assert!(!root.join("target/release-build").exists(), "{planted}: a failed scan leaves no copy");
        fs::remove_dir_all(&root).unwrap();
    }
    let root = checkout("checkout", "");
    let checkout = format!("C:\\msys64{}", root.display()).replace('/', "\\");
    fs::write(root.join("komersant.exe"), format!("MZ\0{checkout}\\src\0")).unwrap();
    let (ok, said) = run(&root);
    assert!(!ok && said.contains("the binary holds this checkout's path on 1 lines"), "{said}");
    fs::remove_dir_all(&root).unwrap();
}
