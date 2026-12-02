# Tracker

The project's record. Everything a role decides, asks or reports is written here; nothing else survives a run.

| path | holds |
|---|---|
| `milestones/M<n>.md` | milestone, stories and acceptance criteria (owner), comments appended below |
| `decisions/DR-<n>.md` | decision record (CTO), architect challenges and answers appended in order |
| `rulings.md` | owner rulings `R<n>`, append-only |
| `issues/KOM-<n>.md` | one task: what, story criteria traced, rulings, dependencies, status, comments |
| `prs/PR-<n>.md` | branch name, description (`conventions` §12), review rounds, merge line |
| `defects/D-<n>.md` | QA defects, each with the executed run that produced it |
| `outside-reviews/` | outside review pages the owner hands in |
| `reports/` | pulse updates and milestone reports |

Comments are appended with a heading `### <date> — <role> agent` and are never edited afterwards.
