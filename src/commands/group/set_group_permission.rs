use pumpkin_plugin_api::{
    command::{Command, CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, StringType},
    commands::CommandHandler,
    server::Server,
    text::TextComponent,
};

use crate::data::PluginData;

pub fn set_group_permission_command() -> Command {
    let aliases = [
        "set_group_permission".to_string(),
        "set_group_perm".to_string(),
    ];
    let description = "Sets a permission node's value on a group.";

    let command = Command::new(&aliases, description);

    let arg1 = CommandNode::argument("group", &ArgumentType::String(StringType::SingleWord))
        .execute(SetGroupPermissionCommandHandler);
    let arg2 = CommandNode::argument("node", &ArgumentType::String(StringType::Quotable))
        .execute(SetGroupPermissionCommandHandler);
    let arg3 = CommandNode::argument("value", &ArgumentType::Bool)
        .execute(SetGroupPermissionCommandHandler);

    arg2.then(arg3);
    arg1.then(arg2);
    command.then(arg1);

    command
}

pub struct SetGroupPermissionCommandHandler;

impl CommandHandler for SetGroupPermissionCommandHandler {
    fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let group = args.get_value("group");
        let node = args.get_value("node");
        let value = args.get_value("value");

        match (group, node, value) {
            (Arg::Simple(group_str), Arg::Simple(node), Arg::Bool(value)) => {
                let mut plugin_data = PluginData::new();
                plugin_data.read_and_update();

                if let Some(group) = plugin_data.groups.get_mut(&group_str) {
                    group.set_permission(&node, value);
                    sender.send_message(TextComponent::text(&format!(
                        "Set permission \"{}\" on group \"{}\" to {}.",
                        node, group_str, value
                    )));

                    // update permission for all online players in group
                    for player in server.get_all_players() {
                        if let Some(player_data) = plugin_data.players.get(&player.get_id()) {
                            if player_data.groups.contains_key(&group.name) {
                                player.set_permission(&node, value);
                            }
                        }
                    }

                    plugin_data.save();

                    return Ok(1);
                }

                Err(CommandError::CommandFailed(TextComponent::text(
                    "Invalid group.",
                )))
            }
            _ => Err(CommandError::CommandFailed(TextComponent::text(
                "Invalid arguments.",
            ))),
        }
    }
}
