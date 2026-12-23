# GourdPermsX

A permissions & ranks plugin for PumpkinMC.

This plugin does not take over the vanilla permissions check system, but uses it.

Build for `wasm32-wasip3` and Pumpkin plugin API `0.3.0`. Chat and command messages use Pumpkin’s built-in `TextComponent::from_legacy_string_with_code` for formatting codes such as `&a`. A [local adapter](src/text.rs) converts `&#RRGGBB` colors and preserves literal ampersands in text such as `AT&T`.

## Renamed plugin

This release changes the plugin identity from `GourdPerms` to `GourdPermsX`. Remove the old `GourdPerms.wasm` before installing `GourdPermsX.wasm`. The WASM sandbox only exposes the new plugin data directory, so copy the old data on the server while Pumpkin is stopped.

```powershell
if (Test-Path .\plugins\data\GourdPermsX) { throw "Back up and handle the existing GourdPermsX directory first." }
Copy-Item .\plugins\data\GourdPerms .\plugins\data\GourdPermsX -Recurse
```

Keep a backup of the old directory. If `plugins/data/GourdPermsX/` already has files, merge or replace it deliberately before startup. The plugin will never overwrite an existing new directory.

The command permission namespace and IPC target also use `GourdPermsX`. Update integrations from `GourdPerms:*` to `GourdPermsX:*` and send IPC messages to `GourdPermsX`. Command checks and chat formatting still accept the old permission nodes during migration.

## AI Disclaimer

GourdPermsX is an independent continuation of GourdPerms. This branch contains LLM-assisted changes to the database migration system, Pumpkin plugin API migration, and permission features.

The original GourdPerms project was published by stormyyy at [codeberg.org/stormyyy/gourd-perms](https://codeberg.org/stormyyy/gourd-perms). GourdPermsX is maintained separately and does not use the original author's Pumpkin Market listing.

## Live permission refresh

GourdPermsX replaces the nodes it previously mirrored into Pumpkin whenever a player joins or a permission, group,
inheritance, default-group, or metadata change occurs. Connected players receive a command-tree refresh without a
restart. Nodes written by another plugin instance and never recorded by GourdPermsX remain outside this cleanup boundary.

## Commands
`/GourdPermsX` with `/gp` as an alias
* `reload` - reloads language files. Requires `GourdPermsX:admin`.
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
    * `parent`
      * `add` {parent} - adds an inherited parent group.
      * `remove` {parent} - removes an inherited parent group.
      * `list` - lists inherited parent groups.
* `track`
  * `create` {track} - creates a promotion track.
  * `append` {track} {group} - appends a group to a track.
  * `remove` {track} {group} - removes a group from a track.
  * `list` - lists tracks.
* `user offline` {name}
  * `group add/remove/primary/list` - modifies a user without requiring an online player.
  * `permission set/set-temp/set-context/set-wildcard/unset/check/list` - manages offline permissions.
  * `track promote/demote` - moves an offline user on a track.

Permission assignment additions are also available on group and online-user paths.

* `set-temp` stores an expiry in seconds.
* `set-context` accepts a comma-separated context such as `world=world`.
* `set-wildcard` accepts a prefix and stores the corresponding `.*` node.
* `set-raw` and `set-context-raw` accept nodes containing characters that Minecraft's built-in argument parser treats as special.

## Configuration
Configuration is done through the `config.toml` file in the `plugins/data/GourdPermsX/` directory. A server restart is required for configuration changes to take place.

## Languages

GourdPermsX uses Pumpkin's i18n API. Each command reply follows the sender's current client language, including when the command targets another player. Players can switch languages without reconnecting. The console uses English.

On startup, GourdPermsX scans `plugins/data/GourdPermsX/lang/*.json` and creates missing [English](assets/lang/en_us.json) and [Simplified Chinese](assets/lang/zh_cn.json) files. It preserves existing files.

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
* `GourdPermsX:admin` - access to all `/GourdPermsX` and `/gp` commands.
* `GourdPermsX:chat_formatting` - allows the player to use chat formatting like `&a` for green color.
* `GourdPermsX:command.group` - group and inheritance commands.
* `GourdPermsX:command.user.group` - online user group commands.
* `GourdPermsX:command.user.permission` - online and offline permission commands.
* `GourdPermsX:command.user.meta` - prefix and suffix commands.
* `GourdPermsX:command.track` - track commands.
* `GourdPermsX:command.reload` - language reload.

Other Pumpkin WASM plugins can call GourdPermsX through IPC using JSON operations `check`, `get-user`,
`list-effective-permissions`, `set-user-permission`, and `set-group-permission`.

## Todo
- [x] Pretty, colored messages
- [x] Store data in a DB rather than `data.json`
- [x] Finish implementing default groups
- [x] Rank prefix and suffix (optional through config)
- [x] Specific permissions for command categories
- [x] Wildcards, inheritance, contexts, and temporary nodes
- [x] Offline users, primary groups, and tracks
- [x] Versioned WASM IPC permission API
