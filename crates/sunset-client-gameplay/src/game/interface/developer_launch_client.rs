use super::*;

impl crate::game::ClientGame<'_> {
    /// Join single player's integrated server through memory.
    pub fn connect_local(
        &mut self,
        lp: &mut crate::game::ClientTurn,
        pipe: sunset_protocol::connection::Pipe,
        name: &str,
    ) -> Result<()> {
        self.join_server(lp, "local", name, Some(pipe), None, false, false, None)
    }
    pub(in crate::game) fn join_server(
        &mut self,
        lp: &mut crate::game::ClientTurn,
        address: &str,
        name: &str,
        local: Option<sunset_protocol::connection::Pipe>,
        cookies: Option<sunset_client::net::Cookies>,
        lan: bool,
        realm: bool,
        list_name: Option<&str>,
    ) -> Result<()> {
        if local.is_none() && self.common.options.developer_single_player {
            return Err(
                sunset_game_data::lang::get("sunset.developer_offline.single_player").into(),
            );
        }
        self.connect_remote_session(lp, address, name, local, cookies, lan, realm, list_name)
    }
}
