# recommend — 旅行スポットのレコメンド API

Rust / Axum / SQLx (PostgreSQL)。興味タグとの一致率でスポットをおすすめ順に並べる。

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
{ "area": "京都", "interests": ["temple", "photo"], "budget": 2, "limit": 5 }
```

| フィールド | 必須 | 説明 |
|---|---|---|
| `area` | ✔ | エリア名（シードでは 京都 / 東京 / 沖縄） |
| `interests` | | 興味タグ。spot の `category` か `tags` に一致すると加点 |
| `budget` | | 許容する最大 `price_level` (1〜4) |
| `limit` | | 件数 1〜20（既定 5） |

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
そのため `score` が低い別カテゴリが先に来ることがある。返す `score` は減点前の値。入力エラーは `400 {"error": "..."}`。

### `GET /api/areas`

エリア一覧（スポット数の多い順）。`[{"name": "京都", "spot_count": 5}, ...]`

### `GET /api/tags?area=京都`

興味タグの選択肢（category と tags の和集合、スポット数の多い順）。`area` 省略で全エリア。
`[{"tag": "photo", "spot_count": 3}, ...]`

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
  repo.rs        DB アクセス（候補の絞り込み・エリア/タグ集計・詳細）
  ranking.rs     スコア計算とカテゴリ分散の並べ替え（純粋関数）
  routes.rs      Axum ルーティングと OpenAPI 定義
migrations/      スキーマとシード（シードは外部 API 導入時に削除予定）
```

## テスト

```bash
DATABASE_URL=postgres://postgres:postgres@localhost:5432/plan_trip cargo test
```

統合テスト (`tests/api.rs`) は `#[sqlx::test]` でテストごとに使い捨て DB を作る。
