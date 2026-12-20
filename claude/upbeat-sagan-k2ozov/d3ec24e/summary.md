<!-- pr-evidence:start -->
## Verification

`node scripts/pr-evidence/main.mjs` をコミット `d3ec24e` で実行した結果（2026-12-20 02:28 UTC）。

| 区分 | 検証 | 結果 | 秒 | 補足 |
| --- | --- | --- | --- | --- |
| CI ゲート | no-comments | ✅ 成功 | 5 |  |
| CI ゲート | rustfmt | ✅ 成功 | 0 |  |
| CI ゲート | clippy | ✅ 成功 | 19 |  |
| CI ゲート | tests | ✅ 成功 | 17 |  |
| CI ゲート | mutants | ✅ 成功 | 266 |  |
| CI ゲート | kani | ✅ 成功 | 285 |  |
| CI ゲート | tla | ✅ 成功 | 1 |  |
| CI ゲート | spec | ✅ 成功 | 0 |  |
| CI ゲート | e2e | ✅ 成功 | 6 |  |
| CI ゲート | ael | ✅ 成功 | 1 |  |
| 状態遷移図 | OptimisticLock | ✅ 成功 |  |  |
| e2e | tests/example.e2e.ts > app opens | ✅ 成功 | 1 |  |
| e2e | tests/recommendation.e2e.ts > recommendation favorites > saves the second card shown as a favorite | ✅ 成功 | 1 |  |
| e2e | tests/recommendation.e2e.ts > recommendation favorites > removes the second card shown from favorites | ✅ 成功 | 1 |  |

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

**3. tests/recommendation.e2e.ts > recommendation favorites > removes the second card shown from favorites**（✅ 成功）

<img src="runtime/03.png" width="640">

[録画（webm）](runtime/03.webm)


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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 19.55s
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
Verification Time: 170.71768s

Checking harness proofs::k003_set_role_keeps_an_owner...

VERIFICATION RESULT:
 ** 0 of 624 failed (6 unreachable)

VERIFICATION:- SUCCESSFUL
Verification Time: 95.336296s

Checking harness proofs::k002_update_accepts_only_current_version...

VERIFICATION RESULT:
 ** 0 of 53 failed

VERIFICATION:- SUCCESSFUL
Verification Time: 0.119132094s

Checking harness proofs::k001_role_permissions_nest...

VERIFICATION RESULT:
 ** 0 of 32 failed

VERIFICATION:- SUCCESSFUL
Verification Time: 0.06712637s

Manual Harness Summary:
Complete - 4 successfully verified harnesses, 0 failures, 4 total.
```

</details>
<details><summary>CI ゲート: tla（✅ 成功）</summary>

```text
Picked up JAVA_TOOL_OPTIONS: -Djavax.net.ssl.trustStore=/etc/ssl/certs/java/cacerts -Djavax.net.ssl.trustStoreType=JKS -Dhttps.proxyHost=127.0.0.1 -Dhttps.proxyPort=36197 -Dhttp.nonProxyHosts=localhost|127.0.0.1|::1|127.*|0.*|::|169.254.*|api.anthropic.com|api-staging.anthropic.com|api-pr-preview.anthropic.com|mcp-proxy.anthropic.com|mcp-proxy-staging.anthropic.com|registry.npmjs.org|jsr.io|npm.jsr.io|pypi.org|files.pythonhosted.org|index.crates.io|proxy.golang.org|host.docker.internal|10.*|172.16.*|172.17.*|172.18.*|172.19.*|172.20.*|172.21.*|172.22.*|172.23.*|172.24.*|172.25.*|172.26.*|172.27.*|172.28.*|172.29.*|172.30.*|172.31.*|192.168.*|100.64.0.0/10|*.svc.cluster.local|*.svc.cluster.local -Djdk.http.auth.tunneling.disabledSchemes= -Djdk.http.auth.proxying.disabledSchemes=
Picked up _JAVA_OPTIONS: -XX:+UnlockDiagnosticVMOptions -XX:DisableIntrinsic=_base64_encodeBlock,_base64_decodeBlock
TLC2 Version 2.19 of 08 August 2024 (rev: 5a47802)
Running breadth-first search Model-Checking with fp 121 and seed 2200648763037556492 with 4 workers on 4 cores with 3040MB heap and 64MB offheap memory [pid: 10629] (Linux 6.18.44-fc-v3140 amd64, Ubuntu 21.0.13.1 x86_64, MSBDiskFPSet, DiskStateQueue).
Parsing file /home/user/plan-trip/spec/tla/OptimisticLock.tla
Parsing file /tmp/Naturals.tla
Parsing file /tmp/Sequences.tla
Semantic processing of module Naturals
Semantic processing of module Sequences
Semantic processing of module OptimisticLock
Starting... (2026-12-20 02:28:10)
Computing initial states...
Finished computing initial states: 1 distinct state generated at 2026-12-20 02:28:10.
Model checking completed. No error has been found.
  Estimates of the probability that TLC did not check all reachable states
  because two distinct states had the same fingerprint:
  calculated (optimistic):  val = 8.4E-12
26377 states generated, 8792 distinct states found, 0 states left on queue.
The depth of the complete state graph search is 14.
The average outdegree of the complete state graph is 1 (minimum is 0, the maximum 3 and the 95th percentile is 3).
Finished in 00s at (2026-12-20 02:28:11)
```

</details>
<details><summary>CI ゲート: spec（✅ 成功）</summary>

```text

```

</details>
<details><summary>CI ゲート: e2e（✅ 成功）</summary>

```text
RUN  e2e v0.26.1 /home/user/plan-trip
      run 01a29147-33b0-71af-b177-d1bb055e13e4 · targets: web

 ✓ target "web" command at http://127.0.0.1:42395/ ready 1.85s
   ✓ |web| tests/example.e2e.ts > app opens 905ms
 ✓ |web| tests/example.e2e.ts (1 test) 905ms
   ✓ |web| tests/recommendation.e2e.ts > recommendation favorites > saves the second card shown as a favorite 1.10s
   ✓ |web| tests/recommendation.e2e.ts > recommendation favorites > removes the second card shown from favorites 639ms
 ✓ |web| tests/recommendation.e2e.ts (2 tests) 1.74s

 Test Files  2 passed (2)
      Tests  3 passed (3)
   Start at  02:28:13
   Duration  4.01s (startup 1.85s)
Screenshots  .e2e/results/recommendation-favorites-saves-the-second-card-1aba11e84ed96578/attempt-1/screenshots/001-end.png
             .e2e/results/recommendation-favorites-removes-the-second-a1cdd76ef2e1ea25/attempt-1/screenshots/001-end.png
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