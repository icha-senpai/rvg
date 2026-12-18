# Squadron membership: first Horizon 2 workflow

**Goal:** On an already-provisioned recruiting squadron, a verified Horizon member can apply, an authorized manager can approve the application, and a squadron-only operation becomes visible and joinable. Ending that membership removes audience access. A player can still sign off an existing signup under the normal Operations deadline rules.

This is a backend slice. It does not add squadron provisioning, settings, history, membership bans/unbans, a UI, legacy row imports, or Discord sync. Fixtures provision the initial squadron and leader; production provisioning is a separate workflow. Existing command reducers continue to own leader and lieutenant appointments.

## What carries forward from Horizon 1

- [Self-service join and leave](../../../backend/app/Domain/Squadrons/MembershipLifecycleService.php) open a pending request and let the user end their own membership. Horizon 2 enforces one current row per user via the private `squadron_membership` primary key, including pending applications and bans.
- [Managed membership changes](../../../backend/app/Domain/Squadrons/MembershipAdminService.php) can approve or remove a row. Horizon 2 uses separate commands instead of accepting arbitrary role and status changes. Approval gives the local `Member` appointment only; it does not grant global rank, verification, or Discord roles.
- Horizon 1's [management permissions](../../../backend/app/Domain/AccessControl/SquadronAccessService.php) use director, leader and lieutenant checks. Horizon 2 uses the existing `squadron.members.manage` grant scoped to the real command chain. A squadron leader's local appointment scopes their matching global grant; a lieutenant has local membership management. Operations and Squadrons share the same command-scope resolution.
- Horizon 2 accepts new requests only for active, recruiting squadrons. `joined_at` records approval, not the application date. Closing recruitment blocks new applications but doesn't discard pending ones. The manager who is also the applicant cannot approve their own request. To end a leader's membership, change the leader appointment first. None of the membership commands lifts a ban.

## Client contract

| Read or command | Behavior |
| --- | --- |
| `visible_squadrons` | Returns the active directory for verified callers with `squadron.view`, plus a caller's own active squadron and squadrons they manage. Includes whether recruitment is open and whether the caller can manage members. |
| `my_squadron_membership` | The caller's own current record, including a pending application or ban. A recognized caller can still see their own row if they lose verified access. |
| `managed_squadron_memberships` | Current applications and memberships in active squadrons the caller can manage. Exposes stable user ID, display name, local role, status and timestamps—not JWT claims, Discord account IDs, or other contact details. |
| `apply_to_squadron` | A verified caller with read access may open a pending request. Repeating the same pending request is a no-op. An existing row in another squadron (including a ban) is not replaced. |
| `approve_squadron_application` | Requires a manager for the target squadron and a still-verified applicant. Updates the matching pending row to active. |
| `remove_squadron_membership` | Scoped manager rejects a pending application or removes an active member. They cannot remove themselves through the manager command. |
| `leave_squadron` | Ends the caller's own pending application or active membership, including when recruiting is closed or their verified access has ended. |

Approval, removal, and leaving take the current `version` (`status` and `updated_at`) from a view, as well as the squadron ID. A stale request is rejected rather than modifying a new or changed membership. If a command's response is lost, read the current view before retrying. Stopping membership does not rewrite past or current signup rows; the Operations read and signup checks re-evaluate the audience using current membership.

## Verify without a UI

From `horizon 2/`, run `cargo test --locked -p horizon-spacetime`. The [native workflow tests](../../services/spacetime/src/operations/tests.rs) use real reducers and views with fixture accounts. They cover apply → approve → signup → remove → sign off, manager scope and privacy, stale requests, and recruitment, leader, and ban guards. They do not exercise deployment identity verification or browser subscriptions.
