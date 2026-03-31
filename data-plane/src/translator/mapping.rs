use std::collections::HashMap;
use lazy_static::lazy_static;

lazy_static! {
    /// Maps generic domain logical fields to physical Postgres columns
    pub static ref FIELD_TO_COLUMN_MAP: HashMap<&'static str, &'static str> = {
        let mut m = HashMap::new();
        m.insert("owner", "user_id");
        m.insert("status", "record_status");
        m.insert("org", "organization_id");
        m.insert("amount", "transaction_amount");
        m
    };
}

/// Helper function to validate and retrieve column name
pub fn map_field_to_column(field: &str) -> Option<&'static str> {
    FIELD_TO_COLUMN_MAP.get(field).copied()
}
