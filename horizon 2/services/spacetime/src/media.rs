use spacetimedb::{SpacetimeType, Timestamp, table};

#[derive(SpacetimeType)]
pub enum MediaCollection {
    Avatar,
    SquadronEmblem,
    OperationImage,
    ShipImage,
    SiteAsset,
}

#[derive(SpacetimeType)]
pub enum MediaVisibility {
    Private,
    Public,
}

#[table(
    accessor = media_asset,
    private,
    index(accessor = by_owner_collection, btree(columns = [owner_user_id, collection]))
)]
pub struct MediaAsset {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    pub owner_user_id: u64,
    pub collection: MediaCollection,
    pub visibility: MediaVisibility,
    pub original_filename: String,
    #[unique]
    pub object_key: String,
    pub thumbnail_object_key: Option<String>,
    pub medium_object_key: Option<String>,
    pub mime_type: String,
    pub size_bytes: u64,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub alt_text: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(SpacetimeType)]
pub enum MediaAttachmentKind {
    Avatar,
    SquadronEmblem,
    OperationImage,
}

#[table(accessor = media_attachment, private)]
pub struct MediaAttachment {
    // One current asset per typed target; the same asset can have several links.
    #[primary_key]
    attachment_key: u128,
    pub kind: MediaAttachmentKind,
    pub target_id: u64,
    #[index(btree)]
    pub asset_id: u64,
    pub attached_at: Timestamp,
}

impl MediaAttachment {
    #[allow(dead_code)]
    pub fn new(
        kind: MediaAttachmentKind,
        target_id: u64,
        asset_id: u64,
        attached_at: Timestamp,
    ) -> Self {
        let kind_key = match &kind {
            MediaAttachmentKind::Avatar => 0_u128,
            MediaAttachmentKind::SquadronEmblem => 1,
            MediaAttachmentKind::OperationImage => 2,
        };
        Self {
            attachment_key: (kind_key << u64::BITS) | (target_id as u128),
            kind,
            target_id,
            asset_id,
            attached_at,
        }
    }
}
