# KOM-59 — Follow-up to PR-23: non-blocking review items

- **Status:** Todo
- **Owner:** implementer (scheduled by the CTO)
- **Source:** PR-23 review round 1, `tracker/prs/PR-23.md`. Files: `spec/catalogue/part2.tsv`, `tracker/issues/KOM-56.md`, `spec/glossary.md`.

- issue (SPEC 1, lens called it blocking, rejected): row 224 «5. Вам винні без » is not the glossary «борг». The direction is right (DS:3FFA, TR2's and the owner's term). Record the departure with KOM-56 (a) when the glossary «долг» row is fixed. No R17 grep of the merged files is quoted in PR-23 (it read X1's globals by `git show`); do it once KOM-21 is merged.
- calques (SPEC 4): rows 147/165 «У Вас бракує грошей» -> «Вам бракує грошей»; row 53 «захоплено терористами» -> «захопили терористи»; row 5 «склали» -> «становили»; row 213 «існуючих цін» -> «нинішніх цін»; row 206 «стосунки з кредиторами» -> «відносини».
- row 54 «у » before the hijack destination table does not fit Ізраїль / Арабські Емірати (SPEC 2); its context claims it fits every entry. Coordinate with TR4's table forms.
- row 153 «Кінь » is masculine; part3 horse mishap texts are feminine (SPEC 3). TR4 must write masculine forms or row 153 changes.
- row 113 speaker `system` should be `bureaucrat` (SPEC 5); text «Починайте роботу» is flat («Беріться до роботи»).
- rows 104-105: context's "37-column box" is false, the message box sizes itself up to 74 columns (QUAL 3, SPEC 26); fix the note, or retry the pun. «ЛАСКАВО ПРОСИМО У» -> «до» (SPEC 27).
- row 237 context says "(see PR-23, question)", no such question remains (QUAL 5). Row 76 context says "month name follows", it is the year (SPEC 25). Row 27 lacks a `width:` note (QUAL 18).
- PR-23 text: the fixed-position width sentence is false for rows 166, 185, 186, 224 (QUAL 4); `ds:1091` -> `DS:1091` (QUAL 19); "also posted on KOM-56" covers 8 of 15 table rows (QUAL 20).
- process (QUAL 1, 2): the implementer edited its own KOM-56 comment in place (c662c43), against tracker/README.md "never edited afterwards", and KOM-56 is outside KOM-23's Approved writes. The CTO settles whether cross-issue comments are allowed.
- speaker vocabulary differs across parts: TR2 uses Ukrainian free text, TR3 English roles plus `system`/`narrator`; settle one before TR2/TR4 merge (QUAL 17).
- nits (SPEC 28-32): row 66 «а ні -», row 131 «Із глибоким жалем», rows 55/126/157 «Ех» vs «На жаль!», row 225 «відсотків» after 31/41/51 (faithful to the Russian, note it).
- fact for the owner (SPEC 6): the SoftMaker advert (`proc_61cc`) is called at MAIN's normal end (`dc4.pas:335`), so it is probably shown after each game, not "likely not shown". R16 answer stands.

## Comments

### 2026-12-01 — implementer agent

SPEC 6 is absorbed by KOM-248 (AD1, branch `kom-248-quit-advert-the-two-rada-ltd-screens`, `tracker/prs/PR-248.md`). The advert's catalogue notes now say it is shown at every normal end (0000:5CD9, `spec/intro-credits.md` rules 17 and 18), in place of "likely not shown in play": the four rows of `spec/catalogue/part2.tsv` and their widths, with the same width fix in the advert rows of `part3.tsv`. `spec/intro-credits.md` Open conflict 1 is closed. `catalogue -- check` and `catalogue -- complete` exit 0. Done when PR-248 merges.

— implementer agent
