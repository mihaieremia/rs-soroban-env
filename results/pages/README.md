# Paged object tables

[`896268e7`](https://github.com/mihaieremia/rs-soroban-env/commit/896268e76e29d7e4cc1f69ad1879aba51032a7e0) · [Compare builds](../../README.md) · [Raw budget](wide-budget.txt) · [166-call trace](wide.json)

[Draft PR](https://github.com/mihaieremia/rs-soroban-env/pull/3) · [Baseline](../base/README.md) · [Combined run](../combined/README.md)

## Full route

| Metric | Baseline | This build | Change |
|---|---:|---:|---:|
| Metered CPU | 729,481,681 | 696,471,157 | -4.5% |
| Peak metered bytes | 52,811,780 | 51,492,780 | -2.5% |
| Object visits | 876,306 | 876,306 | 0% |
| Median native instructions | 605.28M | 616.40M | +1.8% |
| Median time | 36.05 ms | 36.39 ms | +0.9% |

## All six routes

The first trial enforced 400,000,000 CPU units and 41,943,040 bytes. Totals and traces show the completed run. A failed first trial required higher limits to complete.

| Route | First trial | Metered CPU | Peak bytes | Calls | Evidence |
|---|---|---:|---:|---:|---|
| Forward API | Pass | 310,256,921 | 36,928,819 | 144 | [Budget](forward-budget.txt) · [Trace](forward.json) |
| Exact-output API | Pass | 332,303,103 | 29,931,378 | 140 | [Budget](fixed-budget.txt) · [Trace](fixed.json) |
| 25% weight | Over budget | 589,860,218 | 46,349,146 | 166 | [Budget](weight-25-budget.txt) · [Trace](weight-25.json) |
| 50% weight | Over budget | 600,641,611 | 46,806,509 | 166 | [Budget](weight-50-budget.txt) · [Trace](weight-50.json) |
| 75% weight | Over budget | 634,456,490 | 48,666,269 | 166 | [Budget](weight-75-budget.txt) · [Trace](weight-75.json) |
| Full forward weights | Over budget | 696,471,157 | 51,492,780 | 166 | [Budget](wide-budget.txt) · [Trace](wide.json) |

## Full route budget trials

| CPU cap | Memory cap in bytes | CPU used | Peak bytes | Result |
|---:|---:|---:|---:|---|
| 400,000,000 | 41,943,040 | 400,000,043 | 25,166,626 | CPU limit |
| 800,000,000 | 41,943,040 | 640,139,013 | 41,697,283 | Memory limit |
| 650,000,000 | 60,000,000 | 650,002,982 | 42,679,205 | CPU limit |
| 710,000,000 | 60,000,000 | 696,471,157 | 51,492,780 | Pass |

## Changes in metered CPU on the full route

| Cost | Baseline | This build | Difference |
|---|---:|---:|---:|
| `MemAlloc` | 98,229,717 | 61,096,442 | -37,133,275 |
| `MemCpy` | 13,908,220 | 18,030,971 | +4,122,751 |
| **Total change** | | | **-33,010,524** |
