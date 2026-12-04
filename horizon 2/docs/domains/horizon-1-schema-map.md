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
| `users` | `horizon_user` and `citizen_identity` already separate the internal member ID from the Citizen iD account. This covers sign-in identity, not Horizon 1 profile, rank, or membership state. |
| `roles`, `permissions` | `access_role`, `access_permission`: private catalogs with stable numeric IDs and unique slugs. |
| `role_user`, `permission_role` | `access_user_role`, `access_role_permission`: private sets of ID pairs. `user_id` refers to `horizon_user.id`, never a Citizen iD, Discord, or Horizon 1 ID. |
| `member_preferences` | Deferred. Separate Horizon-owned profile and participation preferences from identity claims and access grants. |
| `auth_audit_logs` | `identity_audit` already records Citizen iD identity creation/profile changes. It is not a copy of the old login/security log; decide historical retention separately. |
| `rsi_change_requests` | Not ported as a Laravel verification queue. Citizen iD is the source of current verified RSI claims; unresolved legacy requests need a separate disposition if retained. |
| `password_reset_tokens`, `sessions`, `personal_access_tokens`, `failed_attempts` | Retired as Horizon 1 authentication machinery. Do not import passwords, tokens, verification secrets, or session payloads. |
| `cache`, `cache_locks`, `jobs`, `job_batches`, `failed_jobs` | Retired as Laravel infrastructure. Horizon 2 Discord jobs are domain records, not copies of Laravel's queue. |

The access tables are additive. They have no public view, grant reducer, seed
data, or effect on Citizen iD login. The link rows store only the two IDs, so
SpaceTimeDB's identical-row deduplication gives one row per grant. Legacy pivot
IDs and timestamps are not part of those sets. If grant history is retained, map
it to a separately designed audit record.

SpaceTimeDB does not enforce Laravel foreign keys or cascades. Future grant
reducers must check that both references exist, authorize the caller, and write
grant/revoke history atomically. The same applies to cleanup when removing
referenced records. Role slugs must be normalized by those reducers before
lookup and insertion; unique strings alone do not reproduce SQL collation.
Do not seed grants from Citizen iD or Discord role claims.

## Scheduled Operations

| Horizon 1 tables | Horizon 2 disposition |
| --- | --- |
| `operations` | `operation` stores scheduled metadata and typed lifecycle, scope, kind, and outcome. The creator and optional owning squadron are independent of additional `operation_audience_squadron` links. The links use IDs rather than CSV squadron names. |
| `operation_roles` | `operation_role` stores stable role IDs, display metadata, capacity, minimums, required flags, and sort order. The effects of requirements on signup/start remain undecided; the legacy requirements JSON is not ported here. |
| `operation_participants` | `operation_participant` stores pre-start signup, one optional role ID, notes, and an optional sign-off timestamp. A key derived from operation and user IDs preserves one signup per pair. `slot`, runtime status, and final attendance are not part of this signup row. |

All four tables are private, additive, and unseeded. User references are
Horizon 2 IDs, and squadron references stay unwritten until a Horizon 2
squadron source exists. Reducers must validate referenced rows and require an
assigned role to belong to the same operation. An audience link is not a
management grant, and the presence of a sign-off timestamp does not decide
whether a role still consumes capacity. The [operations behavior
map](operations-behavior-map.md#decisions-before-implementation) tracks the
open workflow and visibility decisions. This slice adds storage only: no
reducers, public views, imports, or backfills.

## Deferred Domain Tables

| Domain | Horizon 1 tables | What the port needs to preserve |
| --- | --- | --- |
| Operation templates | `operation_templates` | Model template scope and reusable fields after the editor and ownership rules are settled; do not copy the legacy payload blob. |
| Runtime and attendance | `operation_discord_channels`, `operation_sync_runs` and runtime/reporting fields on `operations`, `operation_participants`, and `users` | Retain attendance outcomes, sync provenance, and report history. Design Discord job and delivery state separately. |
| Squadrons | `squadrons`, `squadron_members` | Retain stable squadron and membership references, command scopes, and Discord routing metadata. |
| Promotions | `promotion_offers` | Preserve offer state, actors, deadlines, and terminal history; map resulting access grants separately. |
| Media | `media` and operation image/icon fields | Keep object metadata, ownership, and access in SpaceTimeDB. Keep binaries in object storage and verify that references resolve. |
| Ledger | `wipe_cycles`, `ledger_accounts`, `ledger_ship_assets`, `ledger_transactions`, `ledger_trades`, `ledger_inventory_items`, `ledger_activity_logs` | Retain account/wipe ownership, exact fixed-point amounts and quantities, and receipt provenance. Do not turn financial decimals into floats. |
| Transfers | `ledger_transfer_requests` | Retain both owners, approval and reversal actors, status history, and links to the original and reversing receipts. |
| Settlements | `operation_settlements` | Retain draft/final/reopened state and original receipt and inventory links. Verify that import cannot replay payouts. |
| UEX catalog | `uex_companies`, `uex_factions`, `uex_jurisdictions`, `uex_star_systems`, `uex_planets`, `uex_moons`, `uex_cities`, `uex_space_stations`, `uex_outposts`, `uex_poi`, `uex_terminals`, `uex_categories`, `uex_commodities`, `uex_items`, `uex_vehicles`, `uex_category_attributes`, `uex_item_attributes` | Key retained reference data by UEX identifiers; decide which values to refresh from UEX rather than copy. |
| UEX prices and sync | `uex_sync_runs`, `uex_commodity_prices`, `uex_item_prices`, `uex_fuel_prices`, `uex_vehicle_purchase_prices`, `uex_vehicle_rental_prices`, `uex_vehicle_loaners`, `uex_refinery_capacities`, `uex_refinery_yields`, `uex_currencies_index`, `uex_game_versions` | Retain exact values and source provenance where needed; distinguish refreshable snapshots from data referenced by historical ledger rows. |
| Archive | `archive_topics`, `archive_entries`, `archive_categories`, `archive_tags`, `archive_category_entry`, `archive_entry_tag` | Preserve authorship, taxonomy links, topic-less entries, and deliberate archival/deletion state. |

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
