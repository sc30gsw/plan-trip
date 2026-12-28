# plan-trip

旅行計画アプリ。旅行の計画と、行き先・スポットの推薦を扱う。

## 用語

このリポジトリでは、次の用語を次の意味でだけ使う。

| 用語 | 意味 | 使う道具 |
| --- | --- | --- |
| 振る舞い | 前提、操作、観測できる結果の3つで決まる、利用者から見えるふるまい。`B-001` のような ID を持つ。 | なし |
| 実行可能仕様 | 合否を返すテストとして書いた振る舞い。仕様書はこれの集まりを指す。 | `e2e`、`cargo test`、`vp test` |
| オラクル | テストの合否を決める仕組み。CI ではモデルを呼ばず、毎回同じ結果を返す。 | locator の assertion、`e2e run --strict-cache` |
| プロパティ | 入力の全範囲で成り立つべき性質。ランダム生成した入力で確かめる。 | [proptest](https://github.com/proptest-rs/proptest) |
| 不変条件 | すべての到達可能な状態で成り立つべき性質。モデル検査で確かめる。 | [TLA+ / TLC](https://github.com/tlaplus/tlaplus)、[Kani](https://github.com/model-checking/kani) |
| 変異テスト | コードにわざとバグを入れ、テストが落ちるかを確かめる。落ちない検査は検査として数えない。 | [cargo-mutants](https://github.com/sourcefrog/cargo-mutants) |
| 試作 | 実験で決まる選択を決めるための使い捨てコード。型、シグネチャ、モジュール境界を書く。 | pstack `/architect` |
| 適合 | 仕様書とコードが一致していること。読んで判断せず、実行して判断する。 | 実行可能仕様、`ael check` |
| 決定記録 | 決定、理由、採らなかった案を残す記録。AEL の `Decision` で書く。 | [ADR](https://github.com/joelparkerhenderson/architecture-decision-record)、AEL |
| 境界検査 | モジュール間の禁止された依存を機械的に検出する検査。 | AEL の `forbids`、`ael check` |

## 開発プロセス

### 方針

- BDD で行うので、振る舞いを定義する（検証可能・決定論的な仕様を作る）。
- pstack `/architect` でプロトタイプ → 仕様書 → AEL（コードを正として照合し、確実に正しい仕様書から AEL を作る）。

### 振る舞いを BDD で定義する

1. 実装の前に、振る舞いを定義する。
2. 振る舞いは実行可能仕様として書く。順序や並行性が問題になる振る舞いは、不変条件として形式検証する。
3. 各実行可能仕様は、変異を入れたコードで落ちることを確かめる。
4. CI のオラクルはモデルを呼ばない。同じコミットでは、毎回同じ合否を返す。

Gherkin の `.feature` ファイルは使わない。仕様とテストの間に変換層が入り、ずれる場所が増えるため。

### 試作から仕様書、仕様書から AEL を作る

コードを正とする。仕様書は試作コードに対して実行して照合し、通ったものだけを AEL に変換する。

| 段階 | 入力 | 出力 | 次に進む条件 |
| --- | --- | --- | --- |
| 1. 試作（pstack `/architect`） | 決まった選択 | 型、シグネチャ、モジュール境界を書いた試作コード | コンパイルが通る。テストが通る。変異を入れるとテストが落ちる。 |
| 2. 仕様書 | 試作コード | 振る舞いの実行可能仕様と、形式検証のモデル | すべての仕様が試作コードに対して通る。各仕様が変異で落ちる。 |
| 3. AEL | 仕様書 | `.ael/` | `ael check` が終了コード 0 を返す。各 `Decision` が、それを確かめる仕様に紐づいている。 |

仕様書とコードが食い違ったら、仕様書を試作コードに合わせて直す。試作コード自体の誤りが疑われる場合は、試作を直して段階1からやり直す。

## 仕様と検証の置き場所

| 対象 | 場所 |
| --- | --- |
| 仕様書（正本） | [`docs/spec.md`](docs/spec.md)。`scripts/check-spec.sh` が検査との対応を確かめる。 |
| 振る舞いとプロパティの実行可能仕様 | [`api/domain/src/spec.rs`](api/domain/src/spec.rs) |
| 形式検証のモデル | [`spec/tla/OptimisticLock.tla`](spec/tla/OptimisticLock.tla) |
| e2e テスト | [`tests/*.e2e.ts`](tests)。[`e2e.config.ts`](e2e.config.ts) が Vite を起動する。`npm run test:e2e` で実行する。書く前に [`.agents/skills/e2e/SKILL.md`](.agents/skills/e2e/SKILL.md) を読む。 |
| 実装の形式検証（Kani） | [`api/domain/src/proofs.rs`](api/domain/src/proofs.rs)。`cargo kani -p plan-trip-domain` で検査する。 |
| API 型（OpenAPI） | 正は Rust の Axum ルートと `ToSchema` 型。[`scripts/gen-api.sh`](scripts/gen-api.sh) が [`api/openapi.yml`](api/openapi.yml) を書き出し、`@hey-api/openapi-ts` で [`src/api`](src/api) に型とクライアントを生成する。どちらも手で編集しない。API を変えたらこのスクリプトを実行してコミットする。古いままだと `cargo test` と CI の `api` ゲートが落ちる。 |
| AEL | [`.ael/system.k`](.ael/system.k) |
| コメント禁止の検査 | Rust は [`api/lint`](api/lint)、TypeScript は [`lint/no-comments.js`](lint/no-comments.js)。`// @ael-label` だけを許す。 |
| CI のゲート全体 | [`scripts/ci.sh`](scripts/ci.sh)。CI とローカルで同じコマンドを実行する。 |
| PR の検証結果 | [`scripts/pr-evidence/main.mjs`](scripts/pr-evidence/main.mjs) が生成し、PR 本文の `## Verification` に書く。画像と動画は `pr-evidence` ブランチに置く。手順は [`.claude/skills/pr-evidence/SKILL.md`](.claude/skills/pr-evidence/SKILL.md)。 |
| 状態遷移図の設定 | `spec/tla/*.chart.cfg`（図用の小さい範囲）と `spec/tla/*.view.ts`（表示ラベル） |

## フロントエンド（Solid 2）

ルートの Vite + Solid 2.0 SPA が、旅行候補の「あなたへのおすすめ」カルーセルを出す。

```bash
npm install
npm run dev    # http://localhost:3000
npm run build  # dist/client に静的出力
```

`src/App.tsx` がアプリ本体。`src/Document.tsx` が HTML シェル。推薦 UI は `src/recommendation/`。
