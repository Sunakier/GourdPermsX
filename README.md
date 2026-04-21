# Gourd RTP
An RTP (wilderness) plugin for PumpkinMC.

## Commands
* `/rtp` or `/wild` - teleports you to a random safe location.

## Configuration
Configuration is done through the `config.json` file in the `plugins/gourd_rtp` directory. A server restart is not needed after config changes.

Available fields:
* `teleport_delay` - the delay it takes to teleport; set to 0 to disable.
* `min_tp_height` - the minimum y-level a teleport location can be at.
* `max_tp_height` - the maximum y-level a teleport location can be at.
* `min_coords` - the minimum x and z coordinates that can be teleported to.
* `max_coords` - the maximum x and z coordinates that can be teleported to.
