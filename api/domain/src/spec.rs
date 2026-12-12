//! Executable specification. Each test carries one behavior ID.
//! `scripts/gen-spec.sh` builds docs/spec.md from the `/// B-` and `/// P-` lines below.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use jiff::civil::{date, datetime};
use proptest::prelude::*;

fn uid(n: u64) -> UserId {
    UserId(NonZeroU64::new(n).unwrap())
}
fn pid(n: u64) -> PlaceId {
    PlaceId(NonZeroU64::new(n).unwrap())
}
/// 2026-12-24 から3日間。期間は 12-24 00:00 から 12-27 00:00 まで。
fn christmas_trip() -> Trip {
    Trip::new(
        Title::new("京都").unwrap(),
        date(2026, 12, 24),
        TripLength::new(3).unwrap(),
    )
    .unwrap()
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

/// B-009: 予定は旅行の期間内の日時にだけ置ける。
#[test]
fn b009_slot_within_trip() {
    let trip = christmas_trip();
    let inside = trip
        .slot(
            datetime(2026, 12, 25, 9, 0, 0, 0),
            datetime(2026, 12, 25, 10, 30, 0, 0),
        )
        .unwrap();
    assert_eq!(inside.start(), datetime(2026, 12, 25, 9, 0, 0, 0));
    assert_eq!(inside.end(), datetime(2026, 12, 25, 10, 30, 0, 0));
    assert!(
        trip.slot(
            datetime(2026, 12, 24, 0, 0, 0, 0),
            datetime(2026, 12, 24, 1, 0, 0, 0)
        )
        .is_ok()
    );
    assert_eq!(
        trip.slot(
            datetime(2026, 12, 23, 23, 59, 0, 0),
            datetime(2026, 12, 24, 1, 0, 0, 0)
        ),
        Err(PlanError::SlotOutOfTrip)
    );
    assert!(
        trip.slot(
            datetime(2026, 12, 26, 22, 0, 0, 0),
            datetime(2026, 12, 27, 0, 0, 0, 0)
        )
        .is_ok()
    );
    assert_eq!(
        trip.slot(
            datetime(2026, 12, 26, 22, 0, 0, 0),
            datetime(2026, 12, 27, 0, 0, 0, 1)
        ),
        Err(PlanError::SlotOutOfTrip)
    );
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

/// B-018: 推薦から追加した予定は、候補の種類、タイトル、場所を引き継ぎ、選んだ日時に置かれる。
#[test]
fn b018_adopt_candidate() {
    let c = cand(7, 26, ItemKind::Lodging);
    let slot = christmas_trip()
        .slot(
            datetime(2026, 12, 25, 15, 0, 0, 0),
            datetime(2026, 12, 26, 10, 0, 0, 0),
        )
        .unwrap();
    let item = adopt(&c, slot);
    assert_eq!(item.kind, ItemKind::Lodging);
    assert_eq!(item.title, c.title);
    assert_eq!(item.place, Some(pid(7)));
    assert_eq!(item.slot, slot);
}

/// B-019: 予定の終了日時は開始日時より後でなければならない。
#[test]
fn b019_slot_ends_after_start() {
    let trip = christmas_trip();
    let at = datetime(2026, 12, 25, 9, 0, 0, 0);
    assert_eq!(trip.slot(at, at), Err(PlanError::EmptySlot));
    assert_eq!(
        trip.slot(at, datetime(2026, 12, 25, 8, 0, 0, 0)),
        Err(PlanError::EmptySlot)
    );
}

/// B-020: 最終日の翌日0時が暦で表せない旅行は作れない。
#[test]
fn b020_trip_end_must_exist() {
    let one_day = TripLength::new(1).unwrap();
    let title = Title::new("年越し").unwrap();
    assert!(Trip::new(title.clone(), date(9999, 12, 30), one_day).is_ok());
    assert_eq!(
        Trip::new(title, date(9999, 12, 31), one_day),
        Err(PlanError::DateOutOfRange)
    );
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
}
