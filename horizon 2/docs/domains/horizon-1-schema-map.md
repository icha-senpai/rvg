# Horizon 1 to Horizon 2 Schema Map

This inventory covers the 70 distinct tables defined by the 77 checked-in
[Laravel migrations](../../../backend/database/migrations), including the UEX
tables created in a loop. It describes the source schema, not the state of a
deployed Horizon 1 database.

Horizon 1 remains unchanged. Horizon 2 declares the intended domain state in
its SpaceTimeDB module rather than replaying Laravel's migration history.
Implementations are ordered by the
[foundation design](../architecture/foundation-design-spec.md#24-suggested-domain-migration-order).

## Identity and Access

| Horizon 1 tables | Horizon 2 disposition |
| --- | --- |
| `users` | `horizon_user` and `citizen_identity` separate the internal member ID from the Citizen iD account. `member_profile` and `member_preference` retain Horizon-owned self-service data separately from identity claims, rank, and membership. |
| `roles`, `permissions` | `access_role`, `access_permission`: private catalogs with stable numeric IDs and unique slugs. |
| `role_user`, `permission_role` | `access_user_role`, `access_role_permission`: private sets of ID pairs. `user_id` refers to `horizon_user.id`, never a Citizen iD, Discord, or Horizon 1 ID. |
| `member_preferences` | `member_preference` retains participation status, leave dates, preferred times, focus, participation roles, and notes. |
| `auth_audit_logs` | Do not port or import old login/security logs. Keep Horizon 2's existing `identity_audit` for Citizen iD identity creation/profile changes. |
| `rsi_change_requests` | Do not port the verification queue or import unresolved requests. Citizen iD is the source of current verified RSI claims. |
| `password_reset_tokens`, `sessions`, `personal_access_tokens`, `failed_attempts` | Retired as Horizon 1 authentication machinery. Do not import passwords, tokens, verification secrets, or session payloads. |
| `cache`, `cache_locks`, `jobs`, `job_batches`, `failed_jobs` | Retired as Laravel infrastructure. Horizon 2 Discord jobs are domain records, not copies of Laravel's queue. |

Publication does not seed or assign roles. The SpaceTimeDB database owner
explicitly calls `bootstrap_access` with a verified Horizon user ID and
either Director or Technical Director. This creates the initial catalog
and grants the initial administrator in one transaction. Repeating the same
request is safe; a different bootstrap target is rejected while a verified
administrator exists. If no verified administrator remains, the database
owner can recover access with another verified account.
For operator access, set the optional publish environment value
`HORIZON_DB_OPERATOR_IDENTITY` to the database owner's SpaceTimeDB identity
(not a token or the database's identity). This allows that exact caller
through the connection hook without creating a Horizon user. SpaceTimeDB
still enforces owner-only access to `bootstrap_access`.

For an already-published module, the operator can set that value in the
CLI process environment and use `publish --env-only` against the explicit
database and server. Then pass one JSON argument to `call ... bootstrap_access`:
`[0, {"Time":{"__timestamp_micros_since_unix_epoch__":0}}, 42, {"technicalDirector":[]}]`.
Replace `42` with the verified Horizon user ID; use `{"director":[]}` for
Director. The first two values are transport fields; no request is scheduled.

Both administrator roles can grant or revoke built-in roles. The reducers
validate the references, normalize slugs, deny removal of the last verified
administrator, and append changes to private `access_audit` in the same
transaction. No-op retries do not duplicate grants or audit rows. Legacy
pivot IDs and timestamps are not imported. Citizen iD verification is
eligibility, not a grant; Member enrollment is explicit and Discord roles
never convey Horizon authority. The sign-in contract is unchanged.

`my_access` returns only the caller's grants, active squadron appointment,
and effective scoped permissions. `access_command_directory` returns
command IDs and assignments only to the two administrator roles. The
permission catalog starts with access and the basic squadron/operation
capabilities used by the first Operations workflow.

## Rank and Command Structure

The Horizon 2 access module defines built-in roles for Member, C.I.T.,
Commander, Wing Commander, Admiral, Grand Admiral, Director, and Technical
Director. Member is the baseline for verified users, but this slice does not
assign it at sign-in. Lieutenant stays a local squadron appointment. C.I.T.
is a probationary squadron leader with the same squadron authority as a
Commander; confirming the rank does not change the appointment. Director
and Technical Director are separate appointments with the same full
application authority, outside the ordinary promotion ladder.

`command_grand_admiral`, `command_admiral`, `command_wing`, and `squadron_wing`
store the command structure from Grand Admiral through squadron. A command
can exist without an assignee, and admirals, wings, and squadrons need not be
attached to a parent yet. Three direct reports is a planning target, not a
schema constraint. No fixed fan-out limit is enforced.

Administrator reducers create, link, and fill command seats after validating
their references. An unassigned rank has no command permissions. Only an
administrator or the active C.I.T./Commander of that squadron can appoint
or remove a lieutenant, and the existing Horizon 1 cap of two active
lieutenants is preserved. This is separate from the uncapped upper command
hierarchy. Revoking a rank disables its command permissions immediately;
vacating the seat is a separate action. An explicit regrant can reactivate
an appointment that has not been vacated. Operations checks audience and
follows the actual command assignment chain instead of comparing rank
levels. Promotion offers and squadron enrollment are still separate
workflows.

## Member Profiles and Preferences

The private `member_profile` and `member_preference` tables each store at
most one row per Horizon user ID. Profiles keep callsign, bio, time zone,
region, favorites, gameplay labels, self-rated experience, and tags.
Preferences keep participation and availability, leave of absence, preferred
times and roles, operation commitment, notification choices, and theme.
Free-text availability is separate from the structured participation status;
neither changes account status or grants access. Leave is a calendar date,
not a timestamp. The profile's preferred roles and the participation form's
role list are separate inputs in Horizon 1.

A future import must crosswalk verified Horizon user IDs and flag duplicate
legacy preference rows rather than silently choosing one. Missing legacy
lists normalize to empty, while missing leave dates or ratings remain unset.
Future writers must validate calendar dates, time zones, rating ranges, and
supported notification keys and themes. No rows are seeded on login, no new
views expose profile data, and no identity or access reducers change.

## Scheduled Operations

| Horizon 1 tables | Horizon 2 disposition |
| --- | --- |
| `operations` | `operation` stores scheduled metadata, an optional maximum player count, and typed lifecycle, scope, kind, and outcome. The creator and optional owning squadron are independent of additional `operation_audience_squadron` links. The links use IDs rather than CSV squadron names. |
| `operation_roles` | `operation_role` stores stable role IDs, display metadata, capacity, minimums, required flags, and sort order. The effects of requirements on signup/start remain undecided; the legacy requirements JSON is not ported here. |
| `operation_participants` | `operation_participant` stores pre-start signup, one optional assigned role, separate role preferences, notes, and an optional sign-off timestamp. A key derived from operation and user IDs preserves one signup per pair. Preferences do not fill role slots. `slot`, runtime status, and final attendance are not part of this signup row; see the [live roster contract](operations-behavior-map.md#horizon-2-live-roster). |

All four tables are private, additive, and unseeded. The first Operations
workflow adds authorized draft creation, publication, and self-signup.
`operation_draft_request` stores a creator-scoped nonce for creation
retries; existing operations need no backfill. `visible_operations`
projects authorized operations, role counts, and the caller's own signup.
User and squadron references use Horizon 2 IDs; an audience link is not a
management grant. `operation_lifecycle` privately records actual start and
resolution times and actors; `operation_results` exposes terminal outcomes
through audience and management checks. See the [implemented workflow](operations-behavior-map.md#horizon-2-first-backend-slice)
for the exact scope and intentional differences from Horizon 1.

## Operation Templates

`operation_template` stores typed defaults from `operation_templates`:
title, descriptions, operation kind, gameplay type, branch, strictness,
locations, and suggested visibility. Scope is personal, squadron, or
organization-wide (legacy `global`). Template scope governs access to the
template, not ownership or audience of the resulting operation. The creator
is recorded independently of scope.

`operation_template_role` stores ordered role defaults with their name,
display label, optional capacity, and required flag. Missing capacity means
unlimited; zero means closed. A future import should prefer the typed role
entries, using legacy `slots` only when the role list was absent. Do not
reuse legacy role IDs or turn CSV squadron names into audience links.

Both tables are private, additive, and unseeded. They store no dates for the
operation, owning squadron defaults, audience links, signups, Discord state,
or settlement data. A future writer must authorize template use separately
from operation creation, choose the owner and audience on the new draft, and
copy role defaults to fresh operation role rows. Changes to a template must
not affect existing operations. No editor, reducers, views, or imports are
added here.

## Operation Runtime

| Horizon 1 storage | Horizon 2 disposition |
| --- | --- |
| `operation_discord_channels` | `operation_voice_channel` keeps the ordered internal layout separate from optional Discord channel IDs. `operation_voice_layout` stores the revision used to guard concurrent layout edits. |
| Runtime fields on `operation_participants` | `operation_runtime_member` holds one live roster row per operation/user pair, including walk-ins without a signup. Channel assignment, live status, presence time, and notes do not overwrite the scheduled signup. |
| `operation_sync_runs` | `operation_presence_sync` retains each Discord scan's time, actor, source channels, and typed member observations. A Discord walk-in observation also means present in that scan. Manual walk-ins do not rewrite scan history. |

All three tables are private, additive, and unseeded. Writers must verify
Horizon user and operation references, require assigned channels to belong to
the same operation, and keep one classification per member in each scan.
`NotObserved` is not a final no-show: users without a matching Discord identity
must not be inferred absent. Presence evidence, final attendance, and Discord
delivery state are separate. No reducers, jobs, imports, or public views are
added here.

## After-Action Reports and Final Attendance

| Horizon 1 storage | Horizon 2 disposition |
| --- | --- |
| `operations.after_action_report` and `after_action_report_updated_at` | `operation_after_action_report` stores a complete revision, including optional text, recording time, and the Horizon editor when known. Horizon 1 stores only the latest version; a future import can retain it but cannot reconstruct earlier edits. |
| `operations.after_action_*_user_ids` | `operation_report_attendance` holds one outcome per report revision and Horizon user: attended, no-show, signed off early, or excused. Absence of an outcome is unclassified, not a no-show. |
| Attendance counters on `users` | Derive from each operation's latest reviewed revision when needed; do not import the counters or count superseded outcomes. |

These tables are private and unseeded. The review reducer writes each complete
revision and its verdicts atomically on a completed operation. The highest
report ID for that operation is current; prior revisions are retained. A
missing report or verdict means unreviewed, not absent. The latest finalized
settlement locks verdict changes; text-only corrections never move its pinned
report. See the [review workflow](operations-behavior-map.md#horizon-2-after-action-review).
No imports are performed.

## Discord Orchestration

| Horizon 1 storage or effect | Horizon 2 disposition |
| --- | --- |
| `operations.discord_message_targets` / `discord_message_id` | `discord_announcement_delivery` tracks one Discord message per operation and channel, plus removal time and the last applied job when known. Legacy IDs without a verifiable channel must not be guessed. |
| Inline announcement and voice-channel calls | `discord_job` stores one typed effect for one target, with an idempotency key, attempt/lease state, and a sanitized error code. Cleanup jobs can retain the Discord channel ID after the internal voice layout is removed. |

Both tables are private, additive, and unseeded. Enqueueing must eventually be
atomic with the originating operation change, and claims and acknowledgements
must be limited to the authorized worker. Future reducers must resolve and
recheck audience access before sending, prevent stale jobs from overwriting
newer delivery state, and reconcile uncertain responses before retrying a
Discord create. A database idempotency key alone does not make an external
send exactly-once. Voice provisioning continues to use the existing layout
table for the resulting Discord ID.

No worker, reducers, target selection, imports, or external effects are added
here. Ping policy and edit-versus-repost behavior remain open in the
[operations behavior map](operations-behavior-map.md#decisions-before-implementation).

## Squadrons and Membership

| Horizon 1 storage | Horizon 2 disposition |
| --- | --- |
| `squadrons` | `squadron` stores stable IDs, unique names and slugs, lifecycle status, identity and recruiting fields, and the optional Discord routing channel. Operation owners and audience links can reference this ID without changing their existing schema. |
| `squadron_members` | `squadron_membership` stores one current row per Horizon user across all squadrons, including pending applications and bans. It stores local member, lieutenant, and leader roles separately from global access grants. |

Both tables are private and unseeded. The [first membership workflow](squadron-membership.md)
adds caller-scoped directory and membership reads, application, approval,
removal and self-service leaving. The active leader membership
is the command source; there is no duplicate `leader_id` on the squadron.
Command assignment reducers check active status for command, enforce one active
leader and the lieutenant cap, and perform leadership transfers atomically.
Leaving or removal ends the current membership; history belongs in a future
audit record, not in rows that block new applications. A pending application
or ban does not grant command.

A future import must flag duplicate memberships and disagreements between
`squadrons.leader_id` and membership roles for review. Do not infer leadership
from Discord or global roles. Legacy Discord sync health must be rechecked,
not carried forward as proof that a link works; emblem paths remain deferred
to media. Squadron provisioning and audit history remain separate work. No
memberships are imported and no Discord sync is triggered by these reducers.

## Promotion Offers

| Horizon 1 storage | Horizon 2 disposition |
| --- | --- |
| `promotion_offers` | `promotion_offer` records the recipient, issuer, proposed move between Horizon `access_role` IDs, optional branch, deadline, and typed resolution. Acceptance is by the recipient; cancellation can record a separate actor; expiry has no user actor. Terminal records remain as history. |
| One pending offer per recipient (legacy workflow rule) | `promotion_pending_offer` reserves one slot per recipient and can reference an offer only once. Writers must open and close the slot atomically with the offer and validate that it references a pending offer for that recipient. |

Both tables are private, additive, and unseeded. This is for global rank
offers, not squadron-local promotions. A future import must crosswalk users and
rank slugs to Horizon IDs and flag duplicate pending offers or unknown
mappings for review. Branch is Horizon domain data, not a Discord role ID:
legacy branch roles require a reviewed mapping, and Discord DM/quarter
message IDs belong to future promotion delivery tracking.

No workflow, rank grants, expiry scheduler, or notification jobs are added.
Future acceptance must verify the recipient and deadline, recheck the current
rank and eligibility, and commit the grant change and resolution atomically.
Importing a terminal offer must not apply the promotion again.

## Media Metadata and Attachments

| Horizon 1 storage | Horizon 2 disposition |
| --- | --- |
| `media` ownership and object metadata | `media_asset` records the Horizon owner, collection, visibility, original and optional variant object keys, MIME type, byte size, dimensions, and alt text. Files live in object storage. Laravel disk names, arbitrary metadata JSON, credentials, and signed URLs are not stored here. |
| `media.mediable_type` / `mediable_id` | `media_attachment` stores one current avatar per user, emblem per squadron, and image per operation. An asset may be unattached or reused without duplicating its metadata or object. Site and ship assets are library records here; ship attachment rules are deferred. |

Both tables are private, additive, and unseeded. Future writers must verify the
objects, owner and target IDs, enforce collection/attachment compatibility, and
authorize attachment changes. Detaching an asset does not delete its objects.
Downloads must respect the asset visibility and the target's access rules;
legacy `public` disk placement is not evidence of consent to publish an asset.

A future import must verify object keys and file availability, reconcile
duplicate legacy rows pointing to the same file (including conflicting
metadata), and map owners and targets through Horizon IDs. Operation `image_url`
and squadron `emblem_path` fallbacks require separate review; arbitrary URLs or
paths are not trusted object references. Operation icon styling is not an
attachment. No uploads, signing, serving, or imports are added here.

## Ledger Foundation

| Horizon 1 storage | Horizon 2 disposition |
| --- | --- |
| `wipe_cycles` | `ledger_wipe_cycle` retains version, wipe classification, dates, and current-cycle status. Archived cycles are historical; switching the current cycle must be atomic in future reducers. |
| `ledger_accounts` | `ledger_account` stores a typed owner: one Horizon user, one squadron, or the Horizon treasury. Accounts persist across wipes. An acting user on a legacy shared account is not the account owner. |
| `ledger_transactions` | `ledger_receipt` records an account and wipe cycle, the signed amount and actual currency, and provenance for manual entries, transfers, or operation settlements. A reversal can reference the original receipt. Actor, operation, and UEX references are kept separately from account ownership. |

All three tables are private, additive, and unseeded. Amounts are stored as
signed integer hundredths, preserving the legacy `DECIMAL(18,2)` range. A
legacy expense has a positive stored amount but becomes a negative delta;
income stays positive and adjustments keep their sign. An eventual import
must parse the decimal exactly and compare original and imported totals per
account, wipe cycle, and currency. Do not rewrite a historical receipt's
currency to match the account or combine different currencies into one balance.

Future writers must validate ownership and references, keep archived cycles
read-only, and keep one default account per owner. Derive balances from
receipts using checked integer arithmetic. Transfer and settlement receipts
must be corrected through their originating workflow, not edited as manual
entries. The settlement origin refers to a specific settlement revision.
No balances, first wipe, accounts, receipts, or transfers are created here.

## Funds Transfers

`ledger_fund_transfer_request` stores the funds portion of Horizon 1's
`ledger_transfer_requests`. It pins the source account and either a Horizon
destination account or an external destination. Account IDs resolve the owners;
the requester and reviewers are recorded separately. The wipe cycle, exact
amount in hundredths, currency, and effective date are retained.

Pending and rejected requests have no receipt links. Completion records the
approval, posting time, and original receipt IDs. Reversal keeps that history
and adds its own actor, timestamp, and compensating receipt IDs. An external
payout has only a source-side receipt, including on reversal. Receipts use
`LedgerReceiptOrigin::Transfer` and reversing receipts point to their originals.
The receipt schema itself does not change.

The table is private, additive, and unseeded. Future reducers must check
authorization by state and account, distinct internal accounts, matching
currencies, positive amounts within receipt range, and writable wipe cycles.
Post approval and receipts in the same transaction. Reverse only a completed
request and post the compensating receipts on the original accounts atomically.
These checks and state transitions are not implemented by this slice.

A future import must map posted transfers to their actual receipt accounts.
If a historical request has no receipt, or its reversal points to a different
account than the original, flag ambiguous or conflicting mappings for review;
do not infer them from today's defaults or post any new receipts.

## Ledger Inventory

`ledger_inventory_item` maps Horizon 1's `ledger_inventory_items`. A row
belongs directly to a member, squadron, or the Horizon treasury in one wipe
cycle, not to a cash account. It stores the UEX item, component, or commodity
identifier (or a custom record), along with display metadata, unit, location,
and status. Ship assignment uses a separate link, described under Ledger Ship
Assets.

Quantities use integer ten-thousandths (`DECIMAL(18,4)`); optional purchase
prices and estimated values use integer hundredths (`DECIMAL(18,2)`) in the
recorded currency. Missing values stay distinct from zero. A future import
must parse decimals exactly, reconcile totals by owner, cycle, item and unit,
and flag negative quantities, unknown references, or conflicting source and
reference types rather than silently rewriting them.

The table is private, additive, and unseeded. It can retain operation and
settlement links separately from the latest inventory transfer and the source
item lineage. `last_inventory_transfer_id` refers to an inventory transfer
request, not a fund transfer. Settlement IDs refer to a specific settlement
revision. The lock flag records provenance; future reducers must
enforce it and check ownership, writable cycles, and available quantities.
No inventory moves, valuation logic, imports, or balance changes are added
here.

## Inventory Transfers

`ledger_inventory_transfer_request` stores the inventory portion of Horizon 1's
`ledger_transfer_requests`, separately from funds. It records the original
owner and destination (a Horizon owner or external), wipe cycle, requester,
item reference, and exact quantity in ten-thousandths. The item label and unit
can be retained even if the item later changes. This is not a cash receipt.

Pending and rejected requests have no destination item. Rejection keeps the
reviewer, time, and reason; completion keeps the approval and completion
times and the destination item when applicable. A full internal move can
reuse the source item ID; a partial internal move links a separate item. An
external move has no destination item. A future import may preserve a missing
source ID on a verified completed external move if Horizon 1 deleted the
source row; do not invent an item ID or infer the historical owner from stock
as it exists today. Flag other broken or ambiguous item links for review.

The table is private, additive, and unseeded. Future reducers must verify
ownership, wipe, unit, available quantity, and approval authority at execution
time, and record completion and stock changes atomically. Replaying a
completion must not move stock twice. No move, rejection, approval, or
reversal workflow is added here; Horizon 1 only supports reversals for funds.

## Operation Settlements

| Horizon 1 storage | Horizon 2 disposition |
| --- | --- |
| `operation_settlements.prep_money_rows` | `operation_settlement_prep` holds typed pre-operation funds planning and its last editor. It does not post a payout. |
| `operation_settlements` finalization and reopen fields | `operation_settlement` stores draft, finalized, and reopened revisions. A revision can pin a reviewed after-action report and a ledger wipe cycle. Reopening retains the original finalization and actor when known. |
| `operation_settlements.money_rows` and `loot_rows` | `operation_settlement_allocation` stores ordered typed lines for members, squadrons, or the treasury. Funds are aUEC in integer hundredths; loot quantities are integer ten-thousandths of the recorded unit. Draft lines may be incomplete. Posted lines link the original ledger receipt or inventory item, which in turn references the settlement revision. |
| `operation_participants.starting_auec` and `ending_auec` | `operation_balance_observation` keeps one pair of optional whole-aUEC readings per operation and user. Missing is not zero. These readings are evidence, not automatic payouts or eligibility decisions. |

All four tables are private and unseeded. The draft workflow pins an explicit
wipe cycle and the latest reviewed attendance report. The latest settlement
revision is active; older drafts remain as history. Finalization must
revalidate the exact reviewed attendance revision and recipient eligibility.
Posting allocations and locking the revision must be atomic and safe to
retry. Reopening must preserve original postings, check downstream transfers,
and resolve their ledger effects before a replacement draft can be posted.
This slice does not decide the compensation workflow.

A future import must link already-posted receipts and inventory items without
paying them out again. Horizon 1 can delete receipts on reopen and overwrite
earlier settlement details; flag missing evidence rather than rebuilding
history from current data. Draft saving does not import or post allocations;
see the [settlement draft contract](operations-behavior-map.md#horizon-2-settlement-drafts).

## Ledger Ship Assets

| Horizon 1 storage | Horizon 2 disposition |
| --- | --- |
| `ledger_ship_assets` | `ledger_ship_asset` stores one tracked ship with a personal, squadron, or treasury owner and a wipe cycle. It preserves the optional external UEX vehicle ID, label, location, status, and acquisition details. Identical vehicle models or labels can refer to distinct ships. |
| `ledger_transactions.related_ship_asset_id` | `ledger_receipt_ship` maps a receipt to at most one related ship. Receipt and balance data are unchanged. |
| `ledger_inventory_items.assigned_ship_asset_id` | `ledger_inventory_ship` maps an inventory item to at most one assigned ship. Many receipts and items can refer to the same ship. |

All three tables are private, additive, and unseeded. Purchase prices use
signed integer hundredths (`DECIMAL(18,2)`) in the recorded currency. A
missing price is not zero, and recording a price does not create an expense.
Future writers must validate ship and linked row ownership and wipe scope
before linking, and must not remove historical receipts when retiring a ship.
A future import must crosswalk Horizon record IDs and flag missing or
mismatched links; a UEX model ID is not an owned ship ID. No import,
assignment logic, or payouts are added here.

## Ledger Trades

`ledger_trade` maps Horizon 1's `ledger_trades`. The ledger account identifies
the owner, and each trade records the wipe cycle, historical currency,
optional ship, and external UEX commodity and terminal IDs. Quantities and
cargo capacity retain four decimal places; unit prices, booked costs,
revenue, and profit retain two. Signed profit fields preserve losses.

Horizon 1 adds trade profit to an estimated balance, separate from its
posted transactions. A trade is not a cash receipt in Horizon 2: do not
create one on import or count its profit again in posted balances. A future
import must retain stored results without recalculating them, reconcile
totals per account, wipe, and currency, and flag mismatched owner or ship
links. Horizon 1 trades have no currency column; verify the associated
account's currency before mapping it rather than guessing.

The table is private, additive, and unseeded. Future writers must validate
ownership and wipe scope, keep archived cycles read-only, and settle on
checked fixed-point arithmetic and a rounding rule for new trades. No
imports, price lookups, balance updates, or receipt writes are added here.

## Ledger Audit History

`ledger_audit_event` maps `ledger_activity_logs`. It separates the acting user
from the affected ledger owner and records the action, target kind and
optional ID, wipe cycle, and timestamp. A global wipe event has no ledger
owner; it is not a treasury event. Transfer and settlement events can share
a typed correlation without merging the logs for different owners.

The table is private, additive, and unseeded. Future writers must append
audit events atomically with the underlying change and retain them when a
target is removed. Audit entries are history, not receipts or instructions
to replay. The typed details can hold exact amounts and quantities plus a
sanitized summary; the legacy arbitrary metadata JSON is not copied.

A future import must preserve stable action labels, map targets and owners
through reviewed IDs, and flag unknown or missing references rather than
assigning them to another owner's ledger. A missing legacy actor or target ID
can stay unset. No import, audit-writing logic, or client views are added.

## UEX Schema

| Horizon 1 storage | Horizon 2 disposition |
| --- | --- |
| `uex_companies`, `uex_factions`, `uex_jurisdictions`, `uex_star_systems`, `uex_planets`, `uex_moons`, `uex_cities`, `uex_space_stations`, `uex_outposts`, `uex_poi`, `uex_terminals`, `uex_categories`, `uex_commodities`, `uex_items`, `uex_vehicles` | `uex_catalog_entry` keeps names, identifiers, typed links, and source timestamps by kind and upstream ID. Item and component references both resolve to the item namespace. Optional `uex_catalog_details` adds display metadata, orbit and unresolved parent IDs, physical measurements, feed prices, and flags without changing existing catalog rows. |
| `uex_category_attributes`, `uex_item_attributes` | `uex_catalog_attribute` keeps separate attribute namespaces, item and category links, text, units, and exact values. Optional `uex_attribute_labels` retains the upstream code and slug. |
| `uex_commodity_prices`, `uex_item_prices`, `uex_fuel_prices`, `uex_vehicle_purchase_prices`, `uex_vehicle_rental_prices` | `uex_commodity_price`, `uex_item_price`, `uex_fuel_price`, `uex_vehicle_purchase_price`, `uex_vehicle_rental_price` keep one current observation per subject/terminal pair, separately per feed. They retain report IDs, source labels, prices, and any feed-specific quantities, stock, statuses, or container sizes. |
| `uex_vehicle_loaners` | `uex_vehicle_loaner` keeps each ordered vehicle/loaner pair with its manufacturer and upstream context. |
| `uex_refinery_capacities`, `uex_refinery_yields` | `uex_refinery_capacity` and `uex_refinery_yield` keep separate observations for the same commodity/terminal pair, including report identity, location fields, and current, weekly, and monthly values. |
| `uex_currencies_index`, `uex_game_versions` | `uex_currency_index` stores current and previous values and signed changes by metric key. `uex_game_version` stores live and PTU version strings by scope. |
| `uex_sync_runs` | `uex_sync_run` stores the requested resources, overall state, counts, timestamps, and typed resource outcomes so one feed can succeed while another fails. New market and reference-state records can link to the successful run that supplied them. |

All 28 legacy UEX tables map to 15 private, unseeded Horizon 2 tables. New
tables are additive. UEX IDs are not Horizon record IDs and can overlap across
resource kinds. All legacy `DECIMAL(18,4)` values use signed integer
ten-thousandths, including prices, quantities, measurements, and index
changes. Missing values are distinct from zero.

Future writers must derive stable keys from the feed and upstream identifiers,
validate each link's namespace, parse decimals without floats, and apply a
successful feed update without discarding prior data for failed feeds. Preserve
ambiguous legacy parent IDs as unresolved rather than guessing. Raw upstream
JSON and Laravel bookkeeping timestamps are not copied; source modification
and sync times are retained. These are refreshable snapshots, not a price
history or authority for ownership, inventory, or booked ledger amounts.
No imports, API calls, sync workers, reducers, or public views are added here.

## Archive

| Horizon 1 storage | Horizon 2 disposition |
| --- | --- |
| `archive_topics` | `archive_topic` keeps the title, unique slug, category link and legacy label, publication flag and date, rank threshold, sort order, and authorship. Card and banner images reference verified media assets, not legacy paths. |
| `archive_entries` | `archive_entry` keeps content, authorship, and publication metadata. A missing topic is valid for entries filed directly under categories. The body distinguishes retained legacy HTML from a versioned structured document. |
| `archive_categories` and `archive_tags` | `archive_category` and `archive_tag` keep separate slug namespaces. Topics may point to one category; entries can have multiple categories and tags. |
| `archive_category_entry` and `archive_entry_tag` | `archive_entry_category` and `archive_entry_tag` retain link timestamps and use the entry/term pair as the identity. |

All six tables are private, additive, and unseeded. `deleted_at` preserves
recoverable trash separately from drafts and scheduled publication. Future
writers must validate links, reserve a slug per topic or direct category
as applicable, and keep trashed slugs reserved until explicitly released.
Topic entries must not bypass a topic's visibility. Before exposing archive
reads, map rank thresholds to Horizon access rules and check publication,
trash, and parent visibility server-side; legacy thresholds are not grants.

A future import must crosswalk user, taxonomy, and media IDs. Validate media
objects before linking them and treat legacy HTML as untrusted content;
convert or sanitize it before rendering. Keep trash and its surviving links
without re-creating permanently deleted records. Review restore and purge
cascades separately, especially when a direct entry is in multiple
categories. No imports, content rendering, user views, or writers are added.

The [GPUI Databank preview](../../apps/gpui-operations/README.md) exercises
the Horizon 1 navigation shape with fixtures: a direct entry can sit beside
a topic, the topic can open independently, and its entries have their own
links. The sample editor uses CrabTime Studio's structured document and
updates the reader in the current session, without exposing private tables.
For live authoring, Horizon still owns topic and category links, rank
visibility, and publishing.

## Legacy Data Not Carried Forward

Do not import legacy `operation_participants.attendance_status` or `stats`,
even as historical evidence. This does not change the disposition of reviewed
after-action attendance. Do not import legacy `auth_audit_logs` or unresolved
`rsi_change_requests`. These are Horizon 2 retention decisions, not deletions
from Horizon 1.

Historical drop-only migrations for `companies`, `company_members`, `events`,
`event_roles`, `event_members`, `missions`, and `mission_members` do not define
Horizon 2 tables. They are outside the 70-table count.

## Before Importing Rows

- Confirm what to retain from each domain. Do not infer account ownership or
  privileges from legacy IDs, names, handles, or third-party role claims. Use a
  reviewed crosswalk from Horizon 1 member IDs to verified Horizon 2 users.
- Give each imported record a deterministic source-to-target mapping. Flag
  missing owners, broken links, ambiguous identities, and collisions rather
  than silently replacing already-existing Horizon 2 records.
- Prove the additive schema upgrade against an isolated database before live
  publication. Prove any later row import separately, including a replay and
  canonical comparisons of ownership, amounts, inventory, and receipt links.
