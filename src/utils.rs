use pumpkin_plugin_api::player::Uuid as PlayerUuid;
use uuid::Uuid;

pub fn puuid_to_string(player_uuid: PlayerUuid) -> String {
    Uuid::from_u64_pair(player_uuid.high, player_uuid.low).to_string()
}
