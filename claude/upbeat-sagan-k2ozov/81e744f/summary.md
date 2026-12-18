<!-- pr-evidence:start -->
## Verification

`node scripts/pr-evidence/main.mjs` をコミット `81e744f` で実行した結果（2026-12-18 01:35 UTC）。

| 区分 | 検証 | 結果 | 秒 | 補足 |
| --- | --- | --- | --- | --- |
| CI ゲート | no-comments | ❌ 失敗 | 0 |  |
| CI ゲート | rustfmt | ✅ 成功 | 0 |  |
| CI ゲート | clippy | ✅ 成功 | 1 |  |
| CI ゲート | tests | ✅ 成功 | 61 |  |
| CI ゲート | mutants | ✅ 成功 | 224 |  |
| CI ゲート | kani | ✅ 成功 | 193 |  |
| CI ゲート | tla | ✅ 成功 | 1 |  |
| CI ゲート | spec | ✅ 成功 | 0 |  |
| CI ゲート | ael | ✅ 成功 | 0 |  |
| 状態遷移図 | OptimisticLock | ✅ 成功 |  |  |
| 動作確認 | おすすめを表示する | ✅ 成功 | 0 |  |
| 動作確認 | 2ページ目に送る | ✅ 成功 | 0 |  |
| 動作確認 | お気に入りに残す | ✅ 成功 | 0 |  |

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

### 動作確認の画面

**1. おすすめを表示する**（✅ 成功）

<img src="runtime/01.png" width="640">

**2. 2ページ目に送る**（✅ 成功）

<img src="runtime/02.png" width="640">

**3. お気に入りに残す**（✅ 成功）

<img src="runtime/03.png" width="640">

[操作の録画（webm）](runtime/video.webm)

### ログ（末尾）

<details><summary>CI ゲート: no-comments（❌ 失敗）</summary>

```text
Failed to parse oxlint configuration file.

  x Failed to parse config /home/user/plan-trip/api/lint/no-comments.oxlintrc.json with error Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

</details>
<details><summary>CI ゲート: rustfmt（✅ 成功）</summary>

```text

```

</details>
<details><summary>CI ゲート: clippy（✅ 成功）</summary>

```text
Checking plan-trip-domain v0.0.0 (/home/user/plan-trip/api/domain)
    Checking plan-trip-store v0.0.0 (/home/user/plan-trip/api/store)
    Checking plan-trip-server v0.0.0 (/home/user/plan-trip/api/server)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.59s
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
Verification Time: 123.0438s

Checking harness proofs::k003_set_role_keeps_an_owner...

VERIFICATION RESULT:
 ** 0 of 624 failed (6 unreachable)

VERIFICATION:- SUCCESSFUL
Verification Time: 66.45914s

Checking harness proofs::k002_update_accepts_only_current_version...

VERIFICATION RESULT:
 ** 0 of 53 failed

VERIFICATION:- SUCCESSFUL
Verification Time: 0.07691014s

Checking harness proofs::k001_role_permissions_nest...

VERIFICATION RESULT:
 ** 0 of 32 failed

VERIFICATION:- SUCCESSFUL
Verification Time: 0.044196013s

Manual Harness Summary:
Complete - 4 successfully verified harnesses, 0 failures, 4 total.
```

</details>
<details><summary>CI ゲート: tla（✅ 成功）</summary>

```text
Picked up JAVA_TOOL_OPTIONS: -Djavax.net.ssl.trustStore=/etc/ssl/certs/java/cacerts -Djavax.net.ssl.trustStoreType=JKS -Dhttps.proxyHost=127.0.0.1 -Dhttps.proxyPort=46137 -Dhttp.nonProxyHosts=localhost|127.0.0.1|::1|127.*|0.*|::|169.254.*|api.anthropic.com|api-staging.anthropic.com|api-pr-preview.anthropic.com|mcp-proxy.anthropic.com|mcp-proxy-staging.anthropic.com|registry.npmjs.org|jsr.io|npm.jsr.io|pypi.org|files.pythonhosted.org|index.crates.io|proxy.golang.org|host.docker.internal|10.*|172.16.*|172.17.*|172.18.*|172.19.*|172.20.*|172.21.*|172.22.*|172.23.*|172.24.*|172.25.*|172.26.*|172.27.*|172.28.*|172.29.*|172.30.*|172.31.*|192.168.*|100.64.0.0/10|*.svc.cluster.local|*.svc.cluster.local -Djdk.http.auth.tunneling.disabledSchemes= -Djdk.http.auth.proxying.disabledSchemes=
Picked up _JAVA_OPTIONS: -XX:+UnlockDiagnosticVMOptions -XX:DisableIntrinsic=_base64_encodeBlock,_base64_decodeBlock
TLC2 Version 2.19 of 08 August 2024 (rev: 5a47802)
Running breadth-first search Model-Checking with fp 46 and seed -956326167487759896 with 4 workers on 4 cores with 3040MB heap and 64MB offheap memory [pid: 16929] (Linux 6.18.44-fc-v2836 amd64, Ubuntu 21.0.13.1 x86_64, MSBDiskFPSet, DiskStateQueue).
Parsing file /home/user/plan-trip/spec/tla/OptimisticLock.tla
Parsing file /tmp/Naturals.tla
Parsing file /tmp/Sequences.tla
Semantic processing of module Naturals
Semantic processing of module Sequences
Semantic processing of module OptimisticLock
Starting... (2026-12-18 01:35:32)
Computing initial states...
Finished computing initial states: 1 distinct state generated at 2026-12-18 01:35:33.
Model checking completed. No error has been found.
  Estimates of the probability that TLC did not check all reachable states
  because two distinct states had the same fingerprint:
  calculated (optimistic):  val = 8.4E-12
26377 states generated, 8792 distinct states found, 0 states left on queue.
The depth of the complete state graph search is 16.
The average outdegree of the complete state graph is 1 (minimum is 0, the maximum 3 and the 95th percentile is 3).
Finished in 00s at (2026-12-18 01:35:33)
```

</details>
<details><summary>CI ゲート: spec（✅ 成功）</summary>

```text

```

</details>
<details><summary>CI ゲート: ael（✅ 成功）</summary>

```text
ael check: 31 entities | 0 active changes | 0 errors, 0 warnings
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