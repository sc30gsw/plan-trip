# 仕様書

`scripts/gen-spec.sh` が生成する。手で編集しない。各行の ID は、合否を返す検査1つに対応する。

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
| B-009 | 予定は旅行の日数の範囲内の日にだけ置ける。 | `cargo test b009_item_day_within_trip` |
| B-010 | 予定のタイトルは前後の空白を除いて空にできない。 | `cargo test b010_title_not_blank` |
| B-011 | 読んだ時点の version で更新すると成功し、version が1増える。 | `cargo test b011_update_with_current_version` |
| B-012 | 古い version で更新すると衝突になり、値も version も変わらない。 | `cargo test b012_stale_update_conflicts` |
| B-013 | カタログは日本の都道府県コード1から47だけを受け付ける。 | `cargo test b013_japan_only` |
| B-014 | 推薦候補は指定した都道府県のものだけで、最大 MAX_CHOICES 件に絞る。 | `cargo test b014_shortlist_filters_and_caps` |
| B-015 | 推薦は Jev の確率が高い順に並び、同じ確率なら PlaceId の小さい順に並ぶ。 | `cargo test b015_rank_by_probability_then_id` |
| B-016 | Jev の確率の数が候補の数と違えば、推薦はエラーになる。 | `cargo test b016_rank_rejects_length_mismatch` |
| B-017 | 0以上1以下でない確率が含まれていれば、推薦はエラーになる。 | `cargo test b017_rank_rejects_non_probability` |
| B-018 | 推薦から追加した予定は、候補の種類、タイトル、場所を引き継ぐ。 | `cargo test b018_adopt_candidate` |
| B-019 | 時刻は 00:00 から 23:59 までで、範囲外は作れない。 | `cargo test b019_time_of_day_bounds` |
| B-020 | 存在しない日付は作れない。うるう年の2月29日は作れる。 | `cargo test b020_date_must_exist` |
| B-021 | 予定の時間は1分以上で、旅行の最終日の24:00を越えられない。 | `cargo test b021_slot_within_trip` |
| B-022 | 指定した日時にしている予定を返す。開始時刻ちょうどは含み、終了時刻ちょうどは含まない。 | `cargo test b022_current_item_half_open` |
| B-023 | 日付をまたぐ予定は、翌日の時刻でもしている予定として返す。 | `cargo test b023_overnight_item` |
| B-024 | 時間が重なる予定はすべて、開始の早い順、同時なら ItemId の小さい順に返す。 | `cargo test b024_overlapping_items_ordered` |
| B-025 | 旅行中は、その時刻より後に最も早く始まる予定を「次」として返す。同時に始まる予定はすべて返す。 | `cargo test b025_next_items` |
| B-026 | 初日より前、または最終日より後の日時は、旅行の期間外として返す。 | `cargo test b026_outside_trip` |
| B-027 | 時間を決めていない予定は、どの日時でも返さない。 | `cargo test b027_unscheduled_item_never_returned` |
| B-028 | 旅行内の分は、初日からの日付と時刻に戻せる。 | `cargo test b028_trip_minute_to_civil` |
| P-001 | どの順序で更新が届いても、受理された更新の数と version は常に等しい。 | `cargo test p001_version_counts_accepted_updates` |
| P-002 | 推薦の並べ替えは候補を増やしも減らしもしない。 | `cargo test p002_rank_is_permutation` |
| P-003 | 推薦の結果は確率の降順になっている。 | `cargo test p003_rank_is_sorted` |
| P-004 | 日付の計算は jiff と一致する（日付の妥当性、日数の差、n日後）。 | `cargo test p004_date_matches_jiff` |
| P-005 | 旅行中の任意の時刻で、返す「している予定」はその時刻を含む予定のちょうど全部で、「次」より前に始まる予定は他にない。 | `cargo test p005_moment_matches_brute_force` |
| B-029 | 旅行を作ると 201 で返り、id と、初日から日数分を数えた最終日を持つ。 | `cargo test b029_create_trip` |
| B-030 | 指定した日時にしている予定と次の予定を返す。日時は時差付きで受け、日本時間に直して答える。 | `cargo test b030_now_at_instant_in_jst` |
| B-031 | at を省くと、サーバーの現在時刻で答える。 | `cargo test b031_now_defaults_to_clock` |
| B-032 | 時差のない日時や日時として読めない at は 400 invalid_at になる。 | `cargo test b032_invalid_at` |
| B-033 | 存在しない旅行は 404 trip_not_found になる。 | `cargo test b033_unknown_trip` |
| B-034 | 旅行と予定の入力の誤りは 422 とエラーコードで返し、何も保存しない。 | `cargo test b034_validation_errors` |
| B-035 | 旅行の初日より前は before_trip、最終日の24:00以降は after_trip を返す。 | `cargo test b035_outside_trip` |
| B-036 | 予定の種類（交通手段を含む）、タイトル、場所、時間は登録した通りに返す。時間のない予定は時刻を持たない。 | `cargo test b036_items_round_trip` |
| B-037 | OpenAPI 文書は /openapi.json で返し、コミット済みの api/openapi.json と一致する。UPDATE_OPENAPI=1 で書き直す。 | `cargo test b037_openapi_is_committed` |

## 形式検証（F）

| ID | 不変条件 | 検査 |
| --- | --- | --- |
| F-001 | 複数の Editor が同時に更新しても、受理された更新はすべて直前の version を元にしている（更新が黙って消えない）。 | `spec/tla/check.sh` の `NoLostUpdate` |
| F-002 | version は受理された更新の数と常に等しい。 | `spec/tla/check.sh` の `VersionCountsWrites` |
