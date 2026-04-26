# Gourd Perms
A permissions & ranks plugin for PumpkinMC.

## Commands

### Players

* `/set_permission` [player] [node] [value] - sets a permission node on a player to `true` or `false`.
* `/unset_permission` [player] [node] - removes a set permission node from a player.
* `/check_permission` [player] [node] - checks if a player's permission node is set to `true`, `false`, or not set.
* `/list_permissions` [player] - lists all set permission nodes on a player.
* `/add_to_group` [player] [group] - adds a player to a group.
* `/remove_from_group` [player] [group] - removes a player from a group.
* `/list_player_groups` [player] - lists all groups added to a player. (TODO)
### Groups

* `/create_group` [group_name] - creates a new group.
* `/delete_group` [group] - deletes an existing group.
* `/list_groups` - lists all groups and their weights.
* `/set_group_permission` [group] [node] [value] - sets a permission node on a group.
* `/unset_group_permission` [group] [node] - removes a set permission node from a group.

## Configuration
Configuration is done through the `config.json` file in the `plugins/gourd_perms` directory. A server restart is required for configuration changes to take place.
