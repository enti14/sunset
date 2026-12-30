use super::lan::LanSettings;
use super::*;
use sunset_sim::lan::{NetConfig, hub::HubConfig};

impl crate::game::ServerGame<'_> {
    /// Start the network side and the play-state hub: for the LAN (with the
    /// host's own profile reserved) or for a dedicated server (no host).
    pub fn lan_host(
        &mut self,
        lp: &mut crate::game::server_side::ServerTurn,
        settings: LanSettings,
        net: NetConfig,
        config: HubConfig,
    ) -> Result<()> {
        if self.common.options.developer_single_player && net.listen {
            return Err(
                sunset_game_data::lang::get("sunset.developer_offline.single_player").into(),
            );
        }
        self.start_lan_hub(lp, settings, net, config)
    }
}
