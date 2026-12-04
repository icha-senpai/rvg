use spacetimedb::{SpacetimeType, Timestamp, table};

use super::{OperationKind, OperationVisibility};

#[derive(SpacetimeType)]
pub enum OperationTemplateScope {
    Personal(u64),
    Squadron(u64),
    Organization,
}

#[table(accessor = operation_template, private)]
pub struct OperationTemplate {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    #[index(btree)]
    pub scope: OperationTemplateScope,
    pub name: String,
    pub created_by_user_id: u64,
    pub title: Option<String>,
    pub description: Option<String>,
    pub extended_description: Option<String>,
    pub kind: Option<OperationKind>,
    pub gameplay_type: Option<String>,
    pub branch: Option<String>,
    pub strictness: Option<String>,
    pub start_location: Option<String>,
    pub operation_location: Option<String>,
    // This suggests visibility for a draft, not access to the template or a saved audience.
    pub default_visibility: Option<OperationVisibility>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[table(
    accessor = operation_template_role,
    private,
    index(accessor = by_template_order, btree(columns = [template_id, sort_order, id]))
)]
pub struct OperationTemplateRole {
    // Template role IDs are independent of live operation role IDs.
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    pub template_id: u64,
    pub name: Option<String>,
    pub display_name: String,
    // None is unlimited; Some(0) is closed.
    pub capacity: Option<u32>,
    pub is_required: bool,
    pub sort_order: u32,
}
