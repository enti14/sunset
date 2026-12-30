/// The hook points. Each does nothing in Sunset.
#[cfg(feature = "client")]
impl crate::game::ClientGame<'_> {
    /// Which hearts the camera player's health bar draws (`PlayerHeartTypeEvent`): `kind` is
    /// vanilla's pick, and a mod may set another.
    pub(in crate::game) fn native_player_heart_type(
        &mut self,
        lp: &mut crate::game::ClientTurn,
        kind: &mut mod_api::client::hud_layout::HeartKind,
    ) {
        self.fire_player_heart_type(lp, kind);
    }
}
