# Borrow executable for code TTL

[`65ccaec2`](https://github.com/mihaieremia/rs-soroban-env/commit/65ccaec21ff898612cf15d9f48b17848c8c02c0c) · [Compare builds](../../README.md) · [Raw budget](wide-budget.txt) · [166-call trace](wide.json)

[Draft PR](https://github.com/mihaieremia/rs-soroban-env/pull/2) · [Baseline](../base/README.md) · [Combined run](../combined/README.md)

## Full route

| Metric | Baseline | This build | Change |
|---|---:|---:|---:|
| Metered CPU | 729,481,681 | 689,135,751 | -5.5% |
| Peak metered bytes | 52,811,780 | 40,297,435 | -23.7% |
| Object visits | 876,306 | 876,306 | 0% |
| Median native instructions | 605.28M | 535.36M | -11.6% |
| Median time | 36.05 ms | 32.37 ms | -10.2% |

## All six routes

The first trial enforced 400,000,000 CPU units and 41,943,040 bytes. Totals and traces show the completed run. A failed first trial required higher limits to complete.

| Route | First trial | Metered CPU | Peak bytes | Calls | Evidence |
|---|---|---:|---:|---:|---|
| Forward API | Pass | 290,167,362 | 26,411,245 | 144 | [Budget](forward-budget.txt) · [Trace](forward.json) |
| Exact-output API | Pass | 320,807,350 | 22,503,744 | 140 | [Budget](fixed-budget.txt) · [Trace](fixed.json) |
| 25% weight | Over budget | 580,457,920 | 35,888,401 | 166 | [Budget](weight-25-budget.txt) · [Trace](weight-25.json) |
| 50% weight | Over budget | 591,395,268 | 36,268,496 | 166 | [Budget](weight-50-budget.txt) · [Trace](weight-50.json) |
| 75% weight | Over budget | 626,059,532 | 37,918,692 | 166 | [Budget](weight-75-budget.txt) · [Trace](weight-75.json) |
| Full forward weights | Over budget | 689,135,751 | 40,297,435 | 166 | [Budget](wide-budget.txt) · [Trace](wide.json) |

## Full route budget trials

| CPU cap | Memory cap in bytes | CPU used | Peak bytes | Result |
|---:|---:|---:|---:|---|
| 400,000,000 | 41,943,040 | 400,004,547 | 21,030,559 | CPU limit |
| 800,000,000 | 41,943,040 | 689,135,751 | 40,297,435 | Pass |

## Changes in metered CPU on the full route

| Cost | Baseline | This build | Difference |
|---|---:|---:|---:|
| `MemAlloc` | 98,229,717 | 62,628,542 | -35,601,175 |
| `MemCpy` | 13,908,220 | 9,163,465 | -4,744,755 |
| **Total change** | | | **-40,345,930** |
