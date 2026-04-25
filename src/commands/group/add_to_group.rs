use pumpkin_plugin_api::{
    command::{Command, CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, StringType},
    commands::CommandHandler,
    server::Server,
    text::TextComponent,
};

use crate::data::PluginData;

pub fn add_to_group_command() -> Command {
    let aliases = ["add_to_group".to_string()];
    let description = "Adds a group to a player.";

    let command = Command::new(&aliases, description);

    let arg1 =
        CommandNode::argument("player", &ArgumentType::Players).execute(AddToGroupCommandHandler);
    let arg2 = CommandNode::argument("group", &ArgumentType::String(StringType::SingleWord))
        .execute(AddToGroupCommandHandler);

    arg1.then(arg2);
    command.then(arg1);

    command
}

pub struct AddToGroupCommandHandler;

impl CommandHandler for AddToGroupCommandHandler {
    fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let player = args.get_value("player");
        let group = args.get_value("group");

        match (player, group) {
            (Arg::Simple(player_str), Arg::Simple(group_str)) => {
                let mut plugin_data = PluginData::new();
                plugin_data.read_and_update();

                if let Some(group) = plugin_data.groups.get(&group_str)
                    && let Some(server_player) = server.get_player_by_name(&player_str)
                    && let Some(player) = plugin_data.players.get_mut(&server_player.get_id())
                {
                    player.add_to_group(group.clone());
                    sender.send_message(TextComponent::text(&format!(
                        "Successfully added {} to group \"{}\".",
                        player_str, group_str
                    )));
                    plugin_data.save();
                }

                Err(CommandError::CommandFailed(TextComponent::text(
                    "Command failed. (Invalid group?)",
                )))
            }
            _ => Err(CommandError::CommandFailed(TextComponent::text(
                "Invalid arguments.",
            ))),
        }
    }
}
