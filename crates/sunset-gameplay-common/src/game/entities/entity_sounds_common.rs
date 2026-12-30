use sunset_core::nbt::Tag;

pub fn saved_silent(extra: Option<&Tag>) -> bool {
    sunset_sim::save::number(extra.and_then(|tag| tag.get("Silent"))).unwrap_or(0) != 0
}
