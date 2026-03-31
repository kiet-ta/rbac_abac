/// Helper function to validate and retrieve column name
pub fn map_field_to_column(field: &str) -> Option<&'static str> {
    match field {
        "owner" => Some("user_id"),
        "status" => Some("record_status"),
        "org" => Some("organization_id"),
        "amount" => Some("transaction_amount"),
        _ => None,
    }
}
