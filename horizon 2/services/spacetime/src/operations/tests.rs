//! Native module tests. Each reducer call runs in a real in-memory transaction.
use serde_json::json;
use spacetimedb::{
    ConnectionId, Identity, Table, Timestamp,
    test_utils::{TestAuth, TestContext},
};

use super::{
    OperationKind, OperationVisibility,
    participation::{
        change_operation_signup_role, leave_operation, signup_for_operation,
        signup_for_operation_with_preferences,
    },
    reads::{VisibleOperation, visible_operations},
    workflow::{
        NOT_ACCESSIBLE, OperationDraftInput, OperationDraftRole, create_operation_draft,
        publish_operation,
    },
};
use crate::{
    access::{bootstrap_test_director, builtins, grant_test_role},
    squadrons::{
        Squadron, SquadronMembership, SquadronMembershipStatus, SquadronRole, SquadronStatus,
        apply_to_squadron, approve_squadron_application, leave_squadron,
        managed_squadron_memberships, my_squadron_membership, remove_squadron_membership, squadron,
        squadron_membership, visible_squadrons,
    },
    users::{citizen_identity, sync_citizen_identity},
};

const OPENED: i64 = 10_000_000;
const RSVP: i64 = 20_000_000;
const START: i64 = 30_000_000;
const CLOSED: &str = "operation signups are closed";

#[derive(Clone, Copy)]
struct Pilot(u128);

const DIRECTOR: Pilot = Pilot(1);
const ALICE: Pilot = Pilot(2);
const BOB: Pilot = Pilot(3);
const OUTSIDER: Pilot = Pilot(4);
const OTHER_DIRECTOR: Pilot = Pilot(5);
const NO_ROLE: Pilot = Pilot(6);
const UNVERIFIED: Pilot = Pilot(7);
const LEADER: Pilot = Pilot(8);
const OTHER_LEADER: Pilot = Pilot(9);

impl Pilot {
    fn auth(self) -> TestAuth {
        // The native harness supplies an already-validated payload. This exercises
        // Horizon's identity sync and grants, not signature validation or OIDC.
        let roles = if self.0 == UNVERIFIED.0 {
            vec![]
        } else {
            vec!["CitizenId/Status/Verified"]
        };
        TestAuth::from_jwt_payload(
            json!({
                "iss": "https://citizenid.dev/",
                "sub": self.0.to_string(),
                "aud": "6192d6ef-f599-4ec3-9d99-7429ef934a86",
                "exp": 3600,
                "roles": roles,
            })
            .to_string(),
            ConnectionId::from_u128(self.0),
        )
        .expect("valid native test claims")
    }

    fn register(self, test: &TestContext) -> u64 {
        test.with_reducer_tx(self.auth(), sync_citizen_identity)
            .expect("sync fixture identity");
        let sender = Identity::from_claims("https://citizenid.dev/", &self.0.to_string());
        test.db
            .citizen_identity()
            .auth_identity()
            .find(sender)
            .expect("synced identity")
            .horizon_user_id
    }
}

fn time(micros: i64) -> Timestamp {
    Timestamp::from_micros_since_unix_epoch(micros)
}

fn fixture() -> TestContext {
    let test = TestContext::new().expect("initialize Horizon's actual schema");
    test.clock.set(time(OPENED));
    let director = DIRECTOR.register(&test);
    // The real host checks database ownership before calling the bootstrap
    // reducer. This harness invokes the reducer body, not that host check.
    test.with_reducer_tx(DIRECTOR.auth(), |ctx| {
        bootstrap_test_director(ctx, director)
    })
    .expect("bootstrap access catalog");
    for member in [ALICE, BOB] {
        grant(&test, member, &builtins::MEMBER);
    }
    test
}

fn grant(test: &TestContext, pilot: Pilot, role: &builtins::BuiltinRole) -> u64 {
    let user_id = pilot.register(test);
    test.with_reducer_tx(DIRECTOR.auth(), |ctx| grant_test_role(ctx, user_id, role))
        .expect("grant fixture role");
    user_id
}

fn draft_input(max_players: Option<u32>, rsvp_deadline: Option<Timestamp>) -> OperationDraftInput {
    OperationDraftInput {
        owner_squadron_id: None,
        visibility: OperationVisibility::Open,
        audience_squadron_ids: vec![],
        kind: OperationKind::Operation,
        title: "Test operation".into(),
        description: None,
        extended_description: None,
        branch: None,
        gameplay_type: None,
        start_location: None,
        operation_location: None,
        difficulty: None,
        strictness: None,
        starts_at: time(START),
        ends_at: None,
        rsvp_deadline,
        max_players,
        roles: [("Pilot", 1), ("Scout", 0)]
            .into_iter()
            .map(|(name, limit)| OperationDraftRole {
                name: name.into(),
                display_name: None,
                capacity: Some(limit),
                min_required: 0,
                is_required: false,
                description: None,
            })
            .collect(),
    }
}

fn create(test: &TestContext, request: u64, input: OperationDraftInput) -> u64 {
    test.with_reducer_tx(DIRECTOR.auth(), |ctx| {
        create_operation_draft(ctx, request, input)
    })
    .expect("create draft");
    visible_operations(&test.view_context(DIRECTOR.auth()))
        .into_iter()
        .find(|operation| operation.draft_request_id == Some(request))
        .expect("director sees the new draft")
        .id
}

fn publish(test: &TestContext, id: u64) {
    test.with_reducer_tx(DIRECTOR.auth(), |ctx| publish_operation(ctx, id))
        .expect("publish operation");
}

fn visible(test: &TestContext, caller: Pilot, id: u64) -> Option<VisibleOperation> {
    visible_operations(&test.view_context(caller.auth()))
        .into_iter()
        .find(|row| row.id == id)
}

fn join(test: &TestContext, caller: Pilot, id: u64, roles: Vec<u64>) -> Result<(), String> {
    test.with_reducer_tx(caller.auth(), |ctx| {
        signup_for_operation_with_preferences(ctx, id, roles, None)
    })
}

fn leave(test: &TestContext, caller: Pilot, id: u64, joined_at: Timestamp) -> Result<(), String> {
    test.with_reducer_tx(caller.auth(), |ctx| leave_operation(ctx, id, joined_at))
}

#[test]
fn preferences_use_one_seat_and_remain_private_even_at_capacity() {
    let test = fixture();
    let id = create(&test, 1, draft_input(Some(1), None));
    publish(&test, id);
    let roles = visible(&test, ALICE, id).unwrap().roles;
    let (pilot, scout) = (roles[0].id, roles[1].id);
    assert_eq!(roles[1].capacity, Some(0));

    join(&test, ALICE, id, vec![scout, pilot, scout]).unwrap();
    test.clock.set(time(OPENED + 1));
    join(&test, ALICE, id, vec![pilot, scout]).unwrap();
    assert_eq!(
        join(&test, ALICE, id, vec![]).unwrap_err(),
        "already signed up for this operation"
    );
    assert_eq!(
        join(&test, BOB, id, vec![]).unwrap_err(),
        "operation is full"
    );

    let own = visible(&test, ALICE, id).unwrap().my_signup.unwrap();
    assert_eq!(own.preferred_role_ids, vec![pilot, scout]);
    assert_eq!(own.joined_at, time(OPENED), "a matching retry is a no-op");
    assert_eq!(own.role_id, None);
    let other = visible(&test, BOB, id).unwrap();
    assert_eq!(other.active_signup_count, 1);
    assert!(other.roles.iter().all(|role| role.filled == 0));
    assert!(other.my_signup.is_none());

    leave(&test, ALICE, id, own.joined_at).unwrap();
    assert!(visible(&test, ALICE, id).unwrap().my_signup.is_none());
    join(&test, BOB, id, vec![]).unwrap();
    assert_eq!(visible(&test, ALICE, id).unwrap().active_signup_count, 1);
    assert!(visible(&test, BOB, id).unwrap().my_signup.is_some());
}

#[test]
fn only_assignments_fill_role_capacity_and_foreign_preferences_are_rejected() {
    let test = fixture();
    let id = create(&test, 1, draft_input(None, None));
    let other = create(&test, 2, draft_input(None, None));
    publish(&test, id);
    let role = visible(&test, ALICE, id).unwrap().roles[0].id;
    let foreign = visible(&test, DIRECTOR, other).unwrap().roles[0].id;
    assert_eq!(
        join(&test, ALICE, id, vec![role, foreign]).unwrap_err(),
        "role is not part of this operation"
    );
    assert_eq!(visible(&test, ALICE, id).unwrap().active_signup_count, 0);

    test.with_reducer_tx(ALICE.auth(), |ctx| {
        signup_for_operation(ctx, id, Some(role), None)
    })
    .unwrap();
    let assign = test.with_reducer_tx(BOB.auth(), |ctx| {
        signup_for_operation(ctx, id, Some(role), None)
    });
    assert_eq!(assign.unwrap_err(), "operation role is full");
    join(&test, BOB, id, vec![role]).unwrap();
    let other = visible(&test, BOB, id).unwrap();
    assert_eq!(other.active_signup_count, 2);
    assert_eq!(other.roles[0].filled, 1);
    let own = other.my_signup.unwrap();
    assert_eq!(own.role_id, None);

    leave(&test, ALICE, id, time(OPENED)).unwrap();
    test.with_reducer_tx(BOB.auth(), |ctx| {
        change_operation_signup_role(ctx, id, own.joined_at, None, Some(role))
    })
    .unwrap();
    let other = visible(&test, ALICE, id).unwrap();
    assert_eq!(other.active_signup_count, 1);
    assert_eq!(other.roles[0].filled, 1);
}

#[test]
fn rsvp_deadline_is_inclusive_and_late_signoff_keeps_history() {
    let test = fixture();
    let id = create(&test, 1, draft_input(Some(2), Some(time(RSVP))));
    publish(&test, id);
    let joined_at = time(RSVP - 1);
    test.clock.set(joined_at);
    join(&test, ALICE, id, vec![]).unwrap();

    test.clock.set(time(RSVP));
    assert_eq!(join(&test, BOB, id, vec![]).unwrap_err(), CLOSED);
    join(&test, ALICE, id, vec![]).expect("a matching retry is not a new signup");
    leave(&test, ALICE, id, joined_at).unwrap();
    let operation = visible(&test, ALICE, id).unwrap();
    assert_eq!(operation.active_signup_count, 0);
    let signup = operation.my_signup.expect("late signoff preserves the row");
    assert_eq!(signup.joined_at, joined_at);
    assert_eq!(signup.signed_off_at, Some(time(RSVP)));

    test.clock.set(time(RSVP + 1));
    assert_eq!(join(&test, ALICE, id, vec![]).unwrap_err(), CLOSED);
    assert_eq!(join(&test, BOB, id, vec![]).unwrap_err(), CLOSED);
    assert_eq!(visible(&test, BOB, id).unwrap().active_signup_count, 0);
}

#[test]
fn start_time_closes_new_signups_and_signoffs_without_an_rsvp_deadline() {
    let test = fixture();
    let id = create(&test, 1, draft_input(None, None));
    publish(&test, id);
    let joined_at = time(START - 1);
    test.clock.set(joined_at);
    join(&test, ALICE, id, vec![]).unwrap();

    test.clock.set(time(START));
    assert_eq!(join(&test, BOB, id, vec![]).unwrap_err(), CLOSED);
    assert_eq!(
        leave(&test, ALICE, id, joined_at).unwrap_err(),
        "operation has started; signoff is closed"
    );
    assert_eq!(visible(&test, BOB, id).unwrap().active_signup_count, 1);
    assert!(
        visible(&test, ALICE, id)
            .unwrap()
            .my_signup
            .unwrap()
            .signed_off_at
            .is_none()
    );
}

fn seed_squadron(test: &TestContext, slug: &str, member: u64, role: SquadronRole) -> u64 {
    test.with_reducer_tx(TestAuth::internal(), |ctx| {
        let id = ctx
            .db
            .squadron()
            .insert(Squadron {
                id: 0,
                slug: slug.into(),
                name: slug.into(),
                status: SquadronStatus::Active,
                branch: None,
                division: None,
                motto: None,
                description: None,
                primary_color: None,
                secondary_color: None,
                recruiting: true,
                recruitment_message: None,
                discord_channel_id: None,
                created_at: ctx.timestamp,
                updated_at: ctx.timestamp,
            })
            .id;
        ctx.db.squadron_membership().insert(SquadronMembership {
            user_id: member,
            squadron_id: id,
            status: SquadronMembershipStatus::Active,
            role,
            joined_at: Some(ctx.timestamp),
            created_at: ctx.timestamp,
            updated_at: ctx.timestamp,
        });
        Ok::<_, String>(id)
    })
    .expect("provision a fixture squadron and its initial membership")
}

#[test]
fn manager_visibility_does_not_grant_signup_audience() {
    let test = fixture();
    grant(&test, OTHER_DIRECTOR, &builtins::TECH_DIRECTOR);
    NO_ROLE.register(&test);
    UNVERIFIED.register(&test);
    let open = create(&test, 1, draft_input(None, None));
    let draft = visible(&test, OTHER_DIRECTOR, open).expect("other directors see drafts");
    assert!(draft.can_manage);
    assert!(!draft.in_signup_audience);
    assert!(visible(&test, ALICE, open).is_none());
    publish(&test, open);
    let member = visible(&test, ALICE, open).expect("verified members see open operations");
    assert!(member.in_signup_audience);
    assert!(!member.can_manage);
    for caller in [NO_ROLE, UNVERIFIED] {
        assert!(visible(&test, caller, open).is_none());
        assert_eq!(
            join(&test, caller, open, vec![]).unwrap_err(),
            NOT_ACCESSIBLE
        );
    }

    let mut input = draft_input(None, None);
    input.visibility = OperationVisibility::Private;
    let private = create(&test, 2, input);
    publish(&test, private);
    let manager = visible(&test, OTHER_DIRECTOR, private).unwrap();
    assert!(manager.can_manage);
    assert!(!manager.in_signup_audience);
    assert_eq!(
        join(&test, OTHER_DIRECTOR, private, vec![]).unwrap_err(),
        NOT_ACCESSIBLE
    );
    assert!(visible(&test, ALICE, private).is_none());
    join(&test, DIRECTOR, private, vec![]).expect("the creator can sign up");
}

#[test]
fn squadron_audience_requires_active_membership_in_an_allowed_squadron() {
    let test = fixture();
    let owner = seed_squadron(&test, "owner", ALICE.register(&test), SquadronRole::Member);
    let invited = seed_squadron(&test, "invited", BOB.register(&test), SquadronRole::Member);
    let outsider = grant(&test, OUTSIDER, &builtins::MEMBER);
    seed_squadron(&test, "elsewhere", outsider, SquadronRole::Member);
    let mut input = draft_input(None, None);
    input.visibility = OperationVisibility::Squadron;
    input.owner_squadron_id = Some(owner);
    input.audience_squadron_ids = vec![invited];
    let id = create(&test, 1, input);
    publish(&test, id);

    let manager = visible(&test, DIRECTOR, id).unwrap();
    assert_eq!(manager.audience_squadron_ids, Some(vec![invited]));
    assert!(!manager.in_signup_audience);
    for caller in [ALICE, BOB] {
        let row = visible(&test, caller, id).unwrap();
        assert!(row.in_signup_audience);
        assert!(!row.can_manage);
        assert!(row.audience_squadron_ids.is_none());
        join(&test, caller, id, vec![]).unwrap();
    }
    assert!(visible(&test, OUTSIDER, id).is_none());
    assert_eq!(
        join(&test, OUTSIDER, id, vec![]).unwrap_err(),
        NOT_ACCESSIBLE
    );
    assert_eq!(visible(&test, DIRECTOR, id).unwrap().active_signup_count, 2);

    // A pending invitation is not active membership even in an invited squadron.
    let user_id = BOB.register(&test);
    test.with_reducer_tx(TestAuth::internal(), |ctx| {
        let key = ctx.db.squadron_membership().user_id();
        let membership = key.find(user_id).unwrap();
        key.update(SquadronMembership {
            status: SquadronMembershipStatus::Pending,
            ..membership
        });
        Ok::<_, String>(())
    })
    .unwrap();
    assert!(visible(&test, BOB, id).is_none());
    assert_eq!(join(&test, BOB, id, vec![]).unwrap_err(), NOT_ACCESSIBLE);
    leave(&test, BOB, id, time(OPENED)).expect("revoked members can still release their own seats");
    assert_eq!(visible(&test, DIRECTOR, id).unwrap().active_signup_count, 1);
}

#[test]
fn application_approval_and_removal_gate_squadron_operation_access() {
    let test = fixture();
    let applicant = ALICE.register(&test);
    let leader = grant(&test, LEADER, &builtins::COMMANDER);
    let owner = seed_squadron(&test, "owner", leader, SquadronRole::Leader);
    let other_leader = grant(&test, OTHER_LEADER, &builtins::COMMANDER);
    let other = seed_squadron(&test, "other", other_leader, SquadronRole::Leader);
    let mut input = draft_input(Some(1), None);
    input.visibility = OperationVisibility::Squadron;
    input.owner_squadron_id = Some(owner);
    let operation = create(&test, 1, input);
    publish(&test, operation);

    let directory = visible_squadrons(&test.view_context(ALICE.auth()));
    assert!(
        directory
            .iter()
            .any(|row| row.id == owner && row.recruiting)
    );
    assert!(directory.iter().all(|row| !row.can_manage_members));
    assert!(visible(&test, ALICE, operation).is_none());
    test.with_reducer_tx(ALICE.auth(), |ctx| apply_to_squadron(ctx, owner))
        .unwrap();
    test.with_reducer_tx(ALICE.auth(), |ctx| apply_to_squadron(ctx, owner))
        .unwrap();
    assert!(
        test.with_reducer_tx(ALICE.auth(), |ctx| apply_to_squadron(ctx, other))
            .is_err()
    );
    let my_status = || my_squadron_membership(&test.view_context(ALICE.auth())).unwrap();
    assert!(my_status().version.status == SquadronMembershipStatus::Pending);
    assert_eq!(my_status().joined_at, None);
    assert!(visible(&test, ALICE, operation).is_none());
    assert_eq!(
        join(&test, ALICE, operation, vec![]).unwrap_err(),
        NOT_ACCESSIBLE
    );

    let queue = managed_squadron_memberships(&test.view_context(LEADER.auth()));
    assert!(
        queue
            .iter()
            .any(|row| row.user_id == applicant && row.squadron_id == owner)
    );
    assert!(queue.iter().all(|row| row.squadron_id == owner));
    assert!(
        managed_squadron_memberships(&test.view_context(OTHER_LEADER.auth()))
            .iter()
            .all(|row| row.squadron_id == other)
    );
    assert!(managed_squadron_memberships(&test.view_context(BOB.auth())).is_empty());
    for caller in [OTHER_LEADER, BOB] {
        let expected = my_status().version;
        assert!(
            test.with_reducer_tx(caller.auth(), |ctx| {
                approve_squadron_application(ctx, owner, applicant, expected)
            })
            .is_err()
        );
    }

    test.clock.set(time(OPENED + 1));
    let expected = my_status().version;
    test.with_reducer_tx(LEADER.auth(), |ctx| {
        approve_squadron_application(ctx, owner, applicant, expected)
    })
    .unwrap();
    let active = my_status();
    assert!(active.version.status == SquadronMembershipStatus::Active);
    assert_eq!(active.joined_at, Some(time(OPENED + 1)));
    assert!(active.role == SquadronRole::Member);
    assert!(visible(&test, ALICE, operation).unwrap().in_signup_audience);
    join(&test, ALICE, operation, vec![]).unwrap();

    test.with_reducer_tx(LEADER.auth(), |ctx| {
        remove_squadron_membership(ctx, owner, applicant, active.version)
    })
    .unwrap();
    assert!(my_squadron_membership(&test.view_context(ALICE.auth())).is_none());
    assert!(visible(&test, ALICE, operation).is_none());
    assert_eq!(
        join(&test, ALICE, operation, vec![]).unwrap_err(),
        NOT_ACCESSIBLE
    );
    leave(&test, ALICE, operation, time(OPENED + 1))
        .expect("can release a seat after losing access");
    assert_eq!(
        visible(&test, DIRECTOR, operation)
            .unwrap()
            .active_signup_count,
        0
    );
}

#[test]
fn a_stale_application_cannot_approve_a_later_request_or_remove_an_active_member() {
    let test = fixture();
    let applicant = ALICE.register(&test);
    let leader = grant(&test, LEADER, &builtins::COMMANDER);
    let squadron_id = seed_squadron(&test, "owner", leader, SquadronRole::Leader);
    let apply = || test.with_reducer_tx(ALICE.auth(), |ctx| apply_to_squadron(ctx, squadron_id));
    let my_application = || {
        my_squadron_membership(&test.view_context(ALICE.auth()))
            .unwrap()
            .version
    };
    apply().unwrap();
    let stale_version = my_application();
    let withdrawal = my_application();
    test.with_reducer_tx(ALICE.auth(), |ctx| {
        leave_squadron(ctx, squadron_id, withdrawal)
    })
    .expect("applicant can withdraw");
    test.clock.set(time(OPENED + 1));
    apply().unwrap();
    let stale = test.with_reducer_tx(LEADER.auth(), |ctx| {
        approve_squadron_application(ctx, squadron_id, applicant, stale_version)
    });
    assert_eq!(
        stale.unwrap_err(),
        "squadron membership changed; reload before retrying"
    );

    let previous = my_application();
    // Approve at the same clock tick to exercise the expected status check too.
    let expected = my_application();
    test.with_reducer_tx(LEADER.auth(), |ctx| {
        approve_squadron_application(ctx, squadron_id, applicant, expected)
    })
    .unwrap();
    let stale = test.with_reducer_tx(LEADER.auth(), |ctx| {
        remove_squadron_membership(ctx, squadron_id, applicant, previous)
    });
    assert_eq!(
        stale.unwrap_err(),
        "squadron membership changed; reload before retrying"
    );
    assert!(my_application().status == SquadronMembershipStatus::Active);
}

#[test]
fn recruitment_and_leader_and_ban_protections_are_enforced() {
    let test = fixture();
    let leader = grant(&test, LEADER, &builtins::COMMANDER);
    let squadron_id = seed_squadron(&test, "owner", leader, SquadronRole::Leader);
    test.with_reducer_tx(ALICE.auth(), |ctx| apply_to_squadron(ctx, squadron_id))
        .unwrap();
    test.with_reducer_tx(TestAuth::internal(), |ctx| {
        let key = ctx.db.squadron().id();
        key.update(Squadron {
            recruiting: false,
            ..key.find(squadron_id).unwrap()
        });
        Ok::<_, String>(())
    })
    .unwrap();
    assert_eq!(
        test.with_reducer_tx(BOB.auth(), |ctx| apply_to_squadron(ctx, squadron_id))
            .unwrap_err(),
        "this squadron is not accepting applications"
    );
    let alice = my_squadron_membership(&test.view_context(ALICE.auth())).unwrap();
    test.with_reducer_tx(LEADER.auth(), |ctx| {
        approve_squadron_application(ctx, squadron_id, alice.user_id, alice.version)
    })
    .expect("closing recruitment doesn't discard existing requests");

    let leader_version = || {
        my_squadron_membership(&test.view_context(LEADER.auth()))
            .unwrap()
            .version
    };
    let expected = leader_version();
    assert!(
        test.with_reducer_tx(LEADER.auth(), |ctx| {
            leave_squadron(ctx, squadron_id, expected)
        })
        .is_err()
    );
    let expected = leader_version();
    assert!(
        test.with_reducer_tx(DIRECTOR.auth(), |ctx| {
            remove_squadron_membership(ctx, squadron_id, leader, expected)
        })
        .is_err()
    );

    let bob_id = BOB.register(&test);
    test.with_reducer_tx(TestAuth::internal(), |ctx| {
        ctx.db.squadron_membership().insert(SquadronMembership {
            user_id: bob_id,
            squadron_id,
            status: SquadronMembershipStatus::Banned,
            role: SquadronRole::Member,
            joined_at: None,
            created_at: ctx.timestamp,
            updated_at: ctx.timestamp,
        });
        Ok::<_, String>(())
    })
    .unwrap();
    let ban = || {
        my_squadron_membership(&test.view_context(BOB.auth()))
            .unwrap()
            .version
    };
    let expected = ban();
    assert!(
        test.with_reducer_tx(BOB.auth(), |ctx| leave_squadron(ctx, squadron_id, expected))
            .is_err()
    );
    let expected = ban();
    assert!(
        test.with_reducer_tx(LEADER.auth(), |ctx| {
            remove_squadron_membership(ctx, squadron_id, bob_id, expected)
        })
        .is_err()
    );
    assert!(ban().status == SquadronMembershipStatus::Banned);
}
