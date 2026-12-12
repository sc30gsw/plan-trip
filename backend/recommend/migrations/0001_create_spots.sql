-- 観光スポット。MVPでは自前DB＋シード。後で外部API由来のデータに置き換える前提で
-- external_source / external_id を持たせておく。
CREATE TABLE spots (
    id              UUID PRIMARY KEY,
    name            TEXT        NOT NULL,
    area            TEXT        NOT NULL,             -- 例: 京都, 東京, 沖縄
    category        TEXT        NOT NULL,             -- 例: temple, food, nature
    tags            TEXT[]      NOT NULL DEFAULT '{}',
    description     TEXT        NOT NULL DEFAULT '',
    price_level     SMALLINT    NOT NULL CHECK (price_level BETWEEN 1 AND 4),
    external_source TEXT,
    external_id     TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (external_source, external_id)
);

CREATE INDEX spots_area_idx ON spots (area);
CREATE INDEX spots_tags_idx ON spots USING GIN (tags);
