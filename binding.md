# Binding — Komersant remake

**Every role session reads this first.** The role files and `conventions.md` come from
`<roles>` (`agents/<role>.md`,
`conventions.md`). They cite keys, and this table says what each key means for this project.
A key marked **gap** has no instance yet. A role that needs it stops and says so.

Placeholders (no absolute paths or personal details in the repository, R71): `<root>` is this repository's checkout; `<roles>` is a checkout of the `claude-agent-roles` repository; `<roles-hub>` its parent folder; `<scratch>` an agent scratch folder outside the repository; `<skills>` the local Claude skills folder; `~` the user's home.

| key | instance | how to read it |
|---|---|---|
| `conventions` | `claude-agent-roles/conventions.md` | read in full |
| `organization-rules` | `<root>/docs/rules/organization-rules.md` | read in full |
| `project-rules` | `<root>/docs/rules/project-rules.md` | read in full; it has a **Values** section |
| `build-process` | `<root>/docs/rules/build-process.md` | read in full; it states how this project departs from the roles' design |
| `standards` | `<root>/docs/rules/standards.md` | read section by section; it names the book rule files it binds |
| `anti-patterns` | `<root>/docs/rules/standards.md` § Anti-patterns | — |
| `contracts` | `<root>/spec/` | the behaviour specification of the original game. **gap until M1 delivers it** |
| `architecture` | `<root>/docs/architecture.md` | **gap until M1 delivers it** |
| `architecture-pack` | — | **gap**, not needed in M1 |
| `decision-records` | `<root>/tracker/decisions/DR-<n>.md` | one file per decision; the record is final only after an owner ruling |
| `component-versions` | `<root>/docs/component-versions.md` | — |
| `tracker` | `<root>/tracker/` | see `tracker/README.md` for its layout |
| `register`, `register-index`, `register-numbering` | `<root>/tracker/rulings.md` | owner rulings `R<n>`, numbered in order, never renumbered |
| coordinator | the owner's chat session (R21, R31) | relays owner answers, starts and routes the roles' work; decides technical questions within approved scope, in writing on the issue, open to challenge in review (R31); records rulings only from explicit owner answers |
| commit identity | `<role> agent <role>@commers.local` (R20) | set both `user.name` and `user.email`; the owner's identity only on the owner's own commits |
| hunt log | `<root>/tracker/hunts.md` | written by the tech lead (scope and probes after each merge, results after each hunt); read-only for the hunter. A hunt runs every 3 merges (R9) |
| `reviews` | `<root>/tracker/outside-reviews/` | read only the file the owner names |
| `integration-branch` | git branch `main` in `<root>` | — |
| `forge` | the local git repository at `<root>` | a "pull request" is a branch plus `tracker/prs/PR-<n>.md` (see `build-process`) |
| `forge-identity`, `forge-write-tools`, `release-branch` | — | **gap**, no remote forge in M1 |
| `stand` | DOSBox running `original/` (the reference) and the repository's own test runner | DOSBox-X 2026.10.01 (Homebrew) with the VCLOCK virtual clock (R19), driven by `tools/stand`, decoded by `tools/screen`; see `build-process` § Stand |
| `bench`, `store` | — | **gap**, not needed in M1 |
