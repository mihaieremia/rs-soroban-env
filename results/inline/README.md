# Inline charging

[`21e1f41a`](https://github.com/mihaieremia/rs-soroban-env/commit/21e1f41ae02df16e04434476a7b0b24c06187b0b) · [Compare builds](../../README.md) · [Raw budget](wide-budget.txt) · [166-call trace](wide.json)

[Draft PR](https://github.com/mihaieremia/rs-soroban-env/pull/5) · [Baseline](../base/README.md) · [Combined run](../combined/README.md)

## Full route

| Metric | Baseline | This build | Change |
|---|---:|---:|---:|
| Metered CPU | 729,481,681 | 729,481,681 | 0% |
| Peak metered bytes | 52,811,780 | 52,811,780 | 0% |
| Object visits | 876,306 | 876,306 | 0% |
| Median native instructions | 605.28M | 545.70M | -9.8% |
| Median time | 36.05 ms | 35.08 ms | -2.7% |

## All six routes

The first trial enforced 400,000,000 CPU units and 41,943,040 bytes. Totals and traces show the completed run. A failed first trial required higher limits to complete.

| Route | First trial | Metered CPU | Peak bytes | Calls | Evidence |
|---|---|---:|---:|---:|---|
| Forward API | Pass | 326,113,700 | 37,555,387 | 144 | [Budget](forward-budget.txt) · [Trace](forward.json) |
| Exact-output API | Pass | 346,649,168 | 30,498,810 | 140 | [Budget](fixed-budget.txt) · [Trace](fixed.json) |
| 25% weight | Over budget | 617,783,850 | 47,461,346 | 166 | [Budget](weight-25-budget.txt) · [Trace](weight-25.json) |
| 50% weight | Over budget | 629,023,198 | 47,935,581 | 166 | [Budget](weight-50-budget.txt) · [Trace](weight-50.json) |
| 75% weight | Over budget | 664,593,462 | 49,868,197 | 166 | [Budget](weight-75-budget.txt) · [Trace](weight-75.json) |
| Full forward weights | Over budget | 729,481,681 | 52,811,780 | 166 | [Budget](wide-budget.txt) · [Trace](wide.json) |

## Full route budget trials

| CPU cap | Memory cap in bytes | CPU used | Peak bytes | Result |
|---:|---:|---:|---:|---|
| 400,000,000 | 41,943,040 | 400,000,108 | 24,419,727 | CPU limit |
| 800,000,000 | 41,943,040 | 664,204,570 | 41,943,237 | Memory limit |
| 650,000,000 | 60,000,000 | 650,000,058 | 40,483,158 | CPU limit |
| 710,000,000 | 60,000,000 | 710,001,981 | 46,428,154 | CPU limit |
| 800,000,000 | 60,000,000 | 729,481,681 | 52,811,780 | Pass |

## Changes in metered CPU on the full route

Every cost tracker matched the baseline.
