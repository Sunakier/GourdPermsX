use pumpkin_plugin_api::{
    command::{Command, CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, StringType},
    commands::CommandHandler,
    server::Server,
    text::TextComponent,
};

pub fn unset_permission_command() -> Command {
    let aliases = ["unset_permission".to_string(), "unset_perm".to_string()];
    let description = "Removes a set permission node from a player.";

    let command = Command::new(&aliases, description);

    let arg1 = CommandNode::argument("player", &ArgumentType::Players)
        .execute(UnsetPermissionCommandHandler);
    let arg2 = CommandNode::argument("node", &ArgumentType::String(StringType::Quotable))
        .execute(UnsetPermissionCommandHandler);

    arg1.then(arg2);
    command.then(arg1);

    command
}

pub struct UnsetPermissionCommandHandler;

impl CommandHandler for UnsetPermissionCommandHandler {
    fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let players = args.get_value("player");
        let node = args.get_value("node");

        match (players, node) {
            (Arg::Players(players), Arg::Simple(node)) => {
                players[0].unset_permission(&node);
                sender.send_message(TextComponent::text(&format!(
                    "Unset permission \"{}\" on player \"{}\".",
                    node,
                    players[0].get_name(),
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
