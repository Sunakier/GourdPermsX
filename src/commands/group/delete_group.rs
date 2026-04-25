use std::collections::HashMap;

use pumpkin_plugin_api::{
    command::{Command, CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, Number, StringType},
    commands::CommandHandler,
    server::Server,
    text::TextComponent,
};

use crate::data::{Group, PluginData};

pub fn delete_group_command() -> Command {
    let aliases = ["delete_group".to_string()];
    let description = "Deletes an existing group.";

    let command = Command::new(&aliases, description);

    let arg1 = CommandNode::argument("group_name", &ArgumentType::String(StringType::SingleWord))
        .execute(DeleteGroupCommandHandler);

    command.then(arg1);

    command
}

pub struct DeleteGroupCommandHandler;

impl CommandHandler for DeleteGroupCommandHandler {
    fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let group_name_value = args.get_value("group_name");

        match group_name_value {
            Arg::Simple(group_name) => {
                let mut plugin_data = PluginData::new();
                plugin_data.read_and_update();

                if plugin_data.groups.contains_key(&group_name) {
                    sender.send_message(TextComponent::text(&format!(
                        "Successfully deleted group \"{}\".",
                        group_name
                    )));

                    plugin_data.groups.remove(&group_name);
                    plugin_data.save();
                } else {
                    sender.send_message(TextComponent::text("Group doesn't exist!"));
                }

                Ok(1)
            }
            _ => Err(CommandError::CommandFailed(TextComponent::text(
                "Invalid arguments.",
            ))),
        }
    }
}
