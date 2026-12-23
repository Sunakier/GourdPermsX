// gp/group/suffix/unset.rs

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::Arg,
    commands::CommandHandler,
    server::{Player, Server},
};

use crate::{
    config::PluginConfig, data::PluginData, language::Language, utils::update_player_permissions,
};

// /gp group suffix unset
pub fn unset_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    CommandNode::literal("unset").execute(UnsetsuffixCommandHandler {
        plugin_data,
        plugin_config,
    })
}

pub struct UnsetsuffixCommandHandler {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for UnsetsuffixCommandHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.group").await?;
        let group = args.get_value("group_name");

        match group {
            Arg::Simple(group_str) => {
                if let Some(mut group) = self.plugin_data.get_group(&group_str) {
                    group.unset_suffix();

                    sender
                        .send_message(lang.message("group.suffix.unset", &[("group", &group_str)]));

                    self.plugin_data
                        .save_group(&group_str, &group)
                        .expect("failed to save group");

                    // update permission for all online players in group
                    update_player_permissions(
                        Arc::clone(&self.plugin_data),
                        server.get_all_players().iter().collect::<Vec<&Player>>(),
                    )
                    .await;

                    return Ok(1);
                }

                Err(lang.error("error.invalid_group"))
            }
            _ => Err(lang.error("error.invalid_arguments")),
        }
    }
}
