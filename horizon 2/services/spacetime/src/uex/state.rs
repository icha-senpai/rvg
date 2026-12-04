use spacetimedb::{SpacetimeType, table};

use super::UexSourceStamp;

// Each feed has its own namespace; the ordered pair uses all bits of both IDs.
#[allow(dead_code)]
pub const fn pair_key(subject_uex_id: u64, related_uex_id: u64) -> u128 {
    ((subject_uex_id as u128) << u64::BITS) | (related_uex_id as u128)
}

#[derive(SpacetimeType)]
pub struct UexMarketLabel {
    pub name: Option<String>,
    pub code: Option<String>,
    pub slug: Option<String>,
}

#[table(accessor = uex_commodity_price, private)]
pub struct UexCommodityPrice {
    #[primary_key]
    pub price_key: u128,
    pub source_uex_id: Option<u64>,
    #[index(btree)]
    pub commodity_uex_id: u64,
    #[index(btree)]
    pub terminal_uex_id: u64,
    pub commodity_label: Option<UexMarketLabel>,
    pub terminal_label: Option<UexMarketLabel>,
    pub price_buy_1e4: Option<i64>,
    pub price_buy_avg_1e4: Option<i64>,
    pub price_sell_1e4: Option<i64>,
    pub price_sell_avg_1e4: Option<i64>,
    pub quantity_buy_1e4: Option<i64>,
    pub quantity_buy_avg_1e4: Option<i64>,
    pub quantity_sell_1e4: Option<i64>,
    pub quantity_sell_avg_1e4: Option<i64>,
    pub stock_value_1e4: Option<i64>,
    pub stock_value_avg_1e4: Option<i64>,
    pub status_buy: Option<i32>,
    pub status_sell: Option<i32>,
    pub container_sizes: Option<String>,
    pub quality: Option<i32>,
    pub source: UexSourceStamp,
}

#[table(accessor = uex_item_price, private)]
pub struct UexItemPrice {
    #[primary_key]
    pub price_key: u128,
    pub source_uex_id: Option<u64>,
    #[index(btree)]
    pub item_uex_id: u64,
    #[index(btree)]
    pub terminal_uex_id: u64,
    pub category_uex_id: Option<u64>,
    pub item_name: Option<String>,
    pub item_uuid: Option<String>,
    pub terminal_name: Option<String>,
    pub price_buy_1e4: Option<i64>,
    pub price_sell_1e4: Option<i64>,
    pub source: UexSourceStamp,
}

#[table(accessor = uex_fuel_price, private)]
pub struct UexFuelPrice {
    #[primary_key]
    pub price_key: u128,
    pub source_uex_id: Option<u64>,
    #[index(btree)]
    pub commodity_uex_id: u64,
    #[index(btree)]
    pub terminal_uex_id: u64,
    pub commodity_label: Option<UexMarketLabel>,
    pub terminal_label: Option<UexMarketLabel>,
    pub price_buy_1e4: Option<i64>,
    pub price_buy_avg_1e4: Option<i64>,
    pub source: UexSourceStamp,
}

#[table(accessor = uex_vehicle_purchase_price, private)]
pub struct UexVehiclePurchasePrice {
    #[primary_key]
    pub price_key: u128,
    pub source_uex_id: Option<u64>,
    #[index(btree)]
    pub vehicle_uex_id: u64,
    #[index(btree)]
    pub terminal_uex_id: u64,
    pub vehicle_name: Option<String>,
    pub terminal_name: Option<String>,
    pub price_buy_1e4: Option<i64>,
    pub source: UexSourceStamp,
}

#[table(accessor = uex_vehicle_rental_price, private)]
pub struct UexVehicleRentalPrice {
    #[primary_key]
    pub price_key: u128,
    pub source_uex_id: Option<u64>,
    #[index(btree)]
    pub vehicle_uex_id: u64,
    #[index(btree)]
    pub terminal_uex_id: u64,
    pub vehicle_name: Option<String>,
    pub terminal_name: Option<String>,
    pub price_rent_1e4: Option<i64>,
    pub source: UexSourceStamp,
}

#[table(accessor = uex_vehicle_loaner, private)]
pub struct UexVehicleLoaner {
    #[primary_key]
    pub loaner_key: u128,
    #[index(btree)]
    pub vehicle_uex_id: u64,
    #[index(btree)]
    pub loaner_vehicle_uex_id: u64,
    pub company_uex_id: Option<u64>,
    pub parent_uex_id: Option<u64>,
    pub vehicle_name: Option<String>,
    pub vehicle_full_name: Option<String>,
    pub source: UexSourceStamp,
}

#[derive(SpacetimeType)]
pub struct UexRefineryLocation {
    pub star_system_uex_id: Option<u64>,
    pub star_system_name: Option<String>,
    pub planet_uex_id: Option<u64>,
    pub planet_name: Option<String>,
    pub orbit_uex_id: Option<u64>,
    pub orbit_name: Option<String>,
    pub moon_uex_id: Option<u64>,
    pub moon_name: Option<String>,
    pub space_station_uex_id: Option<u64>,
    pub space_station_name: Option<String>,
    pub city_uex_id: Option<u64>,
    pub city_name: Option<String>,
    pub outpost_uex_id: Option<u64>,
    pub outpost_name: Option<String>,
    pub poi_uex_id: Option<u64>,
    pub faction_uex_id: Option<u64>,
}

#[derive(SpacetimeType)]
pub struct UexRefineryReport {
    pub source_uex_id: Option<u64>,
    pub report_uex_id: Option<u64>,
    pub commodity_name: Option<String>,
    pub terminal_name: Option<String>,
    pub location: Option<UexRefineryLocation>,
    pub value_1e4: Option<i64>,
    pub value_week_1e4: Option<i64>,
    pub value_month_1e4: Option<i64>,
    pub source: UexSourceStamp,
}

#[table(accessor = uex_refinery_capacity, private)]
pub struct UexRefineryCapacity {
    #[primary_key]
    pub refinery_key: u128,
    #[index(btree)]
    pub commodity_uex_id: u64,
    #[index(btree)]
    pub terminal_uex_id: u64,
    pub report: UexRefineryReport,
}

#[table(accessor = uex_refinery_yield, private)]
pub struct UexRefineryYield {
    #[primary_key]
    pub refinery_key: u128,
    #[index(btree)]
    pub commodity_uex_id: u64,
    #[index(btree)]
    pub terminal_uex_id: u64,
    pub report: UexRefineryReport,
}

#[table(accessor = uex_currency_index, private)]
pub struct UexCurrencyIndex {
    #[primary_key]
    pub metric_key: String,
    pub label: Option<String>,
    pub value_1e4: Option<i64>,
    pub value_previous_1e4: Option<i64>,
    pub change_amount_1e4: Option<i64>,
    pub change_percent_1e4: Option<i64>,
    pub source: UexSourceStamp,
}

#[table(accessor = uex_game_version, private)]
pub struct UexGameVersion {
    #[primary_key]
    pub scope_key: String,
    pub live: Option<String>,
    pub ptu: Option<String>,
    pub source: UexSourceStamp,
}
