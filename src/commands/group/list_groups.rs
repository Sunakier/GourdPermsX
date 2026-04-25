use pumpkin_plugin_api::{
    command::{Command, CommandError, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    server::Server,
    text::TextComponent,
};

use crate::data::{Group, PluginData};

pub fn list_groups_command() -> Command {
    let aliases = ["list_groups".to_string()];
    let description = "Lists all groups and their weights.";

    Command::new(&aliases, description).execute(ListGroupsCommandHandler)
}

pub struct ListGroupsCommandHandler;

impl CommandHandler for ListGroupsCommandHandler {
    fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let mut plugin_data = PluginData::new();
        plugin_data.read_and_update();

        let mut msgs: Vec<String> = Vec::new();

        let mut groups = plugin_data
            .groups
            .clone()
            .into_iter()
            .collect::<Vec<(String, Group)>>();
        groups.sort_by_key(|a| a.1.weight);

        for (_, group) in groups {
            msgs.push(format!("{}: {}", group.name, group.weight));
        }

        sender.send_message(TextComponent::text(&msgs.join("\n")));

        Ok(1)
    }
}
