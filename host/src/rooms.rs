use sc_app::{Builder, Change};
use sc_rooms::{RoomState, Rooms, STATE_KEY};
use scd_discord::{DiscordHandle, Party};
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;

pub fn follow(app: &Builder, rooms: Rooms, discord: DiscordHandle) -> AbortHandle {
    discord.set_party(party_of(&rooms.state()));
    let mut bus = app.store().bus().subscribe();
    app.runtime()
        .spawn(async move {
            loop {
                match bus.recv().await {
                    Ok(Change::Slice(changed)) if &*changed.key == STATE_KEY => {
                        discord.set_party(party_of(&rooms.state()));
                    }
                    Err(RecvError::Lagged(_)) => discord.set_party(party_of(&rooms.state())),
                    Ok(_) => {}
                    Err(RecvError::Closed) => return,
                }
            }
        })
        .abort_handle()
}

fn party_of(state: &RoomState) -> Option<Party> {
    let host_id = state.host_id.as_deref().filter(|id| !id.is_empty())?;
    let created_at = state.created_at?;
    let max = state.perks.capacity.clamp(1, i32::MAX as usize) as i32;
    let size = state.online_count.clamp(1, i32::MAX as usize) as i32;
    Some(Party {
        id: format!("together-{host_id}-{created_at}"),
        size,
        max,
    })
}
