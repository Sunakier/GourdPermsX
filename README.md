# Gourd Perms

A permissions & ranks plugin for PumpkinMC.

This plugin does not take over the vanilla permissions check system, but uses it.

Build for `wasm32-wasip3` and Pumpkin Wasm API `0.2.0`. Chat and command messages use Pumpkin’s built-in `TextComponent::from_legacy_string_with_code` for formatting codes such as `&a`. A [local adapter](src/text.rs) converts `&#RRGGBB` colors and preserves literal ampersands in text such as `AT&T`.

## AI Disclaimer

Most of this plugin was written by hand. AI assisted with the database migration system and the Wasm API 0.2 migration.

## Behavior Warning

If you notice player's permissions haven't updated after a group is deleted or a group is no longer default, this is expected.

The Pumpkin plugin API currently doesn't have a way to easily clear all existing permissions from a player to do a "refresh", so just restart the server when this happens.

## Commands
`/gp`
* `reload` - reloads language files. Requires `GourdPerms:admin`.
* `user` {user}
	* `permission`
		* `set` {node} {value} - sets a permission node on a player to `true` or `false`.
		* `unset` {node} - removes a set permission node from a player.
		* `list` - lists all set permission nodes on a player.
		* `check` {node} - checks what a player's permission node is set to.
	 * `group`
		 * `add` {group_name} - adds the player to a group.
		 * `remove` {group_name} - removes the player from a group.
		 * `list` - lists all groups the player is added to.
	* `prefix`
  	* `set` {prefix} - sets a prefix on the player. Overwrites any group prefix.
    * `unset` - removes the prefix from the player, if it exists.
	* `suffix`
  	* `set` {suffix} - sets a suffix on the player. Overwrites any group suffix.
    * `unset` - removes the suffix from the player, if it exists.
* `group`
  * `list` - lists all available groups and their weights (priority over each other).
  * `create` {group_name} {weight} - creates a new group with a specified weight.
  * `delete` {group_name} - deletes an existing group.
  * {group_name}
    * `permission`
      * `set` {node} {value} - sets a permission node on a group to `true` or `false`.
      * `unset` {node} - removes a set permission node from a group.
      * `list` - lists all set permission nodes on a group.
      * `check` {node} - checks what a group's permission node is set to.
    * `prefix`
      * `set` {prefix} - sets a prefix on the group. Priority is based on weight.
      * `unset` - removes the prefix from the group, if it exists.
    * `suffix`
      * `set` {suffix} - sets a suffix on the group. Priority is based on weight.
      * `unset` - removes the suffix from the group, if it exists.
    * `weight`
      * `set` {weight} - sets a group's weight to anything from 0-65535.
    * `default`
      * `set` {bool} - sets whether a group should be added by default to all players.

## Configuration
Configuration is done through the `config.toml` file in the `plugins/data/GourdPerms/` directory. A server restart is required for configuration changes to take place.

## Languages

GourdPerms uses Pumpkin's i18n API. Each command reply follows the sender's current client language, including when the command targets another player. Players can switch languages without reconnecting. The console uses English.

On startup, GourdPerms scans `plugins/data/GourdPerms/lang/*.json` and creates missing [English](assets/lang/en_us.json) and [Simplified Chinese](assets/lang/zh_cn.json) files. It preserves existing files.

To add a language, copy `en_us.json` into the same directory under a new locale name, translate the values and run `/gp reload`. Use `gp reload` in the console. No rebuild or restart is required. A partial translation works too. For example, `ja_jp.json` can contain just these entries.

```json
{
  "group.list": "&{primary}グループ一覧",
  "group.delete": "&{primary}グループ &{secondary}{group}&{primary} を削除しました。"
}
```

- Use a flat JSON object with string values. Keep the message keys and named placeholders such as `{group}`, `{player}`, `{node}` and `{count}`. The colors `&{brand}`, `&{primary}` and `&{secondary}` come from `config.toml`.
- Each key falls back independently. For example, `fr-CA` tries `fr_ca.json`, `fr.json`, `en_us.json` and finally bundled English. Locale names ignore case and treat hyphens and underscores alike.
- Reload picks up added, edited and removed files and keys. If a file is unreadable, contains invalid JSON or duplicate keys, conflicts with another locale name, or exceeds the limits, the previous translations stay active. The server log identifies the problem. The limits are 256 packs, 256 KiB per file and 8 MiB total.
- Reload only affects translations. Chat templates, player messages, group names, prefixes and suffixes remain under the server's control. Pumpkin registers a single English command and permission description at startup. Changes to those two descriptions require a restart.

## Permissions
* `GourdPerms:admin` - access to all `/gp` commands.
* `GourdPerms:chat_formatting` - allows the player to use chat formatting like `&a` for green color.

## Todo
- [x] Pretty, colored messages
- [x] Store data in a DB rather than `data.json`
- [x] Finish implementing default groups
- [x] Rank prefix and suffix (optional through config)
- [ ] Specific permissions for each command
- [ ] Spigot-like permission nodes with wildcards (i.e. `GourdPerms.admin` instead of `GourdPerms:admin`)
