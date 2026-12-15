# U256 shortcuts

[`84454410`](https://github.com/mihaieremia/rs-soroban-env/commit/844544102b3f10284e867aa6734030bf77587c1e) · [Compare builds](../../README.md) · [Raw budget](wide-budget.txt) · [166-call trace](wide.json)

[Draft PR](https://github.com/mihaieremia/rs-soroban-env/pull/4) · [Baseline](../base/README.md) · [Combined run](../combined/README.md)

## Full route

| Metric | Baseline | This build | Change |
|---|---:|---:|---:|
| Metered CPU | 729,481,681 | 497,584,461 | -31.8% |
| Peak metered bytes | 52,811,780 | 46,473,503 | -12.0% |
| Object visits | 876,306 | 876,306 | 0% |
| Median native instructions | 605.28M | 612.72M | +1.2% |
| Median time | 36.05 ms | 36.51 ms | +1.3% |

## All six routes

The first trial enforced 400,000,000 CPU units and 41,943,040 bytes. Totals and traces show the completed run. A failed first trial required higher limits to complete.

| Route | First trial | Metered CPU | Peak bytes | Calls | Evidence |
|---|---|---:|---:|---:|---|
| Forward API | Pass | 263,338,788 | 35,836,153 | 144 | [Budget](forward-budget.txt) · [Trace](forward.json) |
| Exact-output API | Pass | 244,115,364 | 27,699,486 | 140 | [Budget](fixed-budget.txt) · [Trace](fixed.json) |
| 25% weight | Over budget | 427,286,886 | 42,254,540 | 166 | [Budget](weight-25-budget.txt) · [Trace](weight-25.json) |
| 50% weight | Over budget | 434,421,250 | 42,616,707 | 166 | [Budget](weight-50-budget.txt) · [Trace](weight-50.json) |
| 75% weight | Over budget | 457,576,274 | 44,209,951 | 166 | [Budget](weight-75-budget.txt) · [Trace](weight-75.json) |
| Full forward weights | Over budget | 497,584,461 | 46,473,503 | 166 | [Budget](wide-budget.txt) · [Trace](wide.json) |

## Full route budget trials

| CPU cap | Memory cap in bytes | CPU used | Peak bytes | Result |
|---:|---:|---:|---:|---|
| 400,000,000 | 41,943,040 | 400,000,328 | 30,864,288 | CPU limit |
| 800,000,000 | 41,943,040 | 492,860,511 | 41,943,065 | Memory limit |
| 650,000,000 | 60,000,000 | 497,584,461 | 46,473,503 | Pass |

## Changes in metered CPU on the full route

| Cost | Baseline | This build | Difference |
|---|---:|---:|---:|
| `Int256AddSub` | 132,780,096 | 36,794,736 | -95,985,360 |
| `Int256Div` | 140,634,000 | 42,129,360 | -98,504,640 |
| `Int256Mul` | 14,698,737 | 12,136,413 | -2,562,324 |
| `Int256Shift` | 71,099,700 | 30,053,100 | -41,046,600 |
| `MemCmp` | 9,152,249 | 15,353,953 | +6,201,704 |
| **Total change** | | | **-231,897,220** |
