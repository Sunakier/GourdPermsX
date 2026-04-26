use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

use pumpkin_plugin_api::{
    command::{Command, CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, Number, StringType},
    commands::CommandHandler,
    server::Server,
    text::TextComponent,
};

use crate::data::{Group, PluginData};

pub fn create_group_command(plugin_data: Arc<RwLock<PluginData>>) -> Command {
    let aliases = ["create_group".to_string()];
    let description = "Creates a group with a specified name and weight (priority).";

    let command =
        Command::new(&aliases, description).execute(CreateGroupCommandHandler { plugin_data });

    let arg1 = CommandNode::argument("group_name", &ArgumentType::String(StringType::SingleWord));
    let arg2 = CommandNode::argument(
        "weight",
        &ArgumentType::Integer((Some(0), Some(u16::MAX as i32))),
    );

    arg1.then(arg2);
    command.then(arg1);

    command
}

pub struct CreateGroupCommandHandler {
    plugin_data: Arc<RwLock<PluginData>>,
}

impl CommandHandler for CreateGroupCommandHandler {
    fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let group_name_value = args.get_value("group_name");
        let weight_value = args.get_value("weight");

        match (group_name_value, weight_value) {
            (Arg::Simple(group_name), Arg::Num(maybe_weight)) => {
                if let Ok(weight) = maybe_weight
                    && let Number::Int32(weight) = weight
                {
                    let mut plugin_data = self.plugin_data.write().unwrap();

                    if !plugin_data.groups.contains_key(&group_name) {
                        sender.send_message(TextComponent::text(&format!(
                            "Successfully created group \"{}\" with a weight of {}.",
                            group_name, weight
                        )));

                        plugin_data.groups.insert(
                            group_name.clone(),
                            Group {
                                name: group_name,
                                permissions: HashMap::new(),
                                weight: weight as u16,
                            },
                        );

                        plugin_data.save();
                    } else {
                        sender.send_message(TextComponent::text("Group already exists!"));
                    }

                    return Ok(1);
                }

                Err(CommandError::CommandFailed(TextComponent::text(
                    "Invalid weight.",
                )))
            }
            _ => Err(CommandError::CommandFailed(TextComponent::text(
                "Invalid arguments.",
            ))),
        }
    }
}
