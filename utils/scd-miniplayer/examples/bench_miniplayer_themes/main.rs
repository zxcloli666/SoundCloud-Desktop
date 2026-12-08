mod cases;
#[allow(dead_code)]
#[path = "../../src/bin/scd-miniplayer-preview/fixture.rs"]
mod fixture;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use scd_miniplayer::{
    MiniPlayerBuildOptions, build_miniplayer_scene, quantize_anim_elapsed, register_theme_assets,
    resolve_theme_palette,
};
use scd_native_ui::{FontLoader, ThemeMode, ThemeTokens, register_icons};
use scd_paint::{InteractionState, Renderer};

use crate::cases::{BenchCase, all_cases, load_case_theme};
use crate::fixture::{COVER_MAIN_SVG, COVER_UPNEXT_SVG, load_dist_fonts, preview_model};

const SIM_SECS: u64 = 20;
const CLOCK_STEP: Duration = Duration::from_millis(250);
const SCALE: f32 = 2.0;

fn pct(values: &[f64], p: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let idx = (((p / 100.0) * sorted.len() as f64).ceil() as usize)
        .saturating_sub(1)
        .min(sorted.len() - 1);
    sorted[idx]
}

fn run_case(themes_dir: &Path, fonts_dir: &Path, c: &BenchCase) {
    let (meta, loaded) = load_case_theme(themes_dir, c.theme_id, c.strip_decor_anims);
    let mut model = preview_model(&meta, c.mode, c.game_look);
    model.perf_mode = c.perf_mode;
    if let Some(tr) = model.track.as_mut() {
        tr.playing = c.playing;
    }

    let mut renderer = Renderer::new();
    register_icons(renderer.cache());
    renderer
        .cache()
        .insert_svg("cover-main", COVER_MAIN_SVG)
        .expect("cover-main");
    renderer
        .cache()
        .insert_svg("cover-upnext", COVER_UPNEXT_SVG)
        .expect("cover-upnext");
    let prefix = c.theme_id.map(|id| format!("bench:{id}:"));
    if let (Some(l), Some(p)) = (loaded.as_ref(), prefix.as_deref()) {
        register_theme_assets(renderer.cache(), l, p);
    }

    let fdir = fonts_dir.to_path_buf();
    let mut loader = FontLoader::new(Some(Arc::new(move |p| load_dist_fonts(&fdir, p))));
    let family = loader.sync_from_theme(renderer.fonts(), &model.font, &[], None);
    let tokens = ThemeTokens::from_look(&model.look, &model.font, family, ThemeMode::Translucent);
    let idle = InteractionState::default();
    let opts = MiniPlayerBuildOptions {
        scale: SCALE,
        cover_key: Some("cover-main"),
        cover_is_svg: true,
        upnext_cover_key: Some("cover-upnext"),
        upnext_cover_is_svg: true,
        theme: loaded.as_ref(),
        asset_prefix: prefix.as_deref(),
        ..MiniPlayerBuildOptions::default()
    };

    let (mut scene, _) = build_miniplayer_scene(&model, &tokens, &opts);
    let pal = resolve_theme_palette(&tokens, &model, loaded.as_ref().map(|l| &l.theme));
    let (cw, ch) = (scene.size.width, scene.size.height);
    let canvas_area = f64::from((cw * ch).max(1.0));
    renderer
        .render(&scene, &pal, Duration::ZERO, &idle)
        .expect("initial render");

    let sim_end = Duration::from_secs(SIM_SECS);
    let mut now = Duration::ZERO;
    let mut next_clock = c.playing.then_some(CLOCK_STEP);
    let mut damage_pcts = Vec::new();
    let mut paint_ms = Vec::new();
    let mut total_paint_ms = 0.0f64;

    while now < sim_end {
        let q_now = if model.animations_allowed() {
            quantize_anim_elapsed(now)
        } else {
            Duration::ZERO
        };
        let next_anim = if model.animations_allowed() {
            scene.next_deadline(q_now)
        } else {
            None
        };
        let next_t = match (next_anim, next_clock) {
            (Some(a), Some(k)) => a.min(k),
            (Some(a), None) => a,
            (None, Some(k)) => k,
            (None, None) => break,
        };
        if next_t > sim_end {
            break;
        }
        now = next_t;
        if let Some(k) = next_clock
            && now >= k
        {
            if let Some(tr) = model.track.as_mut() {
                tr.position_sec += CLOCK_STEP.as_secs_f64();
                if tr.position_sec >= tr.duration_sec {
                    tr.position_sec = 0.0;
                }
            }
            next_clock = Some(k + CLOCK_STEP);
        }

        let t0 = Instant::now();
        let (next_scene, _) = build_miniplayer_scene(&model, &tokens, &opts);
        let next_pal = resolve_theme_palette(&tokens, &model, loaded.as_ref().map(|l| &l.theme));
        let elapsed = if model.animations_allowed() {
            quantize_anim_elapsed(now)
        } else {
            Duration::ZERO
        };
        let report = renderer
            .render(&next_scene, &next_pal, elapsed, &idle)
            .expect("render");
        let dt_ms = t0.elapsed().as_secs_f64() * 1000.0;
        scene = next_scene;

        if report.changed {
            total_paint_ms += dt_ms;
            paint_ms.push(dt_ms);
            let dmg_pct = match report.damage {
                Some(r) => (f64::from(r.width * r.height) / canvas_area) * 100.0,
                None => 100.0,
            };
            damage_pcts.push(dmg_pct);
        }
    }

    println!(
        "| {} | {}x{} | {:.2} | {:.2} | {:.2} | {:.3} | {:.3} | {:.2} |",
        c.name,
        cw as u32,
        ch as u32,
        paint_ms.len() as f64 / SIM_SECS as f64,
        pct(&damage_pcts, 50.0),
        pct(&damage_pcts, 95.0),
        pct(&paint_ms, 50.0),
        pct(&paint_ms, 95.0),
        total_paint_ms / SIM_SECS as f64,
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let themes_dir = args
        .first()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("themes"));
    let fonts_dir = args
        .get(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("ui/dist/assets"));

    println!(
        "| case | canvas | renders/s | dmg p50 % | dmg p95 % | paint p50 ms | paint p95 ms | CPU ms/s |"
    );
    println!("| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |");
    for item in &all_cases() {
        run_case(&themes_dir, &fonts_dir, item);
    }
}
