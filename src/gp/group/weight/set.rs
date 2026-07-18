use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, Number, StringType},
    commands::CommandHandler,
    server::{Player, Server},
    text::TextComponent,
};
use pumpkin_text_parser::parse_message;

use crate::{
    config::PluginConfig,
    data::PluginData,
    utils::{puuid_to_string, update_player_permissions},
};

// /gp group weight set
pub fn set_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let set_cmd = CommandNode::literal("set");

    let arg1 = CommandNode::argument("weight", &ArgumentType::Integer((Some(0), Some(65535))))
        .execute(SetGroupPermissionCommandHandler {
            plugin_data,
            plugin_config,
        });

    set_cmd.then(arg1);

    set_cmd
}

pub struct SetGroupPermissionCommandHandler {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for SetGroupPermissionCommandHandler {
    fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let group = args.get_value("group_name");
        let weight = args.get_value("weight");

        match (group, weight) {
            (Arg::Simple(group_str), Arg::Num(weight)) => {
                if let Ok(weight) = weight {
                    match weight {
                        Number::Int32(num) => {
                            let plugin_config = self.plugin_config.read().unwrap();
                            let brand = plugin_config.color.brand.clone();
                            let primary = plugin_config.color.primary.clone();
                            let secondary = plugin_config.color.secondary.clone();

                            if let Some(mut group) = self.plugin_data.get_group(&group_str) {
                                group.set_weight(num as u16);
                                self.plugin_data
                                    .save_group(&group_str, &group)
                                    .expect("failed to save group.");

                                update_player_permissions(
                                    Arc::clone(&self.plugin_data),
                                    server.get_all_players().iter().collect::<Vec<&Player>>(),
                                );

                                sender.send_message(parse_message(&format!(
                                    "&f[&{brand}GourdPerms&f]&{primary} Set weight on group &{secondary}{}&{primary} to &a{}&{primary}.",
                                    group_str, num
                                )));

                                Ok(1)
                            } else {
                                Err(CommandError::CommandFailed(TextComponent::text(&format!(
                                    "Failed to get group '{}'",
                                    group_str
                                ))))
                            }
                        }
                        _ => Err(CommandError::CommandFailed(TextComponent::text(
                            "Num was not an Int32.",
                        ))),
                    }
                } else {
                    Err(CommandError::CommandFailed(TextComponent::text(
                        "Failed to get weight. Make sure it is between 0-255.",
                    )))
                }
            }
            _ => Err(CommandError::CommandFailed(TextComponent::text(
                "Invalid arguments.",
            ))),
        }
    }
}
