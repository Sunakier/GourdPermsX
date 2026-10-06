// gp/user/permission/check.rs

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, StringType},
    commands::CommandHandler,
    server::Server,
    text::TextComponent,
};
use pumpkin_text_parser::parse_message;

use crate::config::PluginConfig;

// /gp user permission check
pub fn check_cmd(plugin_config: Arc<RwLock<PluginConfig>>) -> CommandNode {
    let mut check_cmd = CommandNode::literal("check");

    let arg1 = CommandNode::argument("node", &ArgumentType::String(StringType::Quotable))
        .execute(CheckPermissionCommandHandler { plugin_config });

    check_cmd = check_cmd.then(arg1);

    check_cmd
}

pub struct CheckPermissionCommandHandler {
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for CheckPermissionCommandHandler {
    fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let players = args.get_value("players");
        let node = args.get_value("node");

        match (players, node) {
            (Arg::Players(players), Arg::Simple(node)) => {
                let plugin_config = self.plugin_config.read().unwrap();
                let brand = plugin_config.color.brand.clone();
                let primary = plugin_config.color.primary.clone();
                let secondary = plugin_config.color.secondary.clone();

                for player in players {
                    let result = match player.has_permission_set(&node) {
                        Some(true) => "set to &atrue",
                        Some(false) => "set to &cfalse",
                        None => "&7not set",
                    };

                    sender.send_message(parse_message(&format!(
                        "&f[&{brand}GourdPerms&f]&{primary} Permission &{secondary}{}&{primary} on player &{secondary}{}&{primary} is {}&{primary}.",
                        node,
                        player.get_name(),
                        result
                    )));
                }
            }
            _ => {
                return Err(CommandError::CommandFailed(TextComponent::text(
                    "Invalid arguments.",
                )));
            }
        }

        Ok(1)
    }
}
