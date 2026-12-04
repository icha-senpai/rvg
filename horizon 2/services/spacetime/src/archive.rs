use spacetimedb::{SpacetimeType, Timestamp, table};

#[derive(SpacetimeType)]
pub struct ArchivePublication {
    pub enabled: bool,
    pub published_at: Option<Timestamp>,
}

#[derive(SpacetimeType)]
pub struct ArchiveStructuredBody {
    pub schema_version: u32,
    pub document_json: String,
}

#[derive(SpacetimeType)]
pub enum ArchiveEntryBody {
    // Imported HTML is source content, not trusted rendered output.
    LegacyHtml(String),
    Structured(ArchiveStructuredBody),
}

#[table(
    accessor = archive_topic,
    private,
    index(accessor = by_category_order, btree(columns = [category_id, sort_order]))
)]
pub struct ArchiveTopic {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    #[unique]
    pub slug: String,
    pub title: String,
    pub description: Option<String>,
    pub category_id: Option<u64>,
    pub legacy_category_label: Option<String>,
    pub card_media_asset_id: Option<u64>,
    pub banner_media_asset_id: Option<u64>,
    pub sort_order: u32,
    pub minimum_rank_level: Option<u8>,
    pub publication: ArchivePublication,
    pub created_by_user_id: Option<u64>,
    pub updated_by_user_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

#[table(
    accessor = archive_entry,
    private,
    index(accessor = by_topic_order, btree(columns = [topic_id, sort_order])),
    index(accessor = by_topic_slug, btree(columns = [topic_id, slug]))
)]
pub struct ArchiveEntry {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    pub topic_id: Option<u64>,
    pub slug: String,
    pub title: String,
    pub excerpt: Option<String>,
    pub body: Option<ArchiveEntryBody>,
    pub banner_media_asset_id: Option<u64>,
    pub sort_order: u32,
    pub minimum_rank_level: Option<u8>,
    pub publication: ArchivePublication,
    pub created_by_user_id: Option<u64>,
    pub updated_by_user_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

#[table(accessor = archive_category, private)]
pub struct ArchiveCategory {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    #[unique]
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    pub sort_order: u32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

#[table(accessor = archive_tag, private)]
pub struct ArchiveTag {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    #[unique]
    pub slug: String,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

#[table(accessor = archive_entry_category, private)]
pub struct ArchiveEntryCategory {
    #[primary_key]
    pub link_key: u128,
    #[index(btree)]
    pub entry_id: u64,
    #[index(btree)]
    pub category_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[table(accessor = archive_entry_tag, private)]
pub struct ArchiveEntryTag {
    #[primary_key]
    pub link_key: u128,
    #[index(btree)]
    pub entry_id: u64,
    #[index(btree)]
    pub tag_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[allow(dead_code)]
pub const fn taxonomy_link_key(entry_id: u64, term_id: u64) -> u128 {
    ((entry_id as u128) << u64::BITS) | (term_id as u128)
}
