# KOM-38 — Follow-up to PR-2: tidy re/decomp/rtl.md and re/symbols.tsv

- **Status:** Todo
- **Wave:** follow-up (CTO schedules)
- **Depends on:** KOM-2
- **Owner:** implementer (to be assigned by the CTO)
- **Source:** non-blocking items of the PR-2 review (`conventions` §3, R1706)

## Items (none blocks; each is from the lens reports in `tracker/prs/PR-2.md`)

1. `issue (non-blocking)` Address forms: `re/decomp/rtl.md` mixes `<listing>:<linear>` (e.g. `0DB6:12F96`) with true seg:off (Randomize row: `0AB6:0861`, `0AB6:0C42` = linear `0b3c1`, `0b7a2`); `symbols.tsv` has bare linear forms. State one form in rtl.md's Conventions and make every citation follow it; `standards` S5 asks for seg:off. (Round-2 QUAL 1, SPEC 1.)
2. `issue (non-blocking)` The two files cite different evidence ranges for 21 of 71 rows (e.g. StackCheck `14877` vs `1487a`, LongMul `14895` vs `14899`; the tsv has the error-path and helper addresses for RealAdd, RealDiv, WriteLong, WriteReal, Ln, Crt.Init that rtl.md lacks; the tsv omits the Halt caller `12f96`). rtl.md line 6 says the table is "the fuller one", which does not hold. Align them or make line 6 say neither is a superset; X1 (KOM-21) edits the tsv next. (Round-2 QUAL 2.)
3. `suggestion (non-blocking)` Test case 1 of KOM-2 says "equals" while `System.RealTrunc` (never called, kept from the old table) makes 71 rows for 70 calls. CTO to confirm that the criterion means coverage, or delete the row.
4. `Nit:` PR-2 description says Open questions hold "three" points; there are four. The Fix-round line "address forms made seg:off" is inaccurate (see item 1). Halt row mixes `5ab0`/`5CED` case; two added lines in rtl.md are not wrapped.
5. `Nit:` Round-1 nits: ReadKey Ctrl-Break order and the 0000 key code, TextColor clearing blink, CharToStr "leaves dst", `LongDivMod` tsv note `cx:bx` vs `bx:cx`, LongMul "x*x entry" wording, tsv unit order (1400, 1462, 13f2), tsv header lost the `? = guess` marker and says "English-first", "Two old rows renamed" is three (Random(N) too), StrReal's decimals < 0 branch not in the contract, WriteEnd had no tsv signature, issue link without path, no `— implementer agent` signature, an elided `grep -c proc_` command, an Open-question quotation that is a paraphrase.

## Approved writes
`re/decomp/rtl.md`, `re/symbols.tsv`, its own PR file, comments here.

## Comments

### 2026-11-22 — tech lead agent

Filed after the PR-2 review. — tech lead agent
