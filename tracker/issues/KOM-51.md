# KOM-51 — Follow-up to PR-8: non-blocking review items

- **Status:** Todo
- **Owner:** implementer (scheduled by the CTO)
- **Source:** PR-8 review rounds 1 and 2, `tracker/prs/PR-8.md` § review records. None of these is a class (a), (b) or (c) item. Files: `re/decomp/dc2.*`. Items fixed in the fix round are not repeated.

Items:
- issue: `PR-8.md` cites R11 item 2 for the DC10 classification deferral, which R11 does not rule; cite the KOM-8 design note for it (QUAL 1, round 2)
- issue: `dc2.globals.tsv` keys are base constants, so ten keys (0564, 4018, 401e, 4186, 430c, 4348, 437e, 43f6, 44f2, 4510) fall inside another row's storage; round 1 answered with a note only. X1 (KOM-21) settles one key rule (round 1 QUAL 4, round 2 QUAL 3; hunt 2 H2-5)
- issue: names against the glossary: `cash` for the ds:44f2 label «счету» (`account`), `rate` vs `interest`, loan/borrow and deposit/lend mixed (round 1 QUAL 2; check whether the fix round settled it)
- note: `PR-8.md` completeness-check command `.venv/bin/python -I check.py` fails as written (script is outside the repository) and `dc2.pas:44` has a restating comment (round 2 QUAL 2)
- note: Open questions 1 and 2 are marked "Settled" but stay in the Open questions list; move or relabel (QUAL 18, SPEC 23)
- Nit: `dc2.notes.md:37` names `PoorPlayerTip` twice; the new address `0ab6:1021` / `0bb81` is written three ways; Open question 6 "not traced by me" hedge can go (QUAL 16, 17, 19; SPEC 22, 24)
- note: the "Вы бедны" message appears for cash above 50000.0 as compiled (Open question 3); a remake must reproduce it as is
- note: after a quit or a bankruptcy the date is set to 1 Jan outside the tick, so a due date on 1 Jan is not tested that year (fault of the original, in the notes)
