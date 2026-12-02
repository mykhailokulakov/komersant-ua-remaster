# KOM-43 — Follow-up to PR-13: non-blocking review items

- **Status:** Todo
- **Owner:** implementer (scheduled by the CTO)
- **Source:** PR-13 review rounds 1 and 2, `tracker/prs/PR-13.md`. None of these is a class (a), (b) or (c) item. Files: `re/decomp/dc7.*`.

Items:
- issue: address forms mix linear and offset: `dc7.notes.md` line 34 and PR `05D0:3A40..0AB5C`, notes line 103 `05D0:07D84`, `dc7.globals.tsv` rows `ds:04ef` (`05D0:0783F`) and `ds:0501` (`05D0:07D90`); `dc7.pas` header says `05D0:XXXX` is an offset (QUAL 3, round 1 QUAL 5)
- issue: PR-13.md says nothing outside `dc7.*` changed, but the design comment on `tracker/issues/KOM-13.md` was added; it says "11 Open questions", now 12 (QUAL 1, QUAL 2, SPEC 17)
- issue: `dc7.notes.md` heading "The 15 locals ... seen here" (line 18) should read 13 of 15; arm table (lines 43-52) skips arm 9 (`0AA8D`, ransom paid); Open questions 8 and 11 are facts, not open points (QUAL 4, SPEC 19)
- issue: `dc7.calls.tsv` evidence for `0db6:0b1e` starts at `0E67F`, the routine starts at `0E67E` (QUAL 4)
- suggestion: `05D0:0000` has three names: `ApplyRandomAmount` (DC7 pas), `Gain` (DC5), `AmountEvent?` (DC6); DC7 also writes it out as pseudo-code though DC5 owns it; X1 reconciles (round 1 QUAL 4)
- suggestion: the `?` marking differs from DC5 (in the name there, in evidence or type here); `player_bc` has no `?` although Open question 4 says its meaning is unknown (round 1 QUAL 21)
- Nit: `dc7.notes.md` line 12 repeats "linear `0AB59` (`05D0:4E59`)" twice; "deducts `price*acres + last_amount`" is two RealSubs with the same value (SPEC 18, SPEC 20)
- Nit: the design comment in `KOM-13.md` was edited in place by commit 8453eb1, where the issue allows appending only (round 1 QUAL 20)
