mod access;
mod archive;
mod command;
mod discord;
mod ledger;
mod media;
mod operations;
mod promotions;
mod squadrons;
mod uex;
mod users;

use spacetimedb::{ReducerContext, reducer};

#[reducer(init)]
pub fn init(_ctx: &ReducerContext) {
    spacetimedb::log::info!("Horizon 2 module initialized");
}
