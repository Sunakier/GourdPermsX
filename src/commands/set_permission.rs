use pumpkin_plugin_api::{
    command::{Command, CommandNode},
    command_wit::ArgumentType,
};

pub fn set_permission_command() -> Command {
    let aliases = ["set_permission".to_string(), "set_perm".to_string()];
    let description = "Sets a permission node's value on a player.";

    Command::new(&aliases, description)
        .then(&CommandNode::argument("player", ArgumentType::Players))
}
