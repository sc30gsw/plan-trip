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
| 仕様書（生成物） | [`docs/spec.md`](docs/spec.md)。`scripts/gen-spec.sh` で生成する。 |
| 振る舞いとプロパティの実行可能仕様 | [`api/domain/src/spec.rs`](api/domain/src/spec.rs)、[`api/server/src/spec.rs`](api/server/src/spec.rs) |
| OpenAPI 文書（生成物） | [`api/openapi.json`](api/openapi.json)。`UPDATE_OPENAPI=1 cargo test b037` で書き直す。 |
| 形式検証のモデル | [`spec/tla/OptimisticLock.tla`](spec/tla/OptimisticLock.tla) |
| AEL | [`.ael/system.k`](.ael/system.k) |
| CI のゲート全体 | [`scripts/ci.sh`](scripts/ci.sh)。CI とローカルで同じコマンドを実行する。 |

## API（Rust / Axum）

`api/server` が旅行計画の REST API を出す。ゴールは「その日時に何をしているか」を返すこと。時刻はすべて日本時間（+09:00）。

```bash
cd api
cargo run -p plan-trip-server   # http://127.0.0.1:8080（PLAN_TRIP_ADDR で変更）。OpenAPI は /openapi.json
```

| メソッドとパス | 内容 |
| --- | --- |
| `POST /trips` | 旅行を作る。`{"title": "京都", "start_date": "2026-12-24", "days": 3}` |
| `GET /trips/{trip_id}` | 旅行とすべての予定を返す。 |
| `POST /trips/{trip_id}/items` | 予定を追加する。`{"day": 0, "kind": {"type": "activity"}, "title": "清水寺", "slot": {"start": "10:00", "minutes": 90}}`。`day` は0始まり。`slot` を省くと時間のない予定になる。 |
| `GET /trips/{trip_id}/now?at=2026-12-24T10:45:00+09:00` | その日時にしている予定（`current`）と、次に始まる予定（`next`）を返す。`at` は時差付きの RFC 3339。省くとサーバーの現在時刻。 |

`now` の応答の `status` は `during_trip`、`before_trip`、`after_trip` のどれか。予定の時間は開始を含み終了を含まない。日付をまたぐ予定（宿泊、夜行バス）は翌日の時刻でも `current` に入る。振る舞いの一覧は [`docs/spec.md`](docs/spec.md) の B-019 から B-037 と P-004、P-005。

いまは旅行をメモリに置くので、サーバーを再起動すると消える。Google OAuth、権限チェック、Turso への保存は未実装。

## フロントエンド（Solid 2）

ルートの Vite + Solid 2.0 SPA が、旅行候補の「あなたへのおすすめ」カルーセルを出す。

```bash
npm install
npm run dev    # http://localhost:3000
npm run build  # dist/client に静的出力
```

`src/App.tsx` がアプリ本体。`src/Document.tsx` が HTML シェル。推薦 UI は `src/recommendation/`。
