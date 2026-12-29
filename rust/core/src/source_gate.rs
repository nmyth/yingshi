//! Search startup and config-save gate rules: when the aggregate search waits for the config,
//! which sites are searchable, when a name is automatic/usable and when a metadata download is
//! over budget. The `Site` objects, database, OkHttp and EventBus stay on Android.

pub const METADATA_LIMIT_BYTES: usize = 2 * 1024 * 1024;

/// A real config with every search switch disabled is a final empty list, so the gate waits.
pub fn gate_waits(configured_empty: bool) -> bool {
    configured_empty
}

pub fn searchable(flag: i32) -> bool {
    flag == 1
}

/// A blank or missing name means the app should derive one from the address.
pub fn automatic_name(name: &str) -> bool {
    name.trim().is_empty()
}

/// An existing row's name may replace the derived one only when it says something.
pub fn usable_name(name: &str) -> bool {
    !name.trim().is_empty()
}

/// Metadata downloads are bounded; one byte over the limit is already too much.
pub fn metadata_too_large(bytes: usize) -> bool {
    bytes > METADATA_LIMIT_BYTES
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_gate_waits_only_for_an_empty_config() {
        assert!(gate_waits(true));
        assert!(!gate_waits(false));
    }

    #[test]
    fn only_flag_one_is_searchable() {
        assert!(searchable(1));
        assert!(!searchable(0));
        assert!(!searchable(2));
        assert!(!searchable(-1));
    }

    #[test]
    fn blank_names_are_automatic_and_unusable() {
        assert!(automatic_name(""));
        assert!(automatic_name("   "));
        assert!(!automatic_name("影视线路"));
        assert!(!usable_name(""));
        assert!(!usable_name(" \t"));
        assert!(usable_name("影视线路"));
    }

    #[test]
    fn the_metadata_budget_stops_one_byte_over() {
        assert!(!metadata_too_large(0));
        assert!(!metadata_too_large(METADATA_LIMIT_BYTES));
        assert!(metadata_too_large(METADATA_LIMIT_BYTES + 1));
    }
}
