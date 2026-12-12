//! Executable specification. Each test carries one behavior ID.
//! `scripts/gen-spec.sh` builds docs/spec.md from the `/// B-` and `/// P-` lines below.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use proptest::prelude::*;

fn uid(n: u64) -> UserId {
    UserId(NonZeroU64::new(n).unwrap())
}
fn pid(n: u64) -> PlaceId {
    PlaceId(NonZeroU64::new(n).unwrap())
}
fn cand(id: u64, pref: u8, kind: ItemKind) -> Candidate {
    Candidate {
        id: pid(id),
        subject: Subject::Place,
        prefecture: Prefecture::new(pref).unwrap(),
        title: Title::new(&format!("place-{id}")).unwrap(),
        kind,
    }
}

fn date(y: i16, m: u8, d: u8) -> Date {
    Date::new(y, m, d).unwrap()
}
fn hm(h: u8, m: u8) -> TimeOfDay {
    TimeOfDay::new(h, m).unwrap()
}
fn item(day: u16, title: &str) -> Item {
    Item {
        day: TripLength::new(MAX_TRIP_DAYS).unwrap().day(day).unwrap(),
        kind: ItemKind::Activity,
        title: Title::new(title).unwrap(),
        place: None,
    }
}
fn slot(h: u8, m: u8, minutes: u16) -> Option<Slot> {
    Some(Slot::new(hm(h, m), minutes).unwrap())
}
/// A 3-day trip from 2026-12-24.
fn kyoto() -> Plan {
    Plan::new(date(2026, 12, 24), TripLength::new(3).unwrap()).unwrap()
}
fn titles(es: &[&Entry]) -> Vec<String> {
    es.iter()
        .map(|e| e.item.title.as_str().to_owned())
        .collect()
}
fn during(m: Moment<'_>) -> (u16, Vec<String>, Vec<String>) {
    match m {
        Moment::During { day, current, next } => (day.get(), titles(&current), titles(&next)),
        other => panic!("expected During, got {other:?}"),
    }
}

/// B-001: Owner は閲覧、予定の編集、メンバー管理、旅行の削除のすべてができる。
#[test]
fn b001_owner_can_do_everything() {
    for a in [
        Action::View,
        Action::EditPlan,
        Action::ManageMembers,
        Action::DeleteTrip,
    ] {
        assert!(allows(Role::Owner, a));
    }
}

/// B-002: Editor は閲覧と予定の編集ができ、メンバー管理と旅行の削除はできない。
#[test]
fn b002_editor_edits_plan_only() {
    assert!(allows(Role::Editor, Action::View));
    assert!(allows(Role::Editor, Action::EditPlan));
    assert!(!allows(Role::Editor, Action::ManageMembers));
    assert!(!allows(Role::Editor, Action::DeleteTrip));
}

/// B-003: Viewer は閲覧だけができる。
#[test]
fn b003_viewer_views_only() {
    assert!(allows(Role::Viewer, Action::View));
    assert!(!allows(Role::Viewer, Action::EditPlan));
    assert!(!allows(Role::Viewer, Action::ManageMembers));
    assert!(!allows(Role::Viewer, Action::DeleteTrip));
}

/// B-004: 旅行を作った人は Owner になる。
#[test]
fn b004_creator_is_owner() {
    let m = Members::new(uid(1));
    assert_eq!(m.role_of(uid(1)), Some(Role::Owner));
    assert_eq!(m.role_of(uid(2)), None);
}

/// B-005: 最後の Owner は降格も削除もできない。
#[test]
fn b005_last_owner_is_kept() {
    let mut m = Members::new(uid(1));
    assert_eq!(
        m.set_role(uid(1), Role::Editor),
        Err(MemberError::LastOwner)
    );
    assert_eq!(m.remove(uid(1)), Err(MemberError::LastOwner));
    assert_eq!(m.role_of(uid(1)), Some(Role::Owner));
}

/// B-006: Owner が2人いれば、片方を降格または削除できる。
#[test]
fn b006_second_owner_allows_demotion() {
    let mut m = Members::new(uid(1));
    m.set_role(uid(2), Role::Owner).unwrap();
    assert_eq!(m.set_role(uid(1), Role::Editor), Ok(()));
    assert_eq!(m.remove(uid(1)), Ok(()));
    assert_eq!(m.role_of(uid(1)), None);
}

/// B-007: 招待したユーザーは指定した権限でメンバーになる。
#[test]
fn b007_invite_adds_member_with_role() {
    let mut m = Members::new(uid(1));
    m.set_role(uid(2), Role::Viewer).unwrap();
    assert_eq!(m.role_of(uid(2)), Some(Role::Viewer));
}

/// B-008: 旅行の日数は1日以上60日以下で、範囲外は作れない。
#[test]
fn b008_trip_length_bounds() {
    assert_eq!(TripLength::new(0), Err(PlanError::InvalidLength));
    assert_eq!(TripLength::new(1).map(TripLength::days), Ok(1));
    assert_eq!(
        TripLength::new(MAX_TRIP_DAYS).map(TripLength::days),
        Ok(MAX_TRIP_DAYS)
    );
    assert_eq!(
        TripLength::new(MAX_TRIP_DAYS + 1),
        Err(PlanError::InvalidLength)
    );
}

/// B-009: 予定は旅行の日数の範囲内の日にだけ置ける。
#[test]
fn b009_item_day_within_trip() {
    let len = TripLength::new(3).unwrap();
    assert_eq!(len.day(2).map(DayIndex::get), Ok(2));
    assert_eq!(len.day(3), Err(PlanError::DayOutOfRange));
}

/// B-010: 予定のタイトルは前後の空白を除いて空にできない。
#[test]
fn b010_title_not_blank() {
    assert_eq!(Title::new("  "), Err(PlanError::EmptyTitle));
    assert_eq!(Title::new(" 清水寺 ").unwrap().as_str(), "清水寺");
}

/// B-011: 読んだ時点の version で更新すると成功し、version が1増える。
#[test]
fn b011_update_with_current_version() {
    let mut v = Versioned::new("a");
    assert_eq!(v.update(Version(0), "b"), Ok(Version(1)));
    assert_eq!(v.value, "b");
}

/// B-012: 古い version で更新すると衝突になり、値も version も変わらない。
#[test]
fn b012_stale_update_conflicts() {
    let mut v = Versioned::new("a");
    v.update(Version(0), "b").unwrap();
    assert_eq!(
        v.update(Version(0), "c"),
        Err(Conflict {
            current: Version(1)
        })
    );
    assert_eq!(v.value, "b");
    assert_eq!(v.version, Version(1));
}

/// B-013: カタログは日本の都道府県コード1から47だけを受け付ける。
#[test]
fn b013_japan_only() {
    assert_eq!(Prefecture::new(0), None);
    assert_eq!(Prefecture::new(1).map(Prefecture::code), Some(1));
    assert_eq!(Prefecture::new(47).map(Prefecture::code), Some(47));
    assert_eq!(Prefecture::new(48), None);
}

/// B-014: 推薦候補は指定した都道府県のものだけで、最大 MAX_CHOICES 件に絞る。
#[test]
fn b014_shortlist_filters_and_caps() {
    let mut catalog: Vec<Candidate> = (1..=20).map(|i| cand(i, 26, ItemKind::Activity)).collect();
    catalog.push(cand(99, 13, ItemKind::Activity));
    let s = shortlist(&catalog, Prefecture::new(26).unwrap());
    assert_eq!(s.len(), MAX_CHOICES);
    assert!(s.iter().all(|c| c.prefecture.code() == 26));
    assert_eq!(s.first().map(|c| c.id), Some(pid(1)));
}

/// B-015: 推薦は Jev の確率が高い順に並び、同じ確率なら PlaceId の小さい順に並ぶ。
#[test]
fn b015_rank_by_probability_then_id() {
    let cs = vec![
        cand(3, 26, ItemKind::Activity),
        cand(1, 26, ItemKind::Activity),
        cand(2, 26, ItemKind::Lodging),
    ];
    let ranked = rank(cs, &[0.2, 0.5, 0.5]).unwrap();
    let ids: Vec<u64> = ranked.iter().map(|c| c.id.0.get()).collect();
    assert_eq!(ids, vec![1, 2, 3]);
}

/// B-016: Jev の確率の数が候補の数と違えば、推薦はエラーになる。
#[test]
fn b016_rank_rejects_length_mismatch() {
    let cs = vec![cand(1, 26, ItemKind::Activity)];
    assert_eq!(rank(cs, &[0.5, 0.5]), Err(RankError::LengthMismatch));
}

/// B-017: 0以上1以下でない確率が含まれていれば、推薦はエラーになる。
#[test]
fn b017_rank_rejects_non_probability() {
    let cs = vec![
        cand(1, 26, ItemKind::Activity),
        cand(2, 26, ItemKind::Activity),
    ];
    assert_eq!(
        rank(cs.clone(), &[1.5, 0.1]),
        Err(RankError::NotAProbability)
    );
    assert_eq!(rank(cs, &[f64::NAN, 0.1]), Err(RankError::NotAProbability));
}

/// B-018: 推薦から追加した予定は、候補の種類、タイトル、場所を引き継ぐ。
#[test]
fn b018_adopt_candidate() {
    let c = cand(7, 26, ItemKind::Lodging);
    let day = TripLength::new(2).unwrap().day(1).unwrap();
    let item = adopt(&c, day);
    assert_eq!(item.kind, ItemKind::Lodging);
    assert_eq!(item.title, c.title);
    assert_eq!(item.place, Some(pid(7)));
    assert_eq!(item.day.get(), 1);
}

/// B-019: 時刻は 00:00 から 23:59 までで、範囲外は作れない。
#[test]
fn b019_time_of_day_bounds() {
    assert_eq!(hm(0, 0).minutes_since_midnight(), 0);
    assert_eq!(hm(23, 59).minutes_since_midnight(), 1439);
    assert_eq!((hm(10, 5).hour(), hm(10, 5).minute()), (10, 5));
    assert_eq!(TimeOfDay::new(24, 0), Err(PlanError::InvalidTime));
    assert_eq!(TimeOfDay::new(0, 60), Err(PlanError::InvalidTime));
}

/// B-020: 存在しない日付は作れない。うるう年の2月29日は作れる。
#[test]
fn b020_date_must_exist() {
    assert_eq!(Date::new(2027, 2, 29), Err(PlanError::InvalidDate));
    assert_eq!(Date::new(2100, 2, 29), Err(PlanError::InvalidDate));
    assert!(Date::new(2028, 2, 29).is_ok());
    assert!(Date::new(2000, 2, 29).is_ok());
    assert_eq!(Date::new(2026, 4, 31), Err(PlanError::InvalidDate));
    assert_eq!(Date::new(2026, 13, 1), Err(PlanError::InvalidDate));
    assert_eq!(Date::new(2026, 1, 0), Err(PlanError::InvalidDate));
    assert_eq!(Date::new(0, 1, 1), Err(PlanError::InvalidDate));
    let d = date(2026, 12, 31);
    assert_eq!((d.year(), d.month(), d.day()), (2026, 12, 31));
    assert_eq!(d.add_days(1), Some(date(2027, 1, 1)));
    assert_eq!(date(2000, 2, 28).add_days(1), Some(date(2000, 2, 29)));
    assert_eq!(date(2000, 2, 29).add_days(1), Some(date(2000, 3, 1)));
    assert_eq!(date(9999, 12, 31).add_days(1), None);
}

/// B-021: 予定の時間は1分以上で、旅行の最終日の24:00を越えられない。
#[test]
fn b021_slot_within_trip() {
    let mut p = kyoto();
    assert_eq!(Slot::new(hm(9, 0), 0), Err(PlanError::EmptySlot));
    assert_eq!(
        p.add(item(2, "帰路"), slot(23, 0, 60)).map(|i| i.0.get()),
        Ok(1)
    );
    assert_eq!(
        p.add(item(2, "延長"), slot(23, 0, 61)),
        Err(PlanError::SlotPastTripEnd)
    );
    assert_eq!(p.add(item(3, "4日目"), None), Err(PlanError::DayOutOfRange));
    assert_eq!(p.entries().len(), 1);
    assert_eq!(
        Plan::new(date(9999, 12, 31), TripLength::new(1).unwrap()),
        Err(PlanError::InvalidDate)
    );
}

/// B-022: 指定した日時にしている予定を返す。開始時刻ちょうどは含み、終了時刻ちょうどは含まない。
#[test]
fn b022_current_item_half_open() {
    let mut p = kyoto();
    p.add(item(0, "清水寺"), slot(10, 0, 90)).unwrap();
    let day = date(2026, 12, 24);
    assert_eq!(during(p.at(day, hm(9, 59))).1, Vec::<String>::new());
    assert_eq!(during(p.at(day, hm(10, 0))).1, vec!["清水寺"]);
    assert_eq!(during(p.at(day, hm(11, 29))).1, vec!["清水寺"]);
    assert_eq!(during(p.at(day, hm(11, 30))).1, Vec::<String>::new());
}

/// B-023: 日付をまたぐ予定は、翌日の時刻でもしている予定として返す。
#[test]
fn b023_overnight_item() {
    let mut p = kyoto();
    p.add(item(0, "旅館"), slot(15, 0, 19 * 60)).unwrap();
    assert_eq!(
        during(p.at(date(2026, 12, 25), hm(9, 59))),
        (1, vec!["旅館".into()], vec![])
    );
    assert_eq!(
        during(p.at(date(2026, 12, 25), hm(10, 0))).1,
        Vec::<String>::new()
    );
}

/// B-024: 時間が重なる予定はすべて、開始の早い順、同時なら ItemId の小さい順に返す。
#[test]
fn b024_overlapping_items_ordered() {
    let mut p = kyoto();
    p.add(item(0, "夕食"), slot(19, 0, 60)).unwrap();
    p.add(item(0, "旅館"), slot(15, 0, 19 * 60)).unwrap();
    p.add(item(0, "メモ"), slot(19, 0, 30)).unwrap();
    assert_eq!(
        during(p.at(date(2026, 12, 24), hm(19, 10))).1,
        vec!["旅館", "夕食", "メモ"]
    );
}

/// B-025: 旅行中は、その時刻より後に最も早く始まる予定を「次」として返す。同時に始まる予定はすべて返す。
#[test]
fn b025_next_items() {
    let mut p = kyoto();
    p.add(item(1, "伏見稲荷"), slot(9, 0, 60)).unwrap();
    p.add(item(0, "清水寺"), slot(10, 0, 90)).unwrap();
    p.add(item(1, "朝食"), slot(8, 0, 30)).unwrap();
    p.add(item(1, "チェックアウト"), slot(8, 0, 10)).unwrap();
    let (day, current, next) = during(p.at(date(2026, 12, 24), hm(10, 30)));
    assert_eq!((day, current), (0, vec!["清水寺".into()]));
    assert_eq!(next, vec!["朝食", "チェックアウト"]);
    assert_eq!(
        during(p.at(date(2026, 12, 25), hm(8, 0))).2,
        vec!["伏見稲荷"]
    );
    assert_eq!(
        during(p.at(date(2026, 12, 26), hm(0, 0))).2,
        Vec::<String>::new()
    );
}

/// B-026: 初日より前、または最終日より後の日時は、旅行の期間外として返す。
#[test]
fn b026_outside_trip() {
    let mut p = kyoto();
    p.add(item(0, "清水寺"), slot(10, 0, 90)).unwrap();
    assert_eq!(p.at(date(2026, 12, 23), hm(23, 59)), Moment::BeforeTrip);
    assert_eq!(p.at(date(2026, 12, 27), hm(0, 0)), Moment::AfterTrip);
    assert_eq!(during(p.at(date(2026, 12, 24), hm(0, 0))).0, 0);
    assert_eq!(during(p.at(date(2026, 12, 26), hm(23, 59))).0, 2);
}

/// B-027: 時間を決めていない予定は、どの日時でも返さない。
#[test]
fn b027_unscheduled_item_never_returned() {
    let mut p = kyoto();
    p.add(item(0, "お土産を買う"), None).unwrap();
    assert_eq!(p.entries()[0].span(), None);
    assert_eq!(
        during(p.at(date(2026, 12, 24), hm(12, 0))),
        (0, vec![], vec![])
    );
}

/// B-028: 旅行内の分は、初日からの日付と時刻に戻せる。
#[test]
fn b028_trip_minute_to_civil() {
    let p = kyoto();
    assert_eq!(p.civil(TripMinute(0)), Some((date(2026, 12, 24), hm(0, 0))));
    assert_eq!(
        p.civil(TripMinute(1440 + 9 * 60 + 5)),
        Some((date(2026, 12, 25), hm(9, 5)))
    );
    assert_eq!(
        p.civil(TripMinute(3 * 1440)),
        Some((date(2026, 12, 27), hm(0, 0)))
    );
    assert_eq!(p.start(), date(2026, 12, 24));
    assert_eq!(p.length().days(), 3);
}

proptest! {
    #![proptest_config(ProptestConfig {
        rng_seed: proptest::test_runner::RngSeed::Fixed(20_261_212),
        cases: 512,
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    // @ael-label p001
    /// P-001: どの順序で更新が届いても、受理された更新の数と version は常に等しい。
    #[test]
    fn p001_version_counts_accepted_updates(expected in proptest::collection::vec(0u64..6, 0..40)) {
        let mut v = Versioned::new(0u64);
        let mut accepted = 0u64;
        for (i, e) in expected.iter().enumerate() {
            if v.update(Version(*e), i as u64).is_ok() { accepted += 1; }
            prop_assert_eq!(v.version, Version(accepted));
        }
    }

    // @ael-label p002
    /// P-002: 推薦の並べ替えは候補を増やしも減らしもしない。
    #[test]
    fn p002_rank_is_permutation(ps in proptest::collection::vec(0.0f64..=1.0, 0..12)) {
        let cs: Vec<Candidate> = (1..=ps.len() as u64).map(|i| cand(i, 26, ItemKind::Activity)).collect();
        let mut in_ids: Vec<u64> = cs.iter().map(|c| c.id.0.get()).collect();
        let mut out_ids: Vec<u64> = rank(cs, &ps).unwrap().iter().map(|c| c.id.0.get()).collect();
        in_ids.sort_unstable();
        out_ids.sort_unstable();
        prop_assert_eq!(in_ids, out_ids);
    }

    // @ael-label p003
    /// P-003: 推薦の結果は確率の降順になっている。
    #[test]
    fn p003_rank_is_sorted(ps in proptest::collection::vec(0.0f64..=1.0, 0..12)) {
        let cs: Vec<Candidate> = (1..=ps.len() as u64).map(|i| cand(i, 26, ItemKind::Activity)).collect();
        let ranked = rank(cs, &ps).unwrap();
        let probs: Vec<f64> = ranked.iter().map(|c| ps[(c.id.0.get() - 1) as usize]).collect();
        prop_assert!(probs.windows(2).all(|w| w[0] >= w[1]));
    }

    /// P-004: 日付の計算は jiff と一致する（日付の妥当性、日数の差、n日後）。
    #[test]
    fn p004_date_matches_jiff(y in 1i16..=9999, m in 1u8..=12, d in 1u8..=31, y2 in 1i16..=9999, m2 in 1u8..=12, d2 in 1u8..=28, n in 0u16..=u16::MAX) {
        let ours = Date::new(y, m, d);
        let theirs = jiff::civil::Date::new(y, m as i8, d as i8);
        prop_assert_eq!(ours.is_ok(), theirs.is_ok());
        if let (Ok(a), Ok(ja)) = (ours, theirs) {
            let b = date(y2, m2, d2);
            let jb = jiff::civil::date(y2, m2 as i8, d2 as i8);
            prop_assert_eq!(i64::from(a.days_since(b)), i64::from((ja - jb).get_days()));
            let later = a.add_days(n);
            let jlater = ja.checked_add(jiff::Span::new().days(i64::from(n))).ok().filter(|j| j.year() <= 9999);
            prop_assert_eq!(later.map(|l| (l.year(), l.month(), l.day())), jlater.map(|j| (j.year(), j.month() as u8, j.day() as u8)));
        }
    }

    // @ael-label p005
    /// P-005: 旅行中の任意の時刻で、返す「している予定」はその時刻を含む予定のちょうど全部で、「次」より前に始まる予定は他にない。
    #[test]
    fn p005_moment_matches_brute_force(
        items in proptest::collection::vec((0u16..3, 0u8..24, 0u8..60, 1u16..1500), 0..10),
        day in 0u16..3, h in 0u8..24, mi in 0u8..60,
    ) {
        let mut p = kyoto();
        for (i, (d, sh, sm, len)) in items.iter().enumerate() {
            let _ = p.add(item(*d, &format!("i{i}")), slot(*sh, *sm, *len));
        }
        let t = u32::from(day) * 1440 + u32::from(h) * 60 + u32::from(mi);
        let Moment::During { day: got_day, current, next } = p.at(date(2026, 12, 24).add_days(day).unwrap(), hm(h, mi)) else {
            return Err(TestCaseError::fail("not During"));
        };
        prop_assert_eq!(got_day.get(), day);
        let spans: Vec<(ItemId, u32, u32)> = p.entries().iter().filter_map(|e| e.span().map(|(s, en)| (e.id, s.0, en.0))).collect();
        let mut want: Vec<ItemId> = spans.iter().filter(|(_, s, e)| *s <= t && t < *e).map(|(id, _, _)| *id).collect();
        let mut got: Vec<ItemId> = current.iter().map(|e| e.id).collect();
        prop_assert!(current.windows(2).all(|w| (w[0].span(), w[0].id) <= (w[1].span(), w[1].id)));
        want.sort_unstable();
        got.sort_unstable();
        prop_assert_eq!(want, got);
        let first_after = spans.iter().map(|(_, s, _)| *s).filter(|s| *s > t).min();
        let mut want_next: Vec<ItemId> = spans.iter().filter(|(_, s, _)| Some(*s) == first_after).map(|(id, _, _)| *id).collect();
        want_next.sort_unstable();
        prop_assert_eq!(want_next, next.iter().map(|e| e.id).collect::<Vec<_>>());
    }
}
