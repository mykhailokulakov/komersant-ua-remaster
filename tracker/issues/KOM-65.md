# KOM-65 — Follow-up to PR-31: non-blocking review items

- **Status:** Todo
- **Owner:** implementer (scheduled by the CTO)
- **Source:** PR-31 review rounds 1 and 2 (`tracker/prs/PR-31.md`, section "Tech lead review, round 2"). All items non-blocking.

Items:
- issue (non-blocking): a row in `width-exempt.tsv` also skips its `string[N]` cap (lib.rs `lint`); drop the `n <= limit &&` guard or refuse `ds_` ids there.
- issue (non-blocking): the stale-entry guard of `width-exempt.tsv` is partial (unknown id, untranslated or uk = ru row pass silently), while the doc and PR say it cannot go stale; report every exempt id that did not reach the width test.
- issue (non-blocking): `not-text.tsv` has no stale-entry guard and lines 3, 6 and 9 (`Гробль/…`, `$$$ - 1:1000 / …`, `Сегодня : D-Mon-YYYY`) are already unneeded; make `complete` report unused entries and delete the three.
- issue (non-blocking): `complete` does not run the lint, but build-process § Checks and main.rs:59 say it does; either call the lint or fix both texts.
- issue (non-blocking): `width_limit` doc and PR say a stated window gives N; the code gives the larger of N, `string[N]` and the Russian length.
- issue (non-blocking): fragment speakers of the city rows (10, `narrator`), horse mishap rows (3) and surname rows (18, `caller`) differ from their frame's speaker; hand to the KOM-59/KOM-60 speaker pass or say that a fragment shared by two frames takes `narrator`.
- issue (non-blocking): part1 `раза` (str_05d0_10bc, str_0000_3330, str_0000_4312) is a Russian form after 2 to 4; Ukrainian «рази» (part2 str_0db6_4641 already). TR2 rows, KOM-60.
- suggestion (non-blocking): no test fails when `complete` drops the reference comparison; delete one catalogue line in `the_check_and_complete_commands_call_their_scans` and assert exit 1 with "missing id".
- suggestion (non-blocking): rules keyed on free context text ("verbatim", "MessageBox sizes itself", "width:") should be bracketed markers (`[verbatim: reason]`, `[window: N]`); `marked` should refuse an empty reason.
- suggestion (non-blocking): a committed baseline of accepted G warnings, so `check` fails on a new one; list the dispositions of the 11 current warnings (2 are the bank's «долг», KOM-56; 4 are in KOM-60).
- suggestion (non-blocking): ds_15e4 «підшефну ферму» keeps «фермерское».
- suggestion (non-blocking): leftovers of round-1 QUAL 10 to 16: `160`, `15`, `DATA_FROM` versus `SCREEN_IMAGE`, the `credit` key in `uncovered_ds_text`, `n.min(80)`; the test doc of `the_real_catalogue_is_complete_and_part3_is_translated` says whole catalogue but lints part3; no test for the printed warnings; document the `:` `/` `,` cuts in `fragments` and Known limits.
- Nit: "72 columns" in 15 part3 contexts versus 74 in the lint; str_0db6_5d36 context says no longer than the Russian (45 vs 44); the advert window may be 71 inside the frame; "paraphrase" in 10 not-text reasons; `marked` doc misses `[box74]`; process counts in PR-31 and width-exempt (63 vs 62 columns, "ten"/"nine" vs 24/14 rows, dc6.pas:65 vs 67); KOM-31.md design comment still reads G as failing; the W error text advises a marker that cannot help a `[no-fit]` row.
- note: clippy `needless_lifetimes` at lib.rs:135 is on main already.
