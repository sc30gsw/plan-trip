# recommend — 旅行スポットのレコメンド API

Rust / Axum / SQLx (PostgreSQL)。興味タグとの一致率でスポットをおすすめ順に並べる。

計画側との連携仕様（振る舞い B-101〜B-113 と、それを確かめるテスト）は [docs/integration-spec.md](docs/integration-spec.md)。

## 起動

```bash
cd backend
docker compose up -d db
cd recommend
cp .env.example .env && set -a && . ./.env && set +a
cargo run        # 起動時にマイグレーション（スキーマ＋シード）が走る
```

## API

### `POST /api/recommendations`

```json
{ "area": "京都", "interests": ["temple", "photo"], "budget": 2, "limit": 5,
  "exclude_spot_ids": ["00000000-0000-0000-0000-000000000001"] }
```

| フィールド | 必須 | 説明 |
|---|---|---|
| `area` | ✔ | エリア名（シードでは 京都 / 東京 / 沖縄） |
| `interests` | | 興味タグ。spot の `category` か `tags` に一致すると加点 |
| `budget` | | 許容する最大 `price_level` (1〜4) |
| `limit` | | 件数 1〜20（既定 5） |
| `exclude_spot_ids` | | おすすめから外すスポット ID（旅程に入っているスポットなど）。最大 100 件。存在しない ID や別エリアの ID はエラーにせず無視する |

知らないフィールドを送ると `400`（`exclude_spot_id` のような綴り間違いで、除外が黙って効かないのを防ぐ）。

レスポンス:

```json
{ "recommendations": [
  { "spot": { "id": "…", "name": "伏見稲荷大社", "area": "京都", "category": "temple",
              "tags": ["temple","history","photo","hiking"], "description": "…", "price_level": 1 },
    "score": 1.0 } ] }
```

`score` は興味タグのうち spot に一致した割合 (0.0〜1.0、興味なしなら 0.5)。

並び順は基本 `score` 降順だが、同じカテゴリばかり並ばないように、既に選んだカテゴリは
1 件ごとに 0.25 減点して比べる（`ranking::SAME_CATEGORY_PENALTY`）。
そのため `score` が低い別カテゴリが先に来ることがある。
ただし興味を指定したとき、1 つも一致しないスポット（`score` 0.0）は、一致するスポットを出し尽くすまで出さない。
返す `score` は減点前の値。入力エラーは `400 {"error": "..."}`。

### `GET /api/areas`

エリア一覧（スポット数の多い順）。`[{"name": "京都", "spot_count": 5}, ...]`

### `GET /api/tags?area=京都`

興味タグの選択肢（category と tags の和集合、スポット数の多い順）。`area` 省略で全エリア。
`[{"tag": "photo", "spot_count": 3}, ...]`

### `GET /api/spots?ids=a,b,c`

複数スポットをまとめて取得する（計画側が旅程のスポットを表示する用）。ID はカンマ区切りで最大 100 件。
`spots` はリクエストの `ids` の順（重複は 1 件にまとめる）。見つからない ID はエラーにせず `missing_ids` に入れる。
`ids` が空、または UUID でない値を含むと `400`。

```json
{ "spots": [ { "id": "…", "name": "清水寺", "...": "..." } ],
  "missing_ids": ["00000000-0000-0000-0000-0000000000ff"] }
```

### `GET /api/spots/{id}`

スポット詳細。存在しなければ `404`、ID が UUID でなければ `400`。

### `GET /api/openapi.json`

OpenAPI 3.1 の仕様。コードから自動生成されるので常に実装と一致する。
画面側はここから型を生成できる（例: `npx openapi-typescript http://localhost:8080/api/openapi.json -o api.d.ts`）。

### `GET /health` → `ok`

## 構成

```
src/
  domain.rs      データの形（API 契約）
  repo.rs        DB アクセス（候補の絞り込み・エリア/タグ集計・詳細）。候補はエリア・予算・除外 ID で
                 絞ったあと、カテゴリごとに一致した興味の数が多い順→名前順で上位 limit 件だけ取る
                 （同じカテゴリからは最大 limit 件しか選ばれないので、全件を並べたのと同じ結果になる）
  ranking.rs     スコア計算とカテゴリ分散の並べ替え（純粋関数）
  routes.rs      Axum ルーティングと OpenAPI 定義
migrations/      スキーマとシード
```

シードのスポット ID は、外部 API のデータを入れるときも削除したり別のスポットに振り直したりしない。
計画側の旅程がこの ID を持っているため（連携仕様 §1.1）。外部データとは `external_source` / `external_id` で対応づける。
（`0002_seed_spots.sql` のコメントには「削除予定」とあるが、適用済みのマイグレーションは編集できないので、こちらを正とする）

## テスト

Docker を使わずにローカルの PostgreSQL で動かす場合:

```bash
service postgresql start
su postgres -c "psql -c \"ALTER USER postgres PASSWORD 'postgres'\""
su postgres -c "createdb plan_trip"
export DATABASE_URL=postgres://postgres:postgres@localhost/plan_trip
```

```bash
DATABASE_URL=postgres://postgres:postgres@localhost/plan_trip cargo test
```

統合テスト (`tests/api.rs`) は `#[sqlx::test]` でテストごとに使い捨て DB を作る。
