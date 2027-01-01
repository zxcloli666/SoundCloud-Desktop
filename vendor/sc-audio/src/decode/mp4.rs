use std::time::Duration;

fn be(bytes: &[u8], at: usize, len: usize) -> Option<u64> {
    let field = bytes.get(at..at.checked_add(len)?)?;
    Some(
        field
            .iter()
            .fold(0, |value, &byte| value << 8 | byte as u64),
    )
}

fn boxes(mut bytes: &[u8]) -> impl Iterator<Item = ([u8; 4], &[u8])> {
    std::iter::from_fn(move || {
        let size = be(bytes, 0, 4)? as usize;
        let kind: [u8; 4] = bytes.get(4..8)?.try_into().ok()?;
        let (header, size) = match size {
            0 => (8, bytes.len()),
            1 => (16, be(bytes, 8, 8)? as usize),
            size => (8, size),
        };
        let body = bytes.get(header..size)?;
        bytes = &bytes[size..];
        Some((kind, body))
    })
}

fn child<'a>(bytes: &'a [u8], kind: &[u8; 4]) -> Option<&'a [u8]> {
    boxes(bytes)
        .find(|(found, _)| found == kind)
        .map(|(_, body)| body)
}

fn timescale_and_duration(body: &[u8]) -> Option<(u64, u64)> {
    match body.first()? {
        0 => Some((be(body, 12, 4)?, be(body, 16, 4)?)),
        _ => Some((be(body, 20, 4)?, be(body, 24, 8)?)),
    }
}

fn seconds(ticks: u64, timescale: u64) -> Option<Duration> {
    (timescale > 0 && ticks > 0).then(|| Duration::from_secs_f64(ticks as f64 / timescale as f64))
}

fn sidx_seconds(body: &[u8]) -> Option<f64> {
    let timescale = be(body, 8, 4)?;
    let count_at = match body.first()? {
        0 => 22,
        _ => 30,
    };
    let count = be(body, count_at, 2)? as usize;
    let ticks = (0..count)
        .map(|index| be(body, count_at + 2 + index * 12 + 4, 4))
        .sum::<Option<u64>>()?;
    (timescale > 0).then(|| ticks as f64 / timescale as f64)
}

fn fragment_ticks(moof: &[u8], default_duration: u64) -> Option<u64> {
    let mut total = 0;
    for (kind, traf) in boxes(moof) {
        if &kind != b"traf" {
            continue;
        }
        let tfhd = child(traf, b"tfhd")?;
        let flags = be(tfhd, 0, 4)? as u32 & 0xFF_FFFF;
        let mut at = 8;
        if flags & 0x1 != 0 {
            at += 8;
        }
        if flags & 0x2 != 0 {
            at += 4;
        }
        let track_default = match flags & 0x8 != 0 {
            true => be(tfhd, at, 4)?,
            false => default_duration,
        };
        for (kind, trun) in boxes(traf) {
            if &kind == b"trun" {
                total += run_ticks(trun, track_default)?;
            }
        }
    }
    Some(total)
}

fn run_ticks(trun: &[u8], default_duration: u64) -> Option<u64> {
    let flags = be(trun, 0, 4)? as u32 & 0xFF_FFFF;
    let count = be(trun, 4, 4)?;
    if flags & 0x100 == 0 {
        return Some(count * default_duration);
    }
    let mut at = 8;
    if flags & 0x1 != 0 {
        at += 4;
    }
    if flags & 0x4 != 0 {
        at += 4;
    }
    let stride = 4 + [0x200, 0x400, 0x800]
        .iter()
        .filter(|bit| flags & **bit != 0)
        .count()
        * 4;
    (0..count as usize)
        .map(|index| be(trun, at + index * stride, 4))
        .sum()
}

pub fn fragmented_duration(bytes: &[u8]) -> Option<Duration> {
    let moov = boxes(bytes).find(|(kind, _)| kind == b"moov")?.1;
    let mvex = child(moov, b"mvex")?;
    let (movie_scale, _) = timescale_and_duration(child(moov, b"mvhd")?)?;
    if let Some(mehd) = child(mvex, b"mehd") {
        let ticks = match mehd.first()? {
            0 => be(mehd, 4, 4)?,
            _ => be(mehd, 4, 8)?,
        };
        if let Some(duration) = seconds(ticks, movie_scale) {
            return Some(duration);
        }
    }
    let sidx: f64 = boxes(bytes)
        .filter(|(kind, _)| kind == b"sidx")
        .filter_map(|(_, body)| sidx_seconds(body))
        .sum();
    if sidx > 0.0 {
        return Some(Duration::from_secs_f64(sidx));
    }
    let trak = child(moov, b"trak")?;
    let mdhd = child(child(trak, b"mdia")?, b"mdhd")?;
    let (media_scale, _) = timescale_and_duration(mdhd)?;
    let default_duration = child(mvex, b"trex")
        .and_then(|trex| be(trex, 12, 4))
        .unwrap_or(0);
    let ticks = boxes(bytes)
        .filter(|(kind, _)| kind == b"moof")
        .map(|(_, moof)| fragment_ticks(moof, default_duration))
        .sum::<Option<u64>>()?;
    seconds(ticks, media_scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAGMENTED: &[u8] = include_bytes!("fixtures/fragmented.m4a");

    #[test]
    fn fragment_sum_gives_the_length() {
        let seconds = fragmented_duration(FRAGMENTED).unwrap().as_secs_f64();
        assert!((seconds - 3.0).abs() < 0.1, "{seconds}");
    }

    #[test]
    fn plain_containers_have_no_fragment_duration() {
        assert!(fragmented_duration(b"\x00\x00\x00\x08free").is_none());
        assert!(fragmented_duration(&[]).is_none());
    }
}
