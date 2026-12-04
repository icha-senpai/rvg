use spacetimedb::{SpacetimeType, Timestamp, table};

mod state;
mod sync;

#[derive(Clone, Copy, SpacetimeType)]
pub enum UexCatalogKind {
    Company = 1,
    Faction = 2,
    Jurisdiction = 3,
    StarSystem = 4,
    Planet = 5,
    Moon = 6,
    City = 7,
    SpaceStation = 8,
    Outpost = 9,
    PointOfInterest = 10,
    Terminal = 11,
    Category = 12,
    Commodity = 13,
    Item = 14,
    Vehicle = 15,
}

#[derive(SpacetimeType)]
pub struct UexCatalogReference {
    pub kind: UexCatalogKind,
    pub uex_id: u64,
}

impl UexCatalogReference {
    // UEX IDs are unique only within a resource namespace.
    #[allow(dead_code)]
    pub const fn key(&self) -> u128 {
        ((self.kind as u128) << u64::BITS) | (self.uex_id as u128)
    }
}

#[table(
    accessor = uex_catalog_entry,
    private,
    index(accessor = by_kind, btree(columns = [kind]))
)]
pub struct UexCatalogEntry {
    // Writers derive this from the kind and upstream ID, not a legacy row ID.
    #[primary_key]
    pub catalog_key: u128,
    pub kind: UexCatalogKind,
    pub uex_id: u64,
    pub name: Option<String>,
    pub full_name: Option<String>,
    pub code: Option<String>,
    pub slug: Option<String>,
    pub source_type: Option<String>,
    pub uuid: Option<String>,
    pub image_url: Option<String>,
    pub parent: Option<UexCatalogReference>,
    pub related: Vec<UexCatalogReference>,
    pub is_available: Option<bool>,
    pub game_version: Option<String>,
    pub source_modified_at: Option<Timestamp>,
    pub last_synced_at: Timestamp,
}

#[derive(Clone, Copy, SpacetimeType)]
pub enum UexAttributeKind {
    Category = 1,
    Item = 2,
}

impl UexAttributeKind {
    #[allow(dead_code)]
    pub const fn key(self, uex_id: u64) -> u128 {
        ((self as u128) << u64::BITS) | (uex_id as u128)
    }
}

#[table(accessor = uex_catalog_attribute, private)]
pub struct UexCatalogAttribute {
    #[primary_key]
    pub attribute_key: u128,
    pub kind: UexAttributeKind,
    pub uex_id: u64,
    pub parent_uex_id: Option<u64>,
    #[index(btree)]
    pub category_uex_id: Option<u64>,
    #[index(btree)]
    pub item_uex_id: Option<u64>,
    pub name: Option<String>,
    pub source_key: Option<String>,
    pub value_text: Option<String>,
    pub value_number_1e4: Option<i64>,
    pub unit: Option<String>,
    pub source_modified_at: Option<Timestamp>,
    pub last_synced_at: Timestamp,
}

#[derive(SpacetimeType)]
pub struct UexSourceStamp {
    pub source_modified_at: Option<Timestamp>,
    pub last_synced_at: Timestamp,
    pub sync_run_id: Option<u64>,
}

// Keep supplemental fields separate so existing catalog records need no backfill.
#[table(accessor = uex_catalog_details, private)]
pub struct UexCatalogDetails {
    #[primary_key]
    pub catalog_key: u128,
    pub unresolved_parent_uex_id: Option<u64>,
    pub orbit_uex_id: Option<u64>,
    pub display_name: Option<String>,
    pub nickname: Option<String>,
    pub source_kind: Option<String>,
    pub industry: Option<String>,
    pub pad_type: Option<String>,
    pub wiki: Option<String>,
    pub price_buy_1e4: Option<i64>,
    pub price_sell_1e4: Option<i64>,
    pub scu_1e4: Option<i64>,
    pub mass_1e4: Option<i64>,
    pub width_1e4: Option<i64>,
    pub height_1e4: Option<i64>,
    pub length_1e4: Option<i64>,
    pub fuel_quantum_1e4: Option<i64>,
    pub fuel_hydrogen_1e4: Option<i64>,
    pub is_available_live: Option<bool>,
    pub is_visible: Option<bool>,
    pub is_default: Option<bool>,
    pub is_item_manufacturer: Option<bool>,
    pub is_vehicle_manufacturer: Option<bool>,
    pub is_buyable: Option<bool>,
    pub is_sellable: Option<bool>,
    pub is_illegal: Option<bool>,
    pub is_ground_vehicle: Option<bool>,
    pub is_spaceship: Option<bool>,
    pub is_cargo: Option<bool>,
    pub is_mining: Option<bool>,
    pub is_refinery: Option<bool>,
    pub is_medical: Option<bool>,
}

#[table(accessor = uex_attribute_labels, private)]
pub struct UexAttributeLabels {
    #[primary_key]
    pub attribute_key: u128,
    pub code: Option<String>,
    pub slug: Option<String>,
}
