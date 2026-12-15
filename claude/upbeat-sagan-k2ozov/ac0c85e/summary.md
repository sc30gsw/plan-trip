<!-- pr-evidence:start -->
## Verification

`node scripts/pr-evidence/main.mjs` をコミット `ac0c85e` で実行した結果（2026-12-15 14:17 UTC）。

| 区分 | 検証 | 結果 | 秒 | 補足 |
| --- | --- | --- | --- | --- |
| CI ゲート | rustfmt | ✅ 成功 | 0 |  |
| CI ゲート | clippy | ✅ 成功 | 4 |  |
| CI ゲート | tests | ✅ 成功 | 3 |  |
| CI ゲート | mutants | ✅ 成功 | 25 |  |
| CI ゲート | tla | ✅ 成功 | 2 |  |
| CI ゲート | spec-freshness | ✅ 成功 | 0 |  |
| CI ゲート | ael | ❌ 失敗 | 2 |  |
| 状態遷移図 | OptimisticLock | ✅ 成功 |  |  |
| 動作確認 | おすすめを表示する | ✅ 成功 | 1 |  |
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

<details><summary>CI ゲート: rustfmt（✅ 成功）</summary>

```text

```

</details>
<details><summary>CI ゲート: clippy（✅ 成功）</summary>

```text
Checking plan-trip-domain v0.0.0 (/home/user/plan-trip/api/domain)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 3.14s
```

</details>
<details><summary>CI ゲート: tests（✅ 成功）</summary>

```text
running 21 tests
test spec::b001_owner_can_do_everything ... ok
test spec::b004_creator_is_owner ... ok
test spec::b005_last_owner_is_kept ... ok
test spec::b003_viewer_views_only ... ok
test spec::b002_editor_edits_plan_only ... ok
test spec::b007_invite_adds_member_with_role ... ok
test spec::b006_second_owner_allows_demotion ... ok
test spec::b009_item_day_within_trip ... ok
test spec::b008_trip_length_bounds ... ok
test spec::b011_update_with_current_version ... ok
test spec::b010_title_not_blank ... ok
test spec::b012_stale_update_conflicts ... ok
test spec::b013_japan_only ... ok
test spec::b015_rank_by_probability_then_id ... ok
test spec::b016_rank_rejects_length_mismatch ... ok
test spec::b014_shortlist_filters_and_caps ... ok
test spec::b018_adopt_candidate ... ok
test spec::b017_rank_rejects_non_probability ... ok
test spec::p002_rank_is_permutation ... ok
test spec::p001_version_counts_accepted_updates ... ok
test spec::p003_rank_is_sorted ... ok

test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

   Doc-tests plan_trip_domain

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

</details>
<details><summary>CI ゲート: mutants（✅ 成功）</summary>

```text
Found 45 mutants to test
ok       Unmutated baseline in 0s build + 0s test
 INFO Auto-set test timeout to 20s
45 mutants tested in 25s: 39 caught, 6 unviable
```

</details>
<details><summary>CI ゲート: tla（✅ 成功）</summary>

```text
Picked up JAVA_TOOL_OPTIONS: -Djavax.net.ssl.trustStore=/etc/ssl/certs/java/cacerts -Djavax.net.ssl.trustStoreType=JKS -Dhttps.proxyHost=127.0.0.1 -Dhttps.proxyPort=45051 -Dhttp.nonProxyHosts=localhost|127.0.0.1|::1|127.*|0.*|::|169.254.*|api.anthropic.com|api-staging.anthropic.com|api-pr-preview.anthropic.com|mcp-proxy.anthropic.com|mcp-proxy-staging.anthropic.com|registry.npmjs.org|jsr.io|npm.jsr.io|pypi.org|files.pythonhosted.org|index.crates.io|proxy.golang.org|host.docker.internal|10.*|172.16.*|172.17.*|172.18.*|172.19.*|172.20.*|172.21.*|172.22.*|172.23.*|172.24.*|172.25.*|172.26.*|172.27.*|172.28.*|172.29.*|172.30.*|172.31.*|192.168.*|100.64.0.0/10|*.svc.cluster.local|*.svc.cluster.local -Djdk.http.auth.tunneling.disabledSchemes= -Djdk.http.auth.proxying.disabledSchemes=
Picked up _JAVA_OPTIONS: -XX:+UnlockDiagnosticVMOptions -XX:DisableIntrinsic=_base64_encodeBlock,_base64_decodeBlock
TLC2 Version 2.19 of 08 August 2024 (rev: 5a47802)
Running breadth-first search Model-Checking with fp 19 and seed -7445064087081659926 with 4 workers on 4 cores with 3040MB heap and 64MB offheap memory [pid: 9894] (Linux 6.18.44-fc-v1782 amd64, Ubuntu 21.0.13.1 x86_64, MSBDiskFPSet, DiskStateQueue).
Parsing file /home/user/plan-trip/spec/tla/OptimisticLock.tla
Parsing file /tmp/Naturals.tla
Parsing file /tmp/Sequences.tla
Semantic processing of module Naturals
Semantic processing of module Sequences
Semantic processing of module OptimisticLock
Starting... (2026-12-15 14:17:31)
Computing initial states...
Finished computing initial states: 1 distinct state generated at 2026-12-15 14:17:32.
Model checking completed. No error has been found.
  Estimates of the probability that TLC did not check all reachable states
  because two distinct states had the same fingerprint:
  calculated (optimistic):  val = 8.4E-12
26377 states generated, 8792 distinct states found, 0 states left on queue.
The depth of the complete state graph search is 14.
The average outdegree of the complete state graph is 1 (minimum is 0, the maximum 3 and the 95th percentile is 3).
Finished in 01s at (2026-12-15 14:17:32)
```

</details>
<details><summary>CI ゲート: spec-freshness（✅ 成功）</summary>

```text

```

</details>
<details><summary>CI ゲート: ael（❌ 失敗）</summary>

```text
    escalate_hint: Escalate to an architect if a new component or `[ael] ignore` pattern in `.ael/kcl.mod` is required.
    doc: ael doc bind/unowned-file
  [ERROR] bind/unowned-file: source file `src/App.tsx` has no component ownership glob (src/App.tsx:1)
    fix_in_code: Assign the source file to an owning `impl.Bind(ref.component("<id>")) { owns = [impl.glob("...")] }` glob or move the file inside an existing component's owned paths.
    escalate_hint: Escalate to an architect if a new component or `[ael] ignore` pattern in `.ael/kcl.mod` is required.
    doc: ael doc bind/unowned-file
  [ERROR] bind/unowned-file: source file `src/Document.tsx` has no component ownership glob (src/Document.tsx:1)
    fix_in_code: Assign the source file to an owning `impl.Bind(ref.component("<id>")) { owns = [impl.glob("...")] }` glob or move the file inside an existing component's owned paths.
    escalate_hint: Escalate to an architect if a new component or `[ael] ignore` pattern in `.ael/kcl.mod` is required.
    doc: ael doc bind/unowned-file
  [ERROR] bind/unowned-file: source file `src/recommendation/RecommendationSection.tsx` has no component ownership glob (src/recommendation/RecommendationSection.tsx:1)
    fix_in_code: Assign the source file to an owning `impl.Bind(ref.component("<id>")) { owns = [impl.glob("...")] }` glob or move the file inside an existing component's owned paths.
    escalate_hint: Escalate to an architect if a new component or `[ael] ignore` pattern in `.ael/kcl.mod` is required.
    doc: ael doc bind/unowned-file
  [ERROR] bind/unowned-file: source file `src/recommendation/offers.ts` has no component ownership glob (src/recommendation/offers.ts:1)
    fix_in_code: Assign the source file to an owning `impl.Bind(ref.component("<id>")) { owns = [impl.glob("...")] }` glob or move the file inside an existing component's owned paths.
    escalate_hint: Escalate to an architect if a new component or `[ael] ignore` pattern in `.ael/kcl.mod` is required.
    doc: ael doc bind/unowned-file
  [ERROR] bind/unowned-file: source file `src/recommendation/paths.ts` has no component ownership glob (src/recommendation/paths.ts:1)
    fix_in_code: Assign the source file to an owning `impl.Bind(ref.component("<id>")) { owns = [impl.glob("...")] }` glob or move the file inside an existing component's owned paths.
    escalate_hint: Escalate to an architect if a new component or `[ael] ignore` pattern in `.ael/kcl.mod` is required.
    doc: ael doc bind/unowned-file
  [ERROR] bind/unowned-file: source file `src/recommendation/types.ts` has no component ownership glob (src/recommendation/types.ts:1)
    fix_in_code: Assign the source file to an owning `impl.Bind(ref.component("<id>")) { owns = [impl.glob("...")] }` glob or move the file inside an existing component's owned paths.
    escalate_hint: Escalate to an architect if a new component or `[ael] ignore` pattern in `.ael/kcl.mod` is required.
    doc: ael doc bind/unowned-file
  [ERROR] bind/unowned-file: source file `vite.config.ts` has no component ownership glob (pure re-export/barrel file with no concrete declarations; exclude via `[ael] ignore` in `.ael/kcl.mod` if intentional) (vite.config.ts:1)
    fix_in_code: Assign the source file to an owning `impl.Bind(ref.component("<id>")) { owns = [impl.glob("...")] }` glob or move the file inside an existing component's owned paths.
    escalate_hint: Escalate to an architect if a new component or `[ael] ignore` pattern in `.ael/kcl.mod` is required.
    doc: ael doc bind/unowned-file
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