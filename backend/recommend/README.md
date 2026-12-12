# recommend — 旅行スポットのレコメンド API

Rust / Axum / SQLx (PostgreSQL)。判断は TypeSafe AI の **Jev** に任せ、未設定・障害時はルールベースに自動で切り替える。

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
    "score": 1.0, "confidence": 1.0, "judged_by": "rule" } ] }
```

並び順は `score` 降順 → `confidence` 降順 → 名前。入力エラーは `400 {"error": "..."}`。

### `GET /health` → `ok`

## 構成

```
src/
  domain.rs      データの形（API 契約）
  repo.rs        候補の絞り込み（エリア・予算、最大 50 件）
  judge/         判定器: Judge trait / RuleJudge / JevJudge / FallbackJudge
  ranking.rs     判断結果の並べ替え（純粋関数）
  routes.rs      Axum ルーティング
migrations/      スキーマとシード（シードは外部 API 導入時に削除予定）
```

## Jev について

`src/judge/jev.rs` の `wire` モジュールに通信形式を閉じ込めている。
エンドポイント `POST {JEV_BASE_URL}/v1/systemone`・`model`/`state`/`questions`・小文字の question type までは確認済みだが、
**レスポンス形式と認証ヘッダは公式ドキュメント未確認の仮置き**。API キー取得後に docs.typesafe.ai と照合して直すこと。

## テスト

```bash
DATABASE_URL=postgres://postgres:postgres@localhost:5432/plan_trip cargo test
```

統合テスト (`tests/api.rs`) は `#[sqlx::test]` でテストごとに使い捨て DB を作る。
