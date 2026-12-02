# KOM-83 — Follow-up to PR-33: non-blocking review items

- **Status:** Todo
- **Owner:** QA (wording in spec/checklist.md), coordinator (records); the CTO schedules it
- **Source:** PR-33 (KOM-33) reviews. None blocks.

## spec/checklist.md (Observed wording)
- :63 "also identical in a second run at load1 3.11": that run is the planted-fault run (before S1, doctored `final`, not in the repo), not a repeat. Reword.
- :72 "equal prices and account to S1": the screen shows no prices; say "account, fees, rates and BC".
- :83 S3 "two `-` rows, all 0, twelve empty slots": columns 2 to 5 sit under the box; twelve comes from the prediction. Say so.
- :110 S5: rows 2 to 6 and the cursor are hidden by the box, say so as the other blocks do; "three blanks before 2540" is one literal space plus the two `Str(x:6:0)` blanks.
- :6 header says every scenario carries an Observed block; S6 to S11 only after PR-34.
- run.in of S1 has `final main.txt`, while "How to read a scenario" says there is no `final` line; accept it or reword.

## Records
- The coordinator's answers (scope question Q1: recorded run files; load gate raised to 4.5, S4 started at 3.76) are not on KOM-33; PR-33 says they are.
- The planted-fault run (exit 1) and S1's "final screen matches" are in no `meta.txt`; the planted fault cannot be re-checked.
