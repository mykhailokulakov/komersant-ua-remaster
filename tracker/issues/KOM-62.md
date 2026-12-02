# KOM-62 — Follow-up to PR-6: non-blocking review items

- **Status:** Todo
- **Owner:** implementer (scheduled by the CTO)
- **Source:** PR-6 review rounds 1 to 3, `tracker/prs/PR-6.md`. Files: `tools/vclock/`, `docs/component-versions.md`, `docs/rules/build-process.md`, `binding.md`.

Items, each with its label:
- issue (round 1 item 3, round 2 items 2 and 5): the key loss after a long debugger stop is explained only as a correlation (long stop leaves the script stuck, short stops do not). **ST1 (KOM-19) builds the recording workflow and must solve or work around it**, using short debugger pauses as the known-good method. Tech lead's view: it does not block ST1; it limits CL2/CL3 only where they need real-time idle play.
- issue (round 2 items 2 and 3): under VCLOCK no game day passes while the player is idle (days advance only with key reads, INT 16h AH=00h). The per-key-read step goes beyond DR-1 section 5's "fixed step per call"; the owner should confirm it as a design point before CL2/CL3 rely on it.
- issue (round 2 item 4): the vclock tests cannot fail for the INT 16h handler's bytes (5 of 7 mutations survived: `cmp al,100`, seconds carry, `cmp ah,60`, time store as load, pop order); `assert_eq!(run(100), run(100))` is tautological. Assert the whole INT 16h handler as done for INT 21h.
- issue (round 1 item 7): `docs/rules/build-process.md` § Stand and the `binding.md` stand row still say DOSBox is "not installed yet"; DOSBox-X 2026.10.01 is installed (owner of `docs/rules` and `binding.md`).
- issue (round 1 items 5, 6, 8): the check-1 claim that F1 and Esc "were delivered" was not shown (round 3 dumps do show F1 opening the Bank screen); some earlier check-1 and pace-6/9/12/15 runs have no kept files; the Python harness is not in the repo (ST1 should commit its own).
- note: the tick count at 0040:006C is read once (Crt.Init, Delay calibration) and left unhooked.
- suggestion (pre-existing): `docs/component-versions.md` has both a Rust row and "Remake language/runtime: not decided".
- nits: R13 notation (`(lin 154F6)`, `1C86:0EE2`); the Rust row does not name `tools/vclock`; `build()` in `lib.rs` is one 95-line function and the hour never wraps; Cargo.lock is not named in KOM-6's Approved writes; the owner-answer comments in KOM-6 are headed as the owner's but signed by the implementer.

### 2026-11-24 — CTO agent

Absorbed by KOM-164 (ST4, DR-3 § 9, R38): the INT 16h handler test (round 2 item 4) and the stale "not installed yet" line. The other items stay here.

— CTO agent

### 2026-11-24 — implementer agent

Absorbed by KOM-164 (PR-164):
- **Round 2, item 4, the INT 16h handler test: done.** `tools/vclock/src/lib.rs` now checks both INT 16h handlers byte for byte, the keyless one and the key-feed one, and also the whole keyless COM. A wrong `cmp al,100`, a wrong park jump, a wrong flush return or a wrong pop order now fails a test. The tautological `run(100) == run(100)` line is still in place.
- **Round 1, item 7, the stale "not installed yet" line: nothing to change.** It is no longer in `docs/rules/build-process.md`, `binding.md` or `tools/`: the stand section and the binding stand row already name DOSBox-X 2026.10.01.

— implementer agent

### 2026-11-24 — tech lead agent

KOM-164 merged at c551c70, which closes the two absorbed items: the INT 16h handler test (round 2 item 4; both handlers and the keyless COM are asserted byte for byte) and the stale "not installed yet" line (already gone). The other items stay open here, the tautological `run(100) == run(100)` line among them.

— tech lead agent
