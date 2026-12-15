# Soroban host metering for a 15-swap exact-output route

The baseline required **729,481,681 metered CPU units and 52,811,780 peak bytes**. All five changes together used **396,645,767 units and 32,640,158 bytes**. That left 0.84% CPU headroom in the local enforcing run.

[Compare 166 calls](invocations.csv) · [CPU by cost type](costs.csv) · [All 42 results](results/summary.json) · [Timing medians](results/timings.json) · [Samples](results/samples.json) · [Checksums](SHA256SUMS)

## Full route

Each draft was measured independently against [`cacb0a93`](https://github.com/mihaieremia/rs-soroban-env/commit/cacb0a9324ec193ea66926e8eb5cc921b06a0066). Only the last row combines changes. Select **Six routes** to inspect limit failures, changed cost categories and the other route traces.

| Build | Metered CPU | Peak bytes | Visits | Native instructions | Local evidence |
|---|---:|---:|---:|---:|---|
| Baseline | 729,481,681 | 52,811,780 | 876,306 | 605.28M | [Budget](results/base/wide-budget.txt) · [Trace](results/base/wide.json) · [Six routes](results/base/README.md) |
| [Typed 256-bit reads](https://github.com/mihaieremia/rs-soroban-env/pull/1) | 701,899,441 | 52,811,780 | 416,602 | 511.88M | [Budget](results/read/wide-budget.txt) · [Trace](results/read/wide.json) · [Six routes](results/read/README.md) |
| [Borrow executable for code TTL](https://github.com/mihaieremia/rs-soroban-env/pull/2) | 689,135,751 | 40,297,435 | 876,306 | 535.36M | [Budget](results/ttl/wide-budget.txt) · [Trace](results/ttl/wide.json) · [Six routes](results/ttl/README.md) |
| [Paged object tables](https://github.com/mihaieremia/rs-soroban-env/pull/3) | 696,471,157 | 51,492,780 | 876,306 | 616.40M | [Budget](results/pages/wide-budget.txt) · [Trace](results/pages/wide.json) · [Six routes](results/pages/README.md) |
| [U256 shortcuts](https://github.com/mihaieremia/rs-soroban-env/pull/4) | 497,584,461 | 46,473,503 | 876,306 | 612.72M | [Budget](results/unsigned/wide-budget.txt) · [Trace](results/unsigned/wide.json) · [Six routes](results/unsigned/README.md) |
| [Inline charging](https://github.com/mihaieremia/rs-soroban-env/pull/5) | 729,481,681 | 52,811,780 | 876,306 | 545.70M | [Budget](results/inline/wide-budget.txt) · [Trace](results/inline/wide.json) · [Six routes](results/inline/README.md) |
| **All five changes** | 396,645,767 | 32,640,158 | 416,602 | 421.47M | [Budget](results/combined/wide-budget.txt) · [Trace](results/combined/wide.json) · [Six routes](results/combined/README.md) |

The baseline and each standalone build passed the two API routes. The combined build passed all six. Paging and U256 shortcuts reduced metered CPU while increasing median native instructions by 1.8% and 1.2% respectively. Both need calibration. Inlining left all cost trackers unchanged.

## How to read the measurements

- **Workload.** We took the XLM output of a 100,000 sUSD forward quote as the exact-output target. The full route uses the forward pool weights to quote backwards and execute forwards. It spent 99,999.9999957 sUSD for 748,897.5378808 XLM. The three intermediate routes vary the sUSD/AQUA pool weight.
- **State.** A protocol 31 host used protocol 30 public state and cost tables from ledger 66,000,214, unchanged contract Wasm, recorded authorizations and a synthetic funded sender. These are local results. No transaction was submitted.
- **Limits.** We initialized `Budget::try_from_configs` with 400,000,000 CPU units and 41,943,040 bytes and ran `invoke_host_function`. Failed routes were retried with higher caps. The budget text shows the successful execution. Each JSON file records every attempt under `trials`. The peak comes from `get_mem_bytes_consumed`. Adding the gross allocation charges would overstate it.
- **Calls.** Each trace includes the call tree, `get_tracker` counters, settlement and a digest of the return value, ordered events and ledger effects including TTLs. The ordered calls and effects matched the baseline per route. Turning off tracing preserved every cost tracker.
- **Attribution.** The CSV uses exclusive CPU so nested calls count once. For the full route, the host budget also includes work outside the root frame. That work accounts for 12,031,083 CPU units with paging and 12,034,404 otherwise. The JSON also reports inclusive CPU, which counts descendants.
- **Native work.** We measured retired instructions with the macOS arm64 process counter around the invocation. We rotated build order over seven batches of 15 runs, discarded the first three per batch and reported the median of 84 runs per build. All timing runs used 800M CPU units, 60,000,000 bytes, a fresh budget and a warm module cache.

The [combined patch](combined.patch) shows the exact source changes used together, including the shared arithmetic macro and resource expectations. The four metering changes have no activation gates. The local fit does not establish production pricing or validator acceptance.
