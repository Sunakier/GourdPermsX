use pumpkin_plugin_api::{
    command::{Command, CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, StringType},
    commands::CommandHandler,
    server::Server,
    text::TextComponent,
};

pub fn check_permission_command() -> Command {
    let aliases = ["check_permission".to_string(), "check_perm".to_string()];
    let description = "Check the value of a player's permission node.";

    let command = Command::new(&aliases, description);

    let arg1 = CommandNode::argument("players", &ArgumentType::Players)
        .execute(CheckPermissionCommandHandler);
    let arg2 = CommandNode::argument("node", &ArgumentType::String(StringType::Quotable))
        .execute(CheckPermissionCommandHandler);

    arg1.then(arg2);
    command.then(arg1);

    command
}

pub struct CheckPermissionCommandHandler;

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
                for player in players {
                    let result = match player.has_permission_set(&node) {
                        Some(true) => "set to true",
                        Some(false) => "set to false",
                        None => "not set",
                    };

                    sender.send_message(TextComponent::text(&format!(
                        "Permission \"{}\" on player \"{}\" is {}.",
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
