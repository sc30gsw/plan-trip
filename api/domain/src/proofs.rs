use std::num::NonZeroU64;

use crate::{Action, Member, MemberError, Members, Role, UserId, Version, Versioned, allows};

fn any_role() -> Role {
    match kani::any::<u8>() % 3 {
        0 => Role::Owner,
        1 => Role::Editor,
        _ => Role::Viewer,
    }
}

fn any_action() -> Action {
    match kani::any::<u8>() % 4 {
        0 => Action::View,
        1 => Action::EditPlan,
        2 => Action::ManageMembers,
        _ => Action::DeleteTrip,
    }
}

fn user(n: u64) -> UserId {
    UserId(NonZeroU64::MIN.saturating_add(n))
}

fn any_members() -> Members {
    let len: usize = kani::any();
    kani::assume(len <= 3);
    let mut members = Vec::with_capacity(3);
    for i in 0..len {
        members.push(Member {
            user: user(i as u64),
            role: any_role(),
        });
    }
    kani::assume(members.iter().any(|m| m.role == Role::Owner));
    Members(members)
}

fn owners(members: &Members) -> usize {
    members.0.iter().filter(|m| m.role == Role::Owner).count()
}

#[kani::proof]
fn k001_role_permissions_nest() {
    let role = any_role();
    let action = any_action();
    if allows(role, action) {
        assert!(allows(role, Action::View));
    }
    if role == Role::Owner {
        assert!(allows(role, action));
    }
    if role == Role::Viewer {
        assert_eq!(allows(role, action), action == Action::View);
    }
}

#[kani::proof]
fn k002_update_accepts_only_current_version() {
    let current: u64 = kani::any();
    kani::assume(current < u64::MAX);
    let expected: u64 = kani::any();
    let mut row = Versioned {
        value: 0u8,
        version: Version(current),
    };
    let value: u8 = kani::any();
    match row.update(Version(expected), value) {
        Ok(next) => {
            assert_eq!(expected, current);
            assert_eq!(next, Version(current + 1));
            assert_eq!(row.version, next);
            assert_eq!(row.value, value);
        }
        Err(conflict) => {
            assert_ne!(expected, current);
            assert_eq!(conflict.current, Version(current));
            assert_eq!(row.version, Version(current));
            assert_eq!(row.value, 0);
        }
    }
}

#[kani::proof]
#[kani::unwind(5)]
fn k003_set_role_keeps_an_owner() {
    let mut members = any_members();
    let before = members.clone();
    let target = user(kani::any::<u64>() % 4);
    match members.set_role(target, any_role()) {
        Ok(()) => {
            assert!(owners(&members) >= 1);
        }
        Err(MemberError::LastOwner) => {
            assert_eq!(members, before);
            assert_eq!(owners(&members), 1);
        }
        Err(MemberError::NotMember) => unreachable!(),
    }
}

#[kani::proof]
#[kani::unwind(5)]
fn k004_remove_keeps_an_owner() {
    let mut members = any_members();
    let before = members.clone();
    let target = user(kani::any::<u64>() % 4);
    match members.remove(target) {
        Ok(()) => {
            assert!(owners(&members) >= 1);
            assert_eq!(members.0.len() + 1, before.0.len());
        }
        Err(_) => assert_eq!(members, before),
    }
}
