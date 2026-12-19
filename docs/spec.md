# 仕様書

仕様の正本。ID ごとに、合否を返す検査を1つ書く。`scripts/check-spec.sh` が、各行の検査が存在すること、ID 付きの検査がすべて行を持つことを確かめる。

## 振る舞い（B）とプロパティ（P）

| ID | 振る舞い | 検査 |
| --- | --- | --- |
| B-001 | Owner は閲覧、予定の編集、メンバー管理、旅行の削除のすべてができる。 | `cargo test b001_owner_can_do_everything` |
| B-002 | Editor は閲覧と予定の編集ができ、メンバー管理と旅行の削除はできない。 | `cargo test b002_editor_edits_plan_only` |
| B-003 | Viewer は閲覧だけができる。 | `cargo test b003_viewer_views_only` |
| B-004 | 旅行を作った人は Owner になる。 | `cargo test b004_creator_is_owner` |
| B-005 | 最後の Owner は降格も削除もできない。 | `cargo test b005_last_owner_is_kept` |
| B-006 | Owner が2人いれば、片方を降格または削除できる。 | `cargo test b006_second_owner_allows_demotion` |
| B-007 | 招待したユーザーは指定した権限でメンバーになる。 | `cargo test b007_invite_adds_member_with_role` |
| B-008 | 旅行の日数は1日以上60日以下で、範囲外は作れない。 | `cargo test b008_trip_length_bounds` |
| B-009 | 予定は旅行の期間内の日時にだけ置ける。 | `cargo test b009_slot_within_trip` |
| B-010 | 予定のタイトルは前後の空白を除いて空にできない。 | `cargo test b010_title_not_blank` |
| B-011 | 読んだ時点の version で更新すると成功し、version が1増える。 | `cargo test b011_update_with_current_version` |
| B-012 | 古い version で更新すると衝突になり、値も version も変わらない。 | `cargo test b012_stale_update_conflicts` |
| B-013 | カタログは日本の都道府県コード1から47だけを受け付ける。 | `cargo test b013_japan_only` |
| B-014 | 推薦候補は指定した都道府県のものだけで、最大 MAX_CHOICES 件に絞る。 | `cargo test b014_shortlist_filters_and_caps` |
| B-015 | 推薦は Jev の確率が高い順に並び、同じ確率なら PlaceId の小さい順に並ぶ。 | `cargo test b015_rank_by_probability_then_id` |
| B-016 | Jev の確率の数が候補の数と違えば、推薦はエラーになる。 | `cargo test b016_rank_rejects_length_mismatch` |
| B-017 | 0以上1以下でない確率が含まれていれば、推薦はエラーになる。 | `cargo test b017_rank_rejects_non_probability` |
| B-018 | 推薦から追加した予定は、候補の種類、タイトル、場所を引き継ぎ、選んだ日時に置かれる。 | `cargo test b018_adopt_candidate` |
| B-019 | 予定の終了日時は開始日時より後でなければならない。 | `cargo test b019_slot_ends_after_start` |
| B-020 | 最終日の翌日0時が暦で表せない旅行は作れない。 | `cargo test b020_trip_end_must_exist` |
| P-001 | どの順序で更新が届いても、受理された更新の数と version は常に等しい。 | `cargo test p001_version_counts_accepted_updates` |
| P-002 | 推薦の並べ替えは候補を増やしも減らしもしない。 | `cargo test p002_rank_is_permutation` |
| P-003 | 推薦の結果は確率の降順になっている。 | `cargo test p003_rank_is_sorted` |

## 形式検証（F）

| ID | 不変条件 | 検査 |
| --- | --- | --- |
| F-001 | 複数の Editor が同時に更新しても、受理された更新はすべて直前の version を元にしている（更新が黙って消えない）。 | `spec/tla/check.sh` の `NoLostUpdate` |
| F-002 | version は受理された更新の数と常に等しい。 | `spec/tla/check.sh` の `VersionCountsWrites` |

## 実装の形式検証（K）

Kani で `api/domain` の実装そのものを、入力のすべての値について検査する。

| ID | 性質 | 検査 |
| --- | --- | --- |
| K-001 | どの役割でも、許される操作があれば閲覧も許される。Owner はすべて、Viewer は閲覧だけが許される。 | `cargo kani --harness k001_role_permissions_nest` |
| K-002 | version が `u64::MAX` 未満なら、更新は読んだ version と現在の version が等しいときだけ受理され、version は1増える。拒否されたときは値も version も変わらない。 | `cargo kani --harness k002_update_accepts_only_current_version` |
| K-003 | Owner が1人以上いる3人以下の旅行で、どのメンバーの権限を変えても Owner は1人以上残る。拒否されたときはメンバーが変わらない。 | `cargo kani --harness k003_set_role_keeps_an_owner` |
| K-004 | Owner が1人以上いる3人以下の旅行で、どのメンバーを削除しても Owner は1人以上残る。拒否されたときはメンバーが変わらない。 | `cargo kani --harness k004_remove_keeps_an_owner` |
