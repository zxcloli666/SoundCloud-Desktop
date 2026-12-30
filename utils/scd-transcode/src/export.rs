use std::path::Path;

use sc_cache::{ExportEffects, ExportFormat, ExportJob, ExportTags};

use crate::command::{quiet, run};
use crate::m4a::is_mp4_file;
use crate::temp::{nonce, sibling};

const MP3_VBR_QUALITY: &str = "0";

pub fn export_args(format: ExportFormat, with_cover: bool, copy_audio: bool) -> Vec<&'static str> {
    let mut args = vec!["-map", "0:a"];
    if with_cover {
        args.extend(["-map", "1:v", "-c:v", "copy"]);
    }
    match format {
        ExportFormat::M4a => {
            if copy_audio {
                args.extend(["-c:a", "copy"]);
            } else {
                args.extend(["-c:a", "aac", "-b:a", "256k"]);
            }
            if with_cover {
                args.extend(["-disposition:v:0", "attached_pic"]);
            }
            args.extend(["-movflags", "+faststart"]);
        }
        ExportFormat::Mp3 => {
            args.extend(["-c:a", "libmp3lame", "-q:a", MP3_VBR_QUALITY]);
            args.extend(["-id3v2_version", "3"]);
            if with_cover {
                args.extend(["-metadata:s:v", "comment=Cover (front)"]);
            }
        }
    }
    args
}

pub fn tag_args(tags: &ExportTags) -> Vec<String> {
    [
        ("title", &tags.title),
        ("artist", &tags.artist),
        ("track", &tags.track),
    ]
    .into_iter()
    .filter_map(|(key, value)| {
        let value = value.as_deref()?.trim();
        (!value.is_empty()).then(|| format!("{key}={value}"))
    })
    .flat_map(|pair| ["-metadata".to_string(), pair])
    .collect()
}

pub fn effects_filter(effects: ExportEffects) -> Option<String> {
    let fx = effects.normalized()?;
    let mut chain = Vec::new();
    let pitch_factor = if fx.pitch.abs() > 0.01 {
        let factor = 2.0_f64.powf(fx.pitch / 12.0);
        chain.push(format!("asetrate=44100*{factor:.6}"));
        chain.push("aresample=44100".to_owned());
        factor
    } else {
        1.0
    };
    let mut tempo = (fx.rate / pitch_factor).clamp(0.125, 8.0);
    while tempo > 2.0 {
        chain.push("atempo=2.0".to_owned());
        tempo /= 2.0;
    }
    while tempo < 0.5 {
        chain.push("atempo=0.5".to_owned());
        tempo /= 0.5;
    }
    if (tempo - 1.0).abs() > 0.001 {
        chain.push(format!("atempo={tempo:.6}"));
    }
    (!chain.is_empty()).then(|| chain.join(","))
}

pub async fn export(ffmpeg: &Path, job: ExportJob) -> Result<(), String> {
    let tmp = sibling(&job.dest, job.format.extension());
    let cover = write_cover(&job).await;
    let audio_filter = job.effects.and_then(effects_filter);
    let copy_audio =
        audio_filter.is_none() && job.format == ExportFormat::M4a && is_mp4_file(&job.audio).await;

    let mut cmd = quiet(ffmpeg);
    cmd.arg("-i").arg(&job.audio);
    if let Some(cover) = &cover {
        cmd.arg("-i").arg(cover);
    }
    if let Some(filter) = &audio_filter {
        cmd.arg("-af").arg(filter);
    }
    cmd.args(export_args(job.format, cover.is_some(), copy_audio))
        .args(tag_args(&job.tags))
        .arg(&tmp);

    let result = run(cmd, "export").await;
    if let Some(cover) = cover {
        tokio::fs::remove_file(cover).await.ok();
    }
    if let Err(error) = result {
        tokio::fs::remove_file(&tmp).await.ok();
        return Err(error);
    }
    commit(&tmp, &job.dest).await
}

async fn write_cover(job: &ExportJob) -> Option<std::path::PathBuf> {
    let bytes = job.cover.as_deref().filter(|bytes| !bytes.is_empty())?;
    let dir = job.dest.parent().unwrap_or(Path::new("."));
    let path = dir.join(format!("export.{}.cover", nonce()));
    match tokio::fs::write(&path, bytes).await {
        Ok(()) => Some(path),
        Err(error) => {
            tracing::warn!("cover temp write failed, exporting without cover: {error}");
            tokio::fs::remove_file(&path).await.ok();
            None
        }
    }
}

async fn commit(tmp: &Path, dest: &Path) -> Result<(), String> {
    let renamed = tokio::fs::rename(tmp, dest).await;
    let Err(rename_error) = renamed else {
        return Ok(());
    };
    let copied = tokio::fs::copy(tmp, dest).await;
    tokio::fs::remove_file(tmp).await.ok();
    copied
        .map(|_| ())
        .map_err(|copy_error| format!("commit export: {rename_error}; {copy_error}"))
}

#[cfg(test)]
mod tests {
    use sc_cache::{ExportEffects, ExportFormat, ExportTags};

    use super::{effects_filter, export_args, tag_args};

    #[test]
    fn effects_filter_handles_neutral_speed_and_pitch() {
        assert_eq!(effects_filter(ExportEffects::default()), None);
        let fast = effects_filter(ExportEffects {
            rate: 1.25,
            pitch: 0.0,
        })
        .unwrap();
        assert_eq!(fast, "atempo=1.250000");
        let pitched = effects_filter(ExportEffects {
            rate: 0.85,
            pitch: -3.0,
        })
        .unwrap();
        assert!(pitched.contains("asetrate=44100*"));
        assert!(pitched.contains("aresample=44100"));
        assert!(pitched.contains("atempo="));
    }

    #[test]
    fn mp3_export_reencodes_and_m4a_copies() {
        let mp3 = export_args(ExportFormat::Mp3, true, true);
        assert!(mp3.windows(2).any(|w| w == ["-c:a", "libmp3lame"]));
        assert!(!mp3.contains(&"attached_pic"));
        let m4a = export_args(ExportFormat::M4a, false, true);
        assert!(m4a.windows(2).any(|w| w == ["-c:a", "copy"]));
        assert!(!m4a.contains(&"1:v"));
    }

    #[test]
    fn m4a_export_of_foreign_audio_encodes_aac() {
        let m4a = export_args(ExportFormat::M4a, true, false);
        assert!(m4a.windows(2).any(|w| w == ["-c:a", "aac"]));
        assert!(m4a.contains(&"attached_pic"));
    }

    #[test]
    fn blank_tags_are_left_out() {
        let tags = ExportTags {
            title: Some("  Night Drive ".into()),
            artist: Some("   ".into()),
            track: Some("3/12".into()),
        };
        assert_eq!(
            tag_args(&tags),
            vec!["-metadata", "title=Night Drive", "-metadata", "track=3/12"]
        );
        assert!(tag_args(&ExportTags::default()).is_empty());
    }
}
