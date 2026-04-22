use pumpkin_plugin_api::{
    command::{Command, CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, StringType},
    commands::CommandHandler,
    server::Server,
    text::TextComponent,
};

pub fn set_permission_command() -> Command {
    let aliases = ["set_permission".to_string(), "set_perm".to_string()];
    let description = "Sets a permission node's value on a player.";

    let command = Command::new(&aliases, description);

    let arg1 = CommandNode::argument("player", &ArgumentType::Players)
        .execute(SetPermissionCommandHandler);
    let arg2 = CommandNode::argument("node", &ArgumentType::String(StringType::Quotable))
        .execute(SetPermissionCommandHandler);
    let arg3 =
        CommandNode::argument("value", &ArgumentType::Bool).execute(SetPermissionCommandHandler);

    arg2.then(arg3);
    arg1.then(arg2);
    command.then(arg1);

    command
}

pub struct SetPermissionCommandHandler;

impl CommandHandler for SetPermissionCommandHandler {
    fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let players = args.get_value("player");
        let node = args.get_value("node");
        let value = args.get_value("value");

        match (players, node, value) {
            (Arg::Players(players), Arg::Simple(node), Arg::Bool(value)) => {
                players[0].set_permission(&node, value);
                sender.send_message(TextComponent::text(&format!(
                    "Set permission \"{}\" on player \"{}\" to {}.",
                    node,
                    players[0].get_name(),
                    value
                )));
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
