# Typed 256-bit reads

[`8415fb91`](https://github.com/mihaieremia/rs-soroban-env/commit/8415fb91811ff31fc9529ded3fb6ba89d0c5fbc1) · [Compare builds](../../README.md) · [Raw budget](wide-budget.txt) · [166-call trace](wide.json)

[Draft PR](https://github.com/mihaieremia/rs-soroban-env/pull/1) · [Baseline](../base/README.md) · [Combined run](../combined/README.md)

## Full route

| Metric | Baseline | This build | Change |
|---|---:|---:|---:|
| Metered CPU | 729,481,681 | 701,899,441 | -3.8% |
| Peak metered bytes | 52,811,780 | 52,811,780 | 0% |
| Object visits | 876,306 | 416,602 | -52.5% |
| Median native instructions | 605.28M | 511.88M | -15.4% |
| Median time | 36.05 ms | 31.50 ms | -12.6% |

## All six routes

The first trial enforced 400,000,000 CPU units and 41,943,040 bytes. Totals and traces show the completed run. A failed first trial required higher limits to complete.

| Route | First trial | Metered CPU | Peak bytes | Calls | Evidence |
|---|---|---:|---:|---:|---|
| Forward API | Pass | 317,544,440 | 37,555,387 | 144 | [Budget](forward-budget.txt) · [Trace](forward.json) |
| Exact-output API | Pass | 334,782,908 | 30,498,810 | 140 | [Budget](fixed-budget.txt) · [Trace](fixed.json) |
| 25% weight | Over budget | 595,004,310 | 47,461,346 | 166 | [Budget](weight-25-budget.txt) · [Trace](weight-25.json) |
| 50% weight | Over budget | 605,767,378 | 47,935,581 | 166 | [Budget](weight-50-budget.txt) · [Trace](weight-50.json) |
| 75% weight | Over budget | 639,888,642 | 49,868,197 | 166 | [Budget](weight-75-budget.txt) · [Trace](weight-75.json) |
| Full forward weights | Over budget | 701,899,441 | 52,811,780 | 166 | [Budget](wide-budget.txt) · [Trace](wide.json) |

## Full route budget trials

| CPU cap | Memory cap in bytes | CPU used | Peak bytes | Result |
|---:|---:|---:|---:|---|
| 400,000,000 | 41,943,040 | 400,001,280 | 25,854,460 | CPU limit |
| 800,000,000 | 41,943,040 | 638,228,410 | 41,943,237 | Memory limit |
| 650,000,000 | 60,000,000 | 650,000,665 | 43,688,786 | CPU limit |
| 710,000,000 | 60,000,000 | 701,899,441 | 52,811,780 | Pass |

## Changes in metered CPU on the full route

| Cost | Baseline | This build | Difference |
|---|---:|---:|---:|
| `VisitObject` | 52,578,360 | 24,996,120 | -27,582,240 |
| **Total change** | | | **-27,582,240** |
