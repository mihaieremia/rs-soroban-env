# Soroban swap replay results

Each draft was measured independently against [fork main](https://github.com/mihaieremia/rs-soroban-env/commit/cacb0a9324ec193ea66926e8eb5cc921b06a0066). The first three numeric columns show the 166-frame fixed-output sUSD → XLM swap. Savings are median percentage reductions over 186 basic swaps.

|Build and raw data|CPU|Peak bytes|Visits|Basic CPU saved|Basic peak saved|Code|
|---|---:|---:|---:|---:|---:|---|
|[baseline](baseline/results.csv)|729,481,681|52,811,780|876,306|0.000%|0.000%|main|
|[share-storage-snapshots](share-storage-snapshots/results.csv)|729,061,980|51,192,924|876,306|0.079%|0.469%|[source](https://github.com/mihaieremia/rs-soroban-env/commit/44b018239eb693571a673b2cea158d05102cc9d1)|
|[check-map-neighbors](check-map-neighbors/results.csv)|720,372,224|52,811,780|837,342|1.174%|0.000%|[source](https://github.com/mihaieremia/rs-soroban-env/commit/f0d7d6ff8410d5fa0d3134022c1598feb770c603)|
|[borrow-frame-instance](borrow-frame-instance/results.csv)|727,277,749|52,118,877|876,306|0.998%|1.446%|[source](https://github.com/mihaieremia/rs-soroban-env/commit/f7f125c070ce783754fbe0fff5342be67787f2c9)|
|[batch-ledger-maps](batch-ledger-maps/results.csv)|729,136,093|51,876,245|876,306|0.119%|0.323%|[source](https://github.com/mihaieremia/rs-soroban-env/commit/6401d84ae5d342bf7947a4a00bee4cfbd03f4011)|
|[return-wide-integers](return-wide-integers/results.csv)|727,869,661|52,811,780|849,439|0.089%|0.000%|[source](https://github.com/mihaieremia/rs-soroban-env/commit/42740f2a204841184e71a3a7f1dedba27765c8fa)|
|[validate-frame-references](validate-frame-references/results.csv)|720,116,701|52,811,780|720,223|0.618%|0.000%|[source](https://github.com/mihaieremia/rs-soroban-env/commit/64a6d3496a7f136b8ba74bf2a1dca7e5f3b17f28)|
|[reuse-u256-remainder](reuse-u256-remainder/results.csv)|665,376,977|51,396,866|876,306|1.461%|0.126%|[source](https://github.com/mihaieremia/rs-soroban-env/commit/f25c1b42e8eecb176d74bebba3e600cdf98a94e4)|
|[skip-zero-budget-writes](skip-zero-budget-writes/results.csv)|729,481,681|52,811,780|876,306|0.000%|0.000%|[source](https://github.com/mihaieremia/rs-soroban-env/commit/9c8d3d7daa8fd1a246ce5bbd54113c2ff8e83b23)|
|[reserve-xdr-buffers](reserve-xdr-buffers/results.csv)|729,481,681|52,811,780|876,306|0.000%|0.000%|[source](https://github.com/mihaieremia/rs-soroban-env/commit/9f91e289cc18503d93450c8c9187af841cfaeee3)|
|[inline-vm-boundaries](inline-vm-boundaries/results.csv)|729,481,681|52,811,780|876,306|0.000%|0.000%|[source](https://github.com/mihaieremia/rs-soroban-env/commit/23a0e50880ef169ad239d496b42fe44614cb49ef)|
|[drafts-combined](drafts-combined/results.csv)|645,133,179|48,149,572|654,392|4.908%|2.584%|[patch](drafts-combined/source.patch)|
|[storage-combined](storage-combined/results.csv)|356,529,993|29,019,430|194,688|31.903%|23.347%|[patch](storage-combined/source.patch)|

## Combined builds

- **drafts-combined** integrates the ten implementations above, reconciling overlapping integer macro edits. The wide route still exceeds 400M CPU and 40 MiB.
- **storage-combined** adds shared rollback maps to the earlier experimental stack including typed reads, arithmetic, object and allocation changes. It saves another 419,701 CPU and 1,618,856 peak bytes over that stack. This separate experiment fits both thresholds locally. Comparison charges rise from 192,839 to 235,520 versus main.

The patches capture host source for replay. Combined builds were checked by replay only. Each standalone draft also passed host library tests with and without testutils.

## Measurement

Local release replays use unchanged contract Wasm. Six large routes use captured ledger 66,000,214 state and cost parameters (P30) with the fork's P31 host. The widest route reconstructs a 100,000 sUSD quote with 15 swaps. Compare completed runs with raised ceilings where needed. These are experimental host charges and give no assurance of mainnet acceptance or fees.

Each directory contains six JSON invocation traces, the widest raw budget and 194 CSV rows. The ordered contract and function trees matched. Generated cases matched effects digests. The two historical rows identify transactions by hash. Running the six large routes without tracing reproduced the cost trackers. Allocations and visits count host charges.

[Native medians](native.csv) and [samples](native.json) cover only the three drafts with identical metering and main on arm64 macOS. Three rotated batches of 15 wide runs discard the first three per batch. A separate allocator batch uses the same warmup. Native counts are retired instructions, ns is elapsed time, gross is requested bytes and binary size includes the profiler. Local timing is noisy.

## Tradeoffs

- **share-storage-snapshots** Each replacement now allocates a handle. Write-heavy calls with little nesting can cost more.
- **check-map-neighbors** Relies on the input map being ordered. The wide replay removes 95,958 comparison charges.
- **borrow-frame-instance** The entire entry stays live until frame exit. Nested writes must preserve the original view. Native asset and test frames still own their instances.
- **batch-ledger-maps** Duplicate keys can leave unused capacity. Reverse order still requires quadratic movement.
- **return-wide-integers** Internal helper traces can change. Checked arithmetic still returns void on failure.
- **validate-frame-references** Research draft. Correctness depends on append-only tables and validation at every registration path. Native callers retain their checks.
- **reuse-u256-remainder** Research draft. The cache charges 112 bytes per VM plus copies and comparisons. Of 186 basic cases, 84 used more CPU and 90 more peak memory. Hit and miss costs need calibration.
- **skip-zero-budget-writes** Depends on CPU remaining nonrefundable. Median elapsed time increased in this sample.
- **reserve-xdr-buffers** Gross requested bytes increased by 6,368 and median elapsed time increased. Tiny payloads can waste capacity.
- **inline-vm-boundaries** The local profiler binary grew by 153,360 bytes. The result depends on compiler and target.
