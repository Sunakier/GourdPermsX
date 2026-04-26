use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, StringType},
    commands::CommandHandler,
    server::Server,
    text::TextComponent,
};

// /gp user permission check
pub fn check_cmd() -> CommandNode {
    let check_cmd = CommandNode::literal("check");

    let arg1 = CommandNode::argument("node", &ArgumentType::String(StringType::Quotable))
        .execute(CheckPermissionCommandHandler);

    check_cmd.then(arg1);

    check_cmd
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
