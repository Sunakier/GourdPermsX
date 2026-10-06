// gp/group/delete.rs

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, StringType},
    commands::CommandHandler,
    server::{Player, Server},
    text::TextComponent,
};
use pumpkin_text_parser::parse_message;

use crate::{config::PluginConfig, data::PluginData, utils::update_player_permissions};

// /gp group delete
pub fn delete_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut delete_cmd = CommandNode::literal("delete");
    let arg1 = CommandNode::argument("group_name", &ArgumentType::String(StringType::SingleWord))
        .execute(DeleteGroupCommandHandler {
            plugin_data,
            plugin_config,
        });

    delete_cmd = delete_cmd.then(arg1);

    delete_cmd
}

pub struct DeleteGroupCommandHandler {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for DeleteGroupCommandHandler {
    fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let group_name_value = args.get_value("group_name");

        match group_name_value {
            Arg::Simple(group_name) => {
                let plugin_config = self.plugin_config.read().unwrap();
                let brand = plugin_config.color.brand.clone();
                let primary = plugin_config.color.primary.clone();
                let secondary = plugin_config.color.secondary.clone();

                if self
                    .plugin_data
                    .remove_group(&group_name)
                    .expect("failed to remove group")
                {
                    for (uid, mut player) in self
                        .plugin_data
                        .get_all_players()
                        .expect("failed to get players")
                    {
                        if player.groups.remove(&group_name) {
                            self.plugin_data
                                .save_player(&uid, &player)
                                .expect("failed to save player data");
                        }
                    }

                    sender.send_message(parse_message(&format!(
                        "&f[&{brand}GourdPerms&f]&{primary} Successfully deleted group &{secondary}{}&{primary}.",
                        group_name
                    )));
                } else {
                    sender.send_message(TextComponent::text("Group doesn't exist!"));
                }

                // update permission for all online players in group
                update_player_permissions(
                    Arc::clone(&self.plugin_data),
                    server.get_all_players().iter().collect::<Vec<&Player>>(),
                );

                Ok(1)
            }
            _ => Err(CommandError::CommandFailed(TextComponent::text(
                "Invalid arguments.",
            ))),
        }
    }
}
