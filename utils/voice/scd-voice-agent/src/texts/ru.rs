use super::count::{self, RU_MINUTES, RU_SECONDS};
use super::replies::{Reply, ReplyKey, Vars};

const HELP: &str =
    "включи Психосиса, пауза, дальше, громкость пятьдесят, лайк, перемешай, мои лайки, что играет";

pub fn line(key: ReplyKey, v: &Vars) -> Reply {
    use ReplyKey::*;
    match key {
        PlayArtist => Reply::of(format!("Включаю {}", v.name), v.name.clone()),
        PlayTrack => Reply::of(
            format!("Включаю {} — {}", v.artist, v.name),
            format!("{} — {}", v.artist, v.name),
        ),
        PlayAlbum => Reply::of(
            format!("Включаю альбом {}", v.name),
            format!("{} — {}", v.artist, v.name),
        ),
        PlayPlaylist => Reply::of(format!("Включаю плейлист {}", v.name), v.name.clone()),
        QueueAdd => Reply::of(
            format!("Добавлено в очередь: {}", v.name),
            format!("+ {}", v.name),
        ),
        Pause => Reply::same("Пауза"),
        Resume => Reply::same("Продолжаю"),
        Stop => Reply::same("Стоп"),
        Next => Reply::of("Следующий трек", "Дальше"),
        Previous => Reply::of("Предыдущий трек", "Назад"),
        SeekForward => Reply::of(
            format!("Вперёд на {}", count::ru(v.n, &RU_SECONDS)),
            format!("+{} с", v.n),
        ),
        SeekBackward => Reply::of(
            format!("Назад на {}", count::ru(v.n, &RU_SECONDS)),
            format!("−{} с", v.n),
        ),
        SeekTo => Reply::of(
            format!(
                "Перематываю на {}",
                count::position(v.n, count::ru, &RU_MINUTES, &RU_SECONDS)
            ),
            count::clock(v.n),
        ),
        VolumeSet => Reply::same(format!("Громкость {}", v.n)),
        VolumeUp => Reply::of(format!("Громче, {}", v.n), format!("Громкость {}", v.n)),
        VolumeDown => Reply::of(format!("Тише, {}", v.n), format!("Громкость {}", v.n)),
        Mute => Reply::same("Без звука"),
        Unmute => Reply::same("Звук включён"),
        Like => Reply::same("Лайк"),
        Unlike => Reply::same("Лайк убран"),
        ShuffleOn => Reply::of("Перемешиваю", "Перемешано"),
        ShuffleOff => Reply::same("По порядку"),
        RepeatOne => Reply::of("Повторяю этот трек", "Повтор трека"),
        RepeatAll => Reply::of("Повторяю всё", "Повтор всего"),
        RepeatOff => Reply::of("Повтор выключен", "Повтор выкл"),
        PlayLikes => Reply::of("Включаю любимое", "Мои лайки"),
        PlayWave => Reply::of("Включаю волну", "Моя волна"),
        PlaySimilar => Reply::of("Включаю похожее", "Похожее"),
        NowPlaying => Reply::of(
            format!("Сейчас играет {} — {}", v.artist, v.name),
            format!("{} — {}", v.artist, v.name),
        ),
        NothingPlaying => Reply::same("Сейчас ничего не играет"),
        RecognizeMatched => Reply::of(
            format!("Это {}, {}", v.artist, v.name),
            format!("{} - {}", v.artist, v.name),
        ),
        RecognizeNoMatch => Reply::same("Трек не распознан"),
        RecognizeUnavailable => Reply::same("Распознавание сейчас недоступно"),
        Undo => Reply::of("Возвращаю как было", "Отменено"),
        NothingToUndo => Reply::same("Отменять нечего"),
        Help => Reply::of(
            format!(
                "{}: {HELP}",
                if v.address == Some(crate::types::VoiceAddress::Informal) {
                    "Скажи"
                } else {
                    "Скажите"
                }
            ),
            "Включи…, пауза, дальше, громкость 50, лайк",
        ),
        Ask => Reply::of(
            format!("Кого включить: {} или {}?", v.first, v.second),
            format!("{} или {}?", v.first, v.second),
        ),
        AskOne => Reply::of(format!("Включить {}?", v.first), format!("{}?", v.first)),
        NotFound => Reply::of(format!("Не нашлось «{}»", v.heard), v.heard.clone()),
        Failed => Reply::same("Не получилось"),
        ChatAway => Reply::same(if v.formal() {
            "Сейчас не могу поболтать, но музыку включу — просто назовите трек или артиста"
        } else {
            "Сейчас не могу поболтать, но музыку включу — просто назови трек или артиста"
        }),
        ChatBusy => Reply::same(if v.formal() {
            "Слишком много вопросов подряд, дайте мне минутку. А музыку включу — просто назовите трек или артиста"
        } else {
            "Слишком много вопросов подряд, дай мне минутку. А музыку включу — просто назови трек или артиста"
        }),
        ChatLost => Reply::same(if v.formal() {
            "Что-то со связью, поболтать не выходит. А музыку включу — просто назовите трек или артиста"
        } else {
            "Что-то со связью, поболтать не выходит. А музыку включу — просто назови трек или артиста"
        }),
    }
}
