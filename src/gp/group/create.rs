// gp/group/create.rs

use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, Number, StringType},
    commands::CommandHandler,
    server::Server,
};

use crate::{
    config::PluginConfig,
    data::{Group, Meta, PluginData},
    language::Language,
};

// /gp group create
pub fn create_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut create_cmd = CommandNode::literal("create");
    let mut arg1 =
        CommandNode::argument("group_name", &ArgumentType::String(StringType::SingleWord));
    let arg2 = CommandNode::argument(
        "weight",
        &ArgumentType::Integer((Some(0), Some(u16::MAX as i32))),
    )
    .execute(CreateGroupCommandHandler {
        plugin_data,
        plugin_config,
    });

    arg1 = arg1.then(arg2);
    create_cmd = create_cmd.then(arg1);

    create_cmd
}

pub struct CreateGroupCommandHandler {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for CreateGroupCommandHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.group").await?;
        let group_name_value = args.get_value("group_name");
        let weight_value = args.get_value("weight");

        match (group_name_value, weight_value) {
            (Arg::Simple(group_name), Arg::Num(maybe_weight)) => {
                if let Ok(weight) = maybe_weight
                    && let Number::Int32(weight) = weight
                {
                    if self.plugin_data.get_group(&group_name).is_none() {
                        sender.send_message(lang.message(
                            "group.create",
                            &[("group", &group_name), ("weight", &weight.to_string())],
                        ));

                        self.plugin_data
                            .save_group(
                                &group_name.clone(),
                                &Group {
                                    name: group_name,
                                    permissions: HashMap::new(),
                                    nodes: HashMap::new(),
                                    weight: weight as u16,
                                    is_default: false,
                                    parents: Vec::new(),
                                    meta: Meta::default(),
                                },
                            )
                            .expect("failed to save group");
                    } else {
                        sender.send_message(lang.message("group.exists", &[]));
                    }

                    return Ok(1);
                }

                Err(lang.error("error.invalid_weight"))
            }
            _ => Err(lang.error("error.invalid_arguments")),
        }
    }
}
