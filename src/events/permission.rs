use std::sync::Arc;

use pumpkin_plugin_api::{
    EventHandler, Server,
    events::{EventRef, PlayerPermissionCheckEvent},
};

use crate::{
    data::PluginData,
    utils::{PermissionContext, resolve_permission},
};

pub struct PermissionCheckHandler {
    pub plugin_data: Arc<PluginData>,
}

impl EventHandler<PlayerPermissionCheckEvent> for PermissionCheckHandler {
    async fn handle(&self, _server: Server, event_ref: EventRef<'_, PlayerPermissionCheckEvent>) {
        let Ok(event) = event_ref.get() else {
            tracing::warn!("GourdPermsX could not read permission check event");
            return;
        };
        let id = event.player.get_id().to_string();
        let Ok(player_data) = self.plugin_data.get_or_create_player(&id) else {
            return;
        };
        let context = PermissionContext::for_player(&event.player);
        let Some(result) =
            resolve_permission(&self.plugin_data, &player_data, &event.permission, &context)
        else {
            return;
        };
        let _ = event_ref.update(|permission_event| permission_event.permission_result = result);
    }
}
