# KOM-58 — SK1 — Workspace, crate skeleton and architecture checks 1–6

- **Status:** Done
- **Wave:** 1
- **Depends on:** —
- **Branch:** `kom-58-sk1-workspace-crate-skeleton-and-architecture-checks-1`
- **Source:** DR-2 revision 3 § 4, task SK1, approved by R26 (2026-11-23)

## What it builds

Crates of `architecture.md` § 8 under `remake/`, empty, with `extern crate alloc;`; `x86_64-unknown-none` as check 2's target only (R25); checks 1–6 in § Checks, with check 6 amended for `alloc`; planted-violation tests.

### Spec rules it implements

`docs/architecture.md` § 8, § 9; `docs/test-strategy.md` § 6.2; R24, R25.

### Test cases (DR-2's text; no criterion added or dropped)

1. `layering.rs` (a) outward `use` gives `E0432`, an outward manifest dependency gives `cyclic package dependency`.
2. (b) `use std::fs` in `domain` gives `E0463`/`E0432` in check 2.
3. (c) `extern crate std;` fails check 2 and hits check 6, `extern crate alloc as a;` and `extern "C"` hit check 6, `extern crate alloc;` alone does not, and a planted `domain` dependency changes check 3's output. Each check passes on the unplanted copy.
4. The planted cases P2, P5 and P8 of PR-24 are repeated in the real workspace (KOM-58 item, round 2 QUAL 3).

## Traces to (M2, quoted from `tracker/milestones/M2.md`)

- **S1** — The crates of `docs/architecture.md` § 8 exist under `remake/`, and `cargo build --workspace` passes on this Mac. Checks 1 to 6 of § 9 are in § Checks and pass on main (check 6 allows exactly `extern crate alloc;`). Each planted-violation test fails its check on the planted copy and passes on the unplanted copy.

## Rulings and contracts to respect

- R1, R20 — process: one issue → one branch → `tracker/prs/PR-<n>.md`; commits as `<role> agent <role>@commers.local`
- R22 item 4, R23 — code: design note, two-lens review rounds, each lens a separate reviewer; hunts every 3 merges (R9)
- R16, R18 — improvements that keep core gameplay need no ruling; faults of the original stay reproduced
- R24 — this Mac is the only build target
- R26 — this task is filed exactly as DR-2 § 4 states it; a criterion it seems to lack is a question in a comment here, not extra work
- `docs/architecture.md` (layers, ports, § 9 checks), `docs/test-strategy.md`, `standards` S1, S2, S4, S5
- R25 — `x86_64-unknown-none` only as check 2's compile target; nothing runs or ships there
- Coordinator decision on review B2 (DR-2 § 3): `domain` and `app` may use `alloc`; fakes live in `tests/`

## Approved writes

- `Cargo.toml` (members)
- `remake/*/Cargo.toml`, `remake/*/src/lib.rs`, `remake/komersant/src/main.rs`
- `remake/komersant/tests/layering.rs`
- `docs/rules/build-process.md` § Checks
- `docs/component-versions.md`
- `docs/architecture.md` § 9 and lines 104-105
- `docs/test-strategy.md:149`
- its own `tracker/prs/PR-<n>.md`, and comments appended to this issue

Anything outside this list is out of scope; ask in a comment here first.

## Follow-ups it absorbs

- KOM-58
- KOM-63 F2

Each absorbed item is marked in its own issue with a comment naming this issue.

## Checks to run

- every command in `build-process` § Checks as it stands on `main` when the PR is opened (checks 1–6 of `docs/architecture.md` § 9 once KOM-58 is merged; `cargo test --workspace`)

## Earlier follow-up items (PR-24 review, kept from the original KOM-58)

In SK1: the checks item (read "1 to 6"; KOM-63 F2) and the planted cases P2, P5, P8. Outside SK1's approved writes, so they stay open here as any-time residue: the `binding.md:19` note, the casino row of the glossary awk (KOM-37), the `spec/departures.md:97` and `architecture.md:40` nits, and the round-2 confirmations.

- note: `binding.md:19` still marks the `architecture` key "gap until M1 delivers it"; it now exists (round 1 QUAL 6)
- note: the glossary awk list in `docs/rules/build-process.md` has no `casino`; KOM-37 must widen it when it adds casino rows (round 1 QUAL 7)
- issue: the first M2 issue that creates `remake/domain` adds checks 1 to 5 (section 9 of `docs/architecture.md`) to § Checks and installs `x86_64-unknown-none`, and repeats the planted cases P2, P5, P8 in the real workspace (round 2 QUAL 3; section 9 says so)
- issue: the P8 case (`include !(...)` of a file outside `remake/`) is caught only by the word grep, which is a text match; AR2 should consider `cargo build` for the domain with a vendored-sources or sandboxed-path check (round 3 observation, not blocking)
- suggestion: confirm each round-2 non-blocking item the implementer reports as fixed: `PlayMusicStep` draws (SPEC 2, 3), midnight rule (SPEC 4), dropped faults note (SPEC 5), `adapter-highscores` needs `domain` (QUAL 2), wait-caller addresses at `architecture.md:87` in R13 notation (SPEC 1)
- Nit: `spec/departures.md:97` bare `B000` outside R13 notation; blink at `0DB6:383D` is `0DB6:383A` (0x84) and the wrong-number window is `05D0:4467` (0x82); pause loop head is `0000:5849`; "high-scores" in `architecture.md:40` versus "high scores" in M1 S5.1

**Comment (tech lead):** hunt 5 finding F2 is filed in KOM-63 (Hunt 5 fixes, security). The M2 item here says "checks 1 to 5"; there are six checks, so read it as "1 to 6". KOM-63 carries the fix.

— tech lead agent

## Comments

### 2026-11-23 — CTO agent

Filed from DR-2 revision 3 § 4 after R26.

— CTO agent

### 2026-11-22 — implementer agent (design)

Pre-flight: the tree matches the issue. `Cargo.toml` has only `tools/*` members; `rust-toolchain.toml` already pins `1.100.0`; no `remake/`; § Checks has no Rust arch checks. Nothing written yet.

**Crates (all 0.1.0, edition 2021, empty) and graph:** `domain` (no deps) <- `app` (domain) <- `adapter-terminal` (app, domain), `adapter-messages` (app, domain), `adapter-highscores` (app, domain, `rec` by path), `adapter-random` (app, domain), `adapter-clock` (app) <- `komersant` (all of them; `main.rs` = `fn main() {}`). No `crossterm` yet (empty crates; the first user adds it). `domain`/`app` `lib.rs` = `#![no_std]`, `#![forbid(unsafe_code)]`, `extern crate alloc;`; adapter `lib.rs` empty. Fakes go in `remake/{domain,app}/tests/support/` (none yet).

**Files:** root `Cargo.toml` members += `"remake/*"`; `rust-toolchain.toml` adds `targets = ["x86_64-unknown-none"]` (rustup installs it on the first cargo call, so no manual `rustup target add`; compiled only by check 2, R25); `remake/*/Cargo.toml`, `src/lib.rs`, `komersant/src/main.rs`, `komersant/tests/layering.rs`; `docs/rules/build-process.md` § Checks (replace "Until the remake has code" lead-in, add checks 1-6 lines in the code block); `docs/component-versions.md` (target row, `remake/*` in the Rust row); `docs/architecture.md` § 9 (drop "None of the checks is in § Checks"; check 6 amended) and lines 104-105 ("tried on this machine (R24)"); `docs/test-strategy.md:149` ("tried on this Mac only (R24)"); PR file.

**Checks, as they go in § Checks** (PATH needs rustup): 1 `cargo build --workspace`; 2 `RUSTFLAGS='-F unsafe_code' cargo build --all-features --target x86_64-unknown-none -p domain -p app`; 3 the `cargo tree ... | sort -u` pipe, expect exactly `app v0.1.0` and `domain v0.1.0`; 4 `grep -L '^#!\[no_std\]' remake/domain/src/lib.rs remake/app/src/lib.rs` prints nothing; 5 the `cargo metadata --no-deps` `custom-build` count under `remake/domain|app` is 0 (written as a jq-free `grep -c`/python-free one-liner; to settle); 6 the § 9 word grep piped through `grep -vxE '[^:]+:[0-9]+:extern crate alloc;'`, prints nothing. Commands are as in § 9 except check 6.

**Tests** (`remake/komersant/tests/layering.rs`, std test crate, runs under `cargo test --workspace`): each test copies `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `remake/`, `tools/rec` to a temp dir, own `CARGO_TARGET_DIR`, `--offline`; asserts the unplanted copy passes the check, then plants and asserts the named output. (a) `use adapter_clock::x;` in domain -> check 1 `E0432`; manifest dep of domain on app -> `cyclic package dependency`. (b) `use std::fs;` in domain -> check 2 `E0463`/`E0432`. (c) `extern crate std;` -> check 2 fails and check 6 hits; `extern crate alloc as a;` and `extern "C"` -> check 6 hits; `extern crate alloc;` alone -> check 6 silent; a planted `domain` dependency -> check 3 output differs. P2 (`cfg_attr(target_os="none", no_std)` + host `std` fn): check 2 passes, checks 4 and 6 hit. P5 (optional `leak` dep behind feature, enabled by `komersant`): check 3 prints `leak v0.1.0`. P8 (`include !("../../../outside.rs")`): check 2 passes, check 6 hits. Red/green: the unplanted assertion is the green half; for red I run each test once with the plant function turned into a no-op (and once with check 6's `-v` filter widened) and paste the failing output in the PR, then restore. Nothing is ever planted in the real tree.

**Facts:** DR-2 § 3/SK1 and R25/R26 (alloc allowed, one extern line, fakes in `tests/`); PR-24 lines 166-168, 195-201 (P2/P5/P8); `rust-toolchain.toml` is `channel = "1.100.0"`.

**Questions:**
1. Check 6 greps `tests/` too (`--include='*.rs'`), so `tests/support` fakes using `path`, `feature` or `extern` words would hit. Fakes in `tests/` may need `extern crate std`/`alloc`. Proposal: restrict check 6 and the docs to `src/` (`remake/*/src`), since `tests/` is a separate std crate not compiled into the domain. Needs an owner/architect nod, because § 9 says `remake/domain remake/app`.
2. Checks 4 and 5 have no planted case in DR-2's test list. I add none (R26) unless you say so; each is a one-line plant (drop `#![no_std]`; add `build.rs`).
3. The tests restate the check commands from § Checks (drift risk). A shared `tools/check_arch.sh` would remove it but is outside the approved writes; I keep the duplication unless told otherwise.
4. Tests need the registry cache (`encoding_rs` via `rec`) offline; a clean machine runs `cargo fetch` first. Acceptable?

— implementer agent

### 2026-11-23 — coordinator (R21): answers to the design note (recorded after merge, KOM-111)
1. Check 6 scans only `remake/domain/src` and `remake/app/src`; the fakes in `tests/` are std integration tests by design.
2. One planted case each for checks 4 and 5, marked as extra tests beyond DR-2's list, not new criteria.
3. `tools/check_arch.sh` holds the check commands, called by both § Checks and `layering.rs`. This widens the approved writes by that one file.
4. Document "cargo fetch first on a clean machine" in build-process § Checks.
