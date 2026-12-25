use super::count::{self, EN_MINUTES, EN_SECONDS};
use super::replies::{Reply, ReplyKey, Vars};

pub fn line(key: ReplyKey, v: &Vars) -> Reply {
    use ReplyKey::*;
    match key {
        PlayArtist => Reply::of(format!("Playing {}", v.name), v.name.clone()),
        PlayTrack => Reply::of(
            format!("Playing {} by {}", v.name, v.artist),
            format!("{} — {}", v.artist, v.name),
        ),
        PlayAlbum => Reply::of(
            format!("Playing the album {}", v.name),
            format!("{} — {}", v.artist, v.name),
        ),
        PlayPlaylist => Reply::of(format!("Playing the playlist {}", v.name), v.name.clone()),
        QueueAdd => Reply::of(
            format!("Added {} to the queue", v.name),
            format!("+ {}", v.name),
        ),
        Pause => Reply::same("Paused"),
        Resume => Reply::same("Resuming"),
        Stop => Reply::same("Stopped"),
        Next => Reply::of("Next track", "Next"),
        Previous => Reply::of("Previous track", "Back"),
        SeekForward => Reply::of(
            format!("Forward {}", count::en(v.n, &EN_SECONDS)),
            format!("+{} s", v.n),
        ),
        SeekBackward => Reply::of(
            format!("Back {}", count::en(v.n, &EN_SECONDS)),
            format!("−{} s", v.n),
        ),
        SeekTo => Reply::of(
            format!(
                "Jumping to {}",
                count::position(v.n, count::en, &EN_MINUTES, &EN_SECONDS)
            ),
            count::clock(v.n),
        ),
        VolumeSet => Reply::same(format!("Volume {}", v.n)),
        VolumeUp => Reply::of(format!("Louder, {}", v.n), format!("Volume {}", v.n)),
        VolumeDown => Reply::of(format!("Quieter, {}", v.n), format!("Volume {}", v.n)),
        Mute => Reply::same("Muted"),
        Unmute => Reply::same("Sound on"),
        Like => Reply::same("Liked"),
        Unlike => Reply::same("Like removed"),
        ShuffleOn => Reply::same("Shuffled"),
        ShuffleOff => Reply::same("In order"),
        RepeatOne => Reply::of("Repeating this track", "Repeat one"),
        RepeatAll => Reply::of("Repeating all", "Repeat all"),
        RepeatOff => Reply::same("Repeat off"),
        PlayLikes => Reply::of("Playing your likes", "My likes"),
        PlayWave => Reply::of("Starting your wave", "My wave"),
        PlaySimilar => Reply::of("Playing something similar", "Similar"),
        NowPlaying => Reply::of(
            format!("This is {} by {}", v.name, v.artist),
            format!("{} — {}", v.artist, v.name),
        ),
        NothingPlaying => Reply::same("Nothing is playing"),
        RecognizeMatched => Reply::of(
            format!("That's {} by {}", v.name, v.artist),
            format!("{} - {}", v.artist, v.name),
        ),
        RecognizeNoMatch => Reply::same("Couldn't recognize the track"),
        RecognizeUnavailable => Reply::same("Track recognition is unavailable right now"),
        Undo => Reply::of("Back as it was", "Undone"),
        NothingToUndo => Reply::same("Nothing to undo"),
        Help => Reply::of(
            "Say: play Billie Eilish, pause, next, volume fifty, like, shuffle, my likes, what's playing",
            "Play…, pause, next, volume 50, like",
        ),
        Ask => Reply::of(
            format!("{} or {}?", v.first, v.second),
            format!("{} or {}?", v.first, v.second),
        ),
        AskOne => Reply::of(format!("Play {}?", v.first), format!("{}?", v.first)),
        NotFound => Reply::of(format!("I couldn't find \"{}\"", v.heard), v.heard.clone()),
        Failed => Reply::same("Couldn't do that"),
        ChatAway => Reply::same(
            "I can't chat right now, but I can still put music on. Just tell me what to play",
        ),
        ChatBusy => Reply::same(
            "That's a lot of questions in a row, give me a minute. I can still put music on, just tell me what to play",
        ),
        ChatLost => Reply::same(
            "Something's off with the connection, so I can't chat. I can still put music on, just tell me what to play",
        ),
    }
}
