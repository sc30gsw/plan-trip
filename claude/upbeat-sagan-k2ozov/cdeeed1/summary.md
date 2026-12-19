<!-- pr-evidence:start -->
## Verification

`node scripts/pr-evidence/main.mjs` をコミット `cdeeed1` で実行した結果（2026-12-19 14:47 UTC）。

| 区分 | 検証 | 結果 | 秒 | 補足 |
| --- | --- | --- | --- | --- |
| CI ゲート | no-comments | ✅ 成功 | 1 |  |
| CI ゲート | rustfmt | ✅ 成功 | 0 |  |
| CI ゲート | clippy | ✅ 成功 | 20 |  |
| CI ゲート | tests | ✅ 成功 | 14 |  |
| CI ゲート | mutants | ✅ 成功 | 247 |  |
| CI ゲート | kani | ✅ 成功 | 250 |  |
| CI ゲート | tla | ✅ 成功 | 1 |  |
| CI ゲート | spec | ✅ 成功 | 1 |  |
| CI ゲート | e2e | ✅ 成功 | 4 |  |
| CI ゲート | ael | ✅ 成功 | 0 |  |
| 状態遷移図 | OptimisticLock | ✅ 成功 |  |  |
| e2e | tests/example.e2e.ts > app opens | ✅ 成功 | 1 |  |
| e2e | tests/recommendation.e2e.ts > recommendation favorites > saves the second card shown as a favorite | ✅ 成功 | 1 |  |

### 状態遷移図: OptimisticLock

```mermaid
---
title: "楽観ロック: 同時編集の状態遷移"
---
stateDiagram-v2
  s0: 誰も編集していない
  s1: 編集中の人は全員最新版
  s2: 古い版で編集中の人がいる
  [*] --> s0
  s0 --> s1: 誰かが最新版を読み込む
  s1 --> s0: 更新が受理され version が進む
  s1 --> s2: 更新が受理され version が進む
  s2 --> s0: 古い版での更新が拒否される
  s2 --> s1: 古い版での更新が拒否される
```

<details><summary>TLC の結果</summary>

# OptimisticLock

TLC reached 52 states and 78 steps. The chart draws 3 states and 5 arrows.
The chart does not draw 28 steps that stay in one chart state.

## Rules that hold
TypeOK, NoLostUpdate, VersionCountsWrites, NoDeadlock

</details>

### e2e の画面と録画

**1. tests/example.e2e.ts > app opens**（✅ 成功）

[録画（webm）](runtime/01.webm)

**2. tests/recommendation.e2e.ts > recommendation favorites > saves the second card shown as a favorite**（✅ 成功）

<img src="runtime/02.png" width="640">

[録画（webm）](runtime/02.webm)


### ログ（末尾）

<details><summary>CI ゲート: no-comments（✅ 成功）</summary>

```text

```

</details>
<details><summary>CI ゲート: rustfmt（✅ 成功）</summary>

```text

```

</details>
<details><summary>CI ゲート: clippy（✅ 成功）</summary>

```text
Checking plan-trip-domain v0.0.0 (/home/user/plan-trip/api/domain)
    Checking plan-trip-lint v0.0.0 (/home/user/plan-trip/api/lint)
    Checking plan-trip-store v0.0.0 (/home/user/plan-trip/api/store)
    Checking plan-trip-server v0.0.0 (/home/user/plan-trip/api/server)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 19.57s
```

</details>
<details><summary>CI ゲート: tests（✅ 成功）</summary>

```text

     Running unittests src/lib.rs (target/debug/deps/plan_trip_store-4895d1250b1992b9)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests plan_trip_domain

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests plan_trip_lint

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests plan_trip_server

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests plan_trip_store

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

</details>
<details><summary>CI ゲート: mutants（✅ 成功）</summary>

```text
Found 137 mutants to test
ok       Unmutated baseline in 0s build + 0s test
 INFO Auto-set test timeout to 20s
137 mutants tested in 4m: 88 caught, 49 unviable
```

</details>
<details><summary>CI ゲート: kani（✅ 成功）</summary>

```text

VERIFICATION:- SUCCESSFUL
Verification Time: 144.02675s

Checking harness proofs::k003_set_role_keeps_an_owner...

VERIFICATION RESULT:
 ** 0 of 624 failed (6 unreachable)

VERIFICATION:- SUCCESSFUL
Verification Time: 91.10624s

Checking harness proofs::k002_update_accepts_only_current_version...

VERIFICATION RESULT:
 ** 0 of 53 failed

VERIFICATION:- SUCCESSFUL
Verification Time: 0.08833683s

Checking harness proofs::k001_role_permissions_nest...

VERIFICATION RESULT:
 ** 0 of 32 failed

VERIFICATION:- SUCCESSFUL
Verification Time: 0.07046543s

Manual Harness Summary:
Complete - 4 successfully verified harnesses, 0 failures, 4 total.
```

</details>
<details><summary>CI ゲート: tla（✅ 成功）</summary>

```text
Picked up JAVA_TOOL_OPTIONS: -Djavax.net.ssl.trustStore=/etc/ssl/certs/java/cacerts -Djavax.net.ssl.trustStoreType=JKS -Dhttps.proxyHost=127.0.0.1 -Dhttps.proxyPort=41175 -Dhttp.nonProxyHosts=localhost|127.0.0.1|::1|127.*|0.*|::|169.254.*|api.anthropic.com|api-staging.anthropic.com|api-pr-preview.anthropic.com|mcp-proxy.anthropic.com|mcp-proxy-staging.anthropic.com|registry.npmjs.org|jsr.io|npm.jsr.io|pypi.org|files.pythonhosted.org|index.crates.io|proxy.golang.org|host.docker.internal|10.*|172.16.*|172.17.*|172.18.*|172.19.*|172.20.*|172.21.*|172.22.*|172.23.*|172.24.*|172.25.*|172.26.*|172.27.*|172.28.*|172.29.*|172.30.*|172.31.*|192.168.*|100.64.0.0/10|*.svc.cluster.local|*.svc.cluster.local -Djdk.http.auth.tunneling.disabledSchemes= -Djdk.http.auth.proxying.disabledSchemes=
Picked up _JAVA_OPTIONS: -XX:+UnlockDiagnosticVMOptions -XX:DisableIntrinsic=_base64_encodeBlock,_base64_decodeBlock
TLC2 Version 2.19 of 08 August 2024 (rev: 5a47802)
Running breadth-first search Model-Checking with fp 67 and seed -1038168337133531057 with 4 workers on 4 cores with 3040MB heap and 64MB offheap memory [pid: 11423] (Linux 6.18.44-fc-v3140 amd64, Ubuntu 21.0.13.1 x86_64, MSBDiskFPSet, DiskStateQueue).
Parsing file /home/user/plan-trip/spec/tla/OptimisticLock.tla
Parsing file /tmp/Naturals.tla
Parsing file /tmp/Sequences.tla
Semantic processing of module Naturals
Semantic processing of module Sequences
Semantic processing of module OptimisticLock
Starting... (2026-12-19 14:47:00)
Computing initial states...
Finished computing initial states: 1 distinct state generated at 2026-12-19 14:47:00.
Model checking completed. No error has been found.
  Estimates of the probability that TLC did not check all reachable states
  because two distinct states had the same fingerprint:
  calculated (optimistic):  val = 8.4E-12
26377 states generated, 8792 distinct states found, 0 states left on queue.
The depth of the complete state graph search is 15.
The average outdegree of the complete state graph is 1 (minimum is 0, the maximum 3 and the 95th percentile is 3).
Finished in 00s at (2026-12-19 14:47:00)
```

</details>
<details><summary>CI ゲート: spec（✅ 成功）</summary>

```text

```

</details>
<details><summary>CI ゲート: e2e（✅ 成功）</summary>

```text
RUN  e2e v0.26.1 /home/user/plan-trip
      run 01a28ec5-40b2-7858-ae60-79769951fd36 · targets: web

 ✓ target "web" command at http://127.0.0.1:46605/ ready 1.58s
   ✓ |web| tests/example.e2e.ts > app opens 880ms
 ✓ |web| tests/example.e2e.ts (1 test) 880ms
   ✓ |web| tests/recommendation.e2e.ts > recommendation favorites > saves the second card shown as a favorite 1.06s
 ✓ |web| tests/recommendation.e2e.ts (1 test) 1.06s

 Test Files  2 passed (2)
      Tests  2 passed (2)
   Start at  14:47:01
   Duration  3.00s (startup 1.58s)
Screenshots  .e2e/results/recommendation-favorites-saves-the-second-card-1aba11e84ed96578/attempt-1/screenshots/001-end.png
```

</details>
<details><summary>CI ゲート: ael（✅ 成功）</summary>

```text
ael check: 32 entities | 0 active changes | 0 errors, 0 warnings
coverage:  88/88 public source symbols covered by component ownership or explicit anchors (100%)
verified by: 12/12 anchors resolved (not executed; run your test suite)
```

</details>
<details><summary>状態遷移図: OptimisticLock（✅ 成功）</summary>

```text
# OptimisticLock

TLC reached 52 states and 78 steps. The chart draws 3 states and 5 arrows.
The chart does not draw 28 steps that stay in one chart state.

## Rules that hold
TypeOK, NoLostUpdate, VersionCountsWrites, NoDeadlock
```

</details>

<!-- pr-evidence:end -->