# All five changes

[Combined source diff](../../combined.patch) · [Compare builds](../../README.md) · [Raw budget](wide-budget.txt) · [166-call trace](wide.json)

This local build applies all five changes to `cacb0a93`. Its trace reports the baseline revision with a `-dirty` suffix because the changes were applied together in a local checkout. The linked patch contains the exact combined host source changes.

## Full route

| Metric | Baseline | This build | Change |
|---|---:|---:|---:|
| Metered CPU | 729,481,681 | 396,645,767 | -45.6% |
| Peak metered bytes | 52,811,780 | 32,640,158 | -38.2% |
| Object visits | 876,306 | 416,602 | -52.5% |
| Median native instructions | 605.28M | 421.47M | -30.4% |
| Median time | 36.05 ms | 27.30 ms | -24.3% |

## All six routes

The first trial enforced 400,000,000 CPU units and 41,943,040 bytes. Totals and traces show the completed run. A failed first trial required higher limits to complete.

| Route | First trial | Metered CPU | Peak bytes | Calls | Evidence |
|---|---|---:|---:|---:|---|
| Forward API | Pass | 202,966,411 | 24,065,443 | 144 | [Budget](forward-budget.txt) · [Trace](forward.json) |
| Exact-output API | Pass | 192,061,221 | 19,136,988 | 140 | [Budget](fixed-budget.txt) · [Trace](fixed.json) |
| 25% weight | Pass | 339,257,784 | 29,569,395 | 166 | [Budget](weight-25-budget.txt) · [Trace](weight-25.json) |
| 50% weight | Pass | 345,155,913 | 29,820,550 | 166 | [Budget](weight-50-budget.txt) · [Trace](weight-50.json) |
| 75% weight | Pass | 364,200,552 | 31,058,518 | 166 | [Budget](weight-75-budget.txt) · [Trace](weight-75.json) |
| Full forward weights | Pass | 396,645,767 | 32,640,158 | 166 | [Budget](wide-budget.txt) · [Trace](wide.json) |

## Full route budget trials

| CPU cap | Memory cap in bytes | CPU used | Peak bytes | Result |
|---:|---:|---:|---:|---|
| 400,000,000 | 41,943,040 | 396,645,767 | 32,640,158 | Pass |

## Changes in metered CPU on the full route

| Cost | Baseline | This build | Difference |
|---|---:|---:|---:|
| `Int256AddSub` | 132,780,096 | 36,794,736 | -95,985,360 |
| `Int256Div` | 140,634,000 | 42,129,360 | -98,504,640 |
| `Int256Mul` | 14,698,737 | 12,136,413 | -2,562,324 |
| `Int256Shift` | 71,099,700 | 30,053,100 | -41,046,600 |
| `MemAlloc` | 98,229,717 | 25,495,267 | -72,734,450 |
| `MemCmp` | 9,152,249 | 15,353,953 | +6,201,704 |
| `MemCpy` | 13,908,220 | 13,286,216 | -622,004 |
| `VisitObject` | 52,578,360 | 24,996,120 | -27,582,240 |
| **Total change** | | | **-332,835,914** |
