use spacetimedb::{SpacetimeType, Timestamp, table};

use super::{UexAttributeKind, UexCatalogKind};

#[derive(SpacetimeType)]
pub enum UexSyncResource {
    Catalog(UexCatalogKind),
    Attribute(UexAttributeKind),
    CommodityPrices,
    ItemPrices,
    FuelPrices,
    VehiclePurchasePrices,
    VehicleRentalPrices,
    VehicleLoaners,
    RefineryCapacities,
    RefineryYields,
    CurrencyIndexes,
    GameVersions,
}

#[derive(SpacetimeType)]
pub enum UexSyncStatus {
    Running,
    Succeeded,
    PartiallyFailed,
    Failed,
}

#[derive(SpacetimeType)]
pub enum UexSyncResourceOutcome {
    Succeeded(u64),
    Failed(Option<String>),
}

#[derive(SpacetimeType)]
pub struct UexSyncResourceResult {
    pub resource: UexSyncResource,
    pub outcome: UexSyncResourceOutcome,
    pub started_at: Timestamp,
    pub finished_at: Timestamp,
}

#[table(accessor = uex_sync_run, private)]
pub struct UexSyncRun {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    pub scope: String,
    pub requested_resources: Vec<UexSyncResource>,
    pub status: UexSyncStatus,
    pub resource_results: Vec<UexSyncResourceResult>,
    pub total_records: u64,
    pub successful_resources: u16,
    pub failed_resources: u16,
    pub error_summary: Option<String>,
    #[index(btree)]
    pub started_at: Timestamp,
    pub finished_at: Option<Timestamp>,
}
