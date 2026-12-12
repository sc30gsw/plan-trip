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

`score` は興味タグのうち spot に一致した割合 (0.0〜1.0、興味なしなら 0.5)。並び順は `score` 降順 → 名前。入力エラーは `400 {"error": "..."}`。

### `GET /health` → `ok`

## 構成

```
src/
  domain.rs      データの形（API 契約）
  repo.rs        候補の絞り込み（エリア・予算、最大 50 件）
  ranking.rs     スコア計算と並べ替え（純粋関数）
  routes.rs      Axum ルーティング
migrations/      スキーマとシード（シードは外部 API 導入時に削除予定）
```

## テスト

```bash
DATABASE_URL=postgres://postgres:postgres@localhost:5432/plan_trip cargo test
```

統合テスト (`tests/api.rs`) は `#[sqlx::test]` でテストごとに使い捨て DB を作る。
