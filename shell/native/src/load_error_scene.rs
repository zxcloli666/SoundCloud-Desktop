use sc_i18n::Lang;
use scd_native_ui::UiIcon;
use scd_native_ui::dialog::theme::{
    BAD, DIVIDER, LNX_SHELL_BOT, LNX_SHELL_TOP, MODAL_SHEEN, TEXT_BODY_SOFT, TEXT_BRIGHT,
    TEXT_MUTED_SOFT, TEXT_SUBTLE_SOFT, VISUAL_BG, VISUAL_BORDER, estimate_sans_width,
};
use scd_native_ui::dialog::{
    ButtonTone, DialogButtonSpec, push_button, push_close_button, push_shell_backdrop,
    push_window_rim, svg_icon, text_line, text_mono, text_sans_multi,
};
use scd_paint::{
    Border, Color, CornerRadii, FontFamily, FontWeight, Layer, LayerKind, LayerStyle, Paint, Rect,
    Scene, Shadow, TextAlign,
};

pub const BTN_RETRY: &str = "err-retry";
pub const BTN_SAFE_RENDER: &str = "err-safe-render";
pub const BTN_OPEN_LOGS: &str = "err-open-logs";
pub const BTN_CLOSE: &str = "err-close";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadErrorKind {
    NetworkBlocked {
        detail: Option<String>,
    },
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    ProcessCrashed {
        detail: Option<String>,
    },
    PaintTimedOut,
    CreateFailed {
        detail: String,
    },
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LoadDiagnosis {
    pub dpi_tool: Option<String>,
    pub loopback_ok: Option<bool>,
    pub proxy_env: bool,
    pub port: u16,
}

#[derive(Debug, Clone)]
pub struct LoadErrorView {
    pub lang: Lang,
    pub kind: LoadErrorKind,
    pub diagnosis: LoadDiagnosis,
    pub bg: (u8, u8, u8, u8),
    pub can_safe_render: bool,
    pub font: FontFamily,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadErrorCopy {
    pub title: &'static str,
    pub summary: String,
    pub hint: String,
    pub detail: String,
    pub retry_label: &'static str,
    pub safe_render_label: &'static str,
    pub open_logs_label: &'static str,
    pub close_label: &'static str,
    pub is_network: bool,
}

pub fn build_copy(view: &LoadErrorView) -> LoadErrorCopy {
    let ru = is_russian(view.lang);
    let dpi = view.diagnosis.dpi_tool.as_deref();
    let loopback_blocked = view.diagnosis.loopback_ok == Some(false);

    let (summary, hint, is_network) = match &view.kind {
        LoadErrorKind::ProcessCrashed { .. } => {
            if ru {
                (
                    "Движок окна остановился во время запуска. Обычно это связано с видеодрайвером или режимом рендера.".to_owned(),
                    "Нажмите «Повторить» или перезапустите приложение в безопасном режиме без GPU-ускорения.".to_owned(),
                    false,
                )
            } else {
                (
                    "The window engine stopped while starting up. This is usually caused by the graphics driver or render mode.".to_owned(),
                    "Click Retry, or relaunch the app in safe render mode without GPU acceleration.".to_owned(),
                    false,
                )
            }
        }
        LoadErrorKind::CreateFailed { .. } => {
            if ru {
                (
                    "Не удалось инициализировать встроенное окно приложения.".to_owned(),
                    "Попробуйте «Повторить» или откройте папку с логами, чтобы посмотреть подробности ошибки.".to_owned(),
                    false,
                )
            } else {
                (
                    "Could not initialize the embedded application window.".to_owned(),
                    "Click Retry, or open the logs folder to inspect the error details.".to_owned(),
                    false,
                )
            }
        }
        LoadErrorKind::PaintTimedOut => {
            if ru {
                (
                    "Локальная страница открылась, но интерфейс так и не отрисовался. Иногда этому мешает GPU-рендер или повреждённый кэш.".to_owned(),
                    "Нажмите «Повторить» или попробуйте безопасный режим. Подробности сохранены в desktop.log.".to_owned(),
                    false,
                )
            } else {
                (
                    "The local page opened, but the interface never finished drawing. A graphics driver issue or stale cache can cause this.".to_owned(),
                    "Click Retry or try safe render mode. Details were saved to desktop.log.".to_owned(),
                    false,
                )
            }
        }
        LoadErrorKind::NetworkBlocked { .. } => {
            if let Some(tool) = dpi {
                if ru {
                    (
                        format!(
                            "Похоже, {tool} или сетевой фильтр перехватывает локальный адрес 127.0.0.1, по которому приложение открывает интерфейс."
                        ),
                        "В настройках zapret выберите конкретный сетевой интерфейс вместо any (или добавьте 127.0.0.0/8 в исключения) и нажмите «Повторить».".to_owned(),
                        true,
                    )
                } else {
                    (
                        format!(
                            "It looks like {tool} or a network filter is intercepting the local 127.0.0.1 address used to load the interface."
                        ),
                        "In zapret settings, pick your network interface instead of any (or exclude 127.0.0.0/8), then click Retry.".to_owned(),
                        true,
                    )
                }
            } else if loopback_blocked || view.diagnosis.proxy_env {
                if ru {
                    (
                        "Окно не смогло подключиться к локальному серверу приложения (127.0.0.1). Часто этому мешают zapret, файрвол, антивирус или системный прокси.".to_owned(),
                        "Проверьте исключения для 127.0.0.1 в сетевых фильтрах и прокси, затем нажмите «Повторить».".to_owned(),
                        true,
                    )
                } else {
                    (
                        "The window could not connect to the local app server (127.0.0.1). This is often blocked by zapret, a firewall, antivirus, or a system proxy.".to_owned(),
                        "Check your 127.0.0.1 exclusions in network filters and proxy settings, then click Retry.".to_owned(),
                        true,
                    )
                }
            } else if ru {
                (
                    "Окно не дождалось загрузки интерфейса с локального адреса 127.0.0.1. Этому могут мешать zapret (nfqws), файрвол, прокси или видеодрайвер.".to_owned(),
                    "Проверьте, не перехватывает ли сетевой фильтр 127.0.0.1, нажмите «Повторить» или откройте логи.".to_owned(),
                    true,
                )
            } else {
                (
                    "The window timed out loading the interface from 127.0.0.1. A DPI tool (zapret/nfqws), firewall, proxy, or graphics driver may be blocking it.".to_owned(),
                    "Make sure 127.0.0.1 is not intercepted, then click Retry or open the logs folder.".to_owned(),
                    true,
                )
            }
        }
    };

    LoadErrorCopy {
        title: if ru {
            "Не удалось загрузить интерфейс"
        } else {
            "Could not load the interface"
        },
        summary,
        hint,
        detail: format_detail(view, ru),
        retry_label: if ru { "Повторить" } else { "Retry" },
        safe_render_label: if ru {
            "Безопасный режим"
        } else {
            "Safe render"
        },
        open_logs_label: if ru {
            "Открыть логи"
        } else {
            "Open logs"
        },
        close_label: if ru { "Закрыть" } else { "Close" },
        is_network,
    }
}

fn format_detail(view: &LoadErrorView, ru: bool) -> String {
    let mut parts: Vec<String> = Vec::new();
    if view.diagnosis.port > 0 {
        parts.push(format!("127.0.0.1:{}", view.diagnosis.port));
    }
    if let Some(tool) = &view.diagnosis.dpi_tool {
        parts.push(tool.clone());
    }
    match &view.kind {
        LoadErrorKind::NetworkBlocked { detail: Some(msg) }
        | LoadErrorKind::ProcessCrashed { detail: Some(msg) }
        | LoadErrorKind::CreateFailed { detail: msg } => {
            parts.push(truncate_chars(msg.trim(), 72));
        }
        LoadErrorKind::NetworkBlocked { detail: None } => {
            parts.push(if ru {
                "таймаут загрузки".to_owned()
            } else {
                "load timed out".to_owned()
            });
        }
        LoadErrorKind::ProcessCrashed { detail: None } => {
            parts.push(if ru {
                "сбой окна интерфейса".to_owned()
            } else {
                "interface window terminated".to_owned()
            });
        }
        LoadErrorKind::PaintTimedOut => {
            parts.push(if ru {
                "нет отрисовки (first paint)".to_owned()
            } else {
                "no first paint".to_owned()
            });
        }
    }
    parts.join(" · ")
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    let mut out = String::new();
    for (idx, ch) in text.chars().enumerate() {
        if idx >= max_chars {
            out.push_str("...");
            break;
        }
        out.push(ch);
    }
    out
}

fn is_russian(lang: Lang) -> bool {
    matches!(lang, Lang::Ru | Lang::Uk)
}

pub fn build_load_error_scene(view: &LoadErrorView, width: f32, height: f32, scale: f32) -> Scene {
    let w = width.max(360.0);
    let h = height.max(320.0);
    let mut scene = Scene::new(w, h, scale.max(1.0));
    let copy = build_copy(view);

    let bg_top = blend_bg(view.bg, LNX_SHELL_TOP);
    let bg_bot = blend_bg(view.bg, LNX_SHELL_BOT);
    push_shell_backdrop(
        &mut scene,
        w,
        h,
        0.0,
        bg_top,
        bg_bot,
        Rect::new(w * 0.5 - 240.0, -110.0, 480.0, 260.0),
    );

    let card_w = (w - 64.0).clamp(320.0, 560.0);
    let card_h = 342.0_f32.min(h - 48.0).max(296.0);
    let cx = ((w - card_w) * 0.5).round();
    let cy = ((h - card_h) * 0.5).round();

    let card_style = LayerStyle {
        shadows: vec![Shadow::new(
            0.0,
            18.0,
            42.0,
            -8.0,
            Color::rgba(0, 0, 0, 145),
        )],
        ..LayerStyle::default()
    };
    scene.layers.push(
        Layer::new(
            "err-card",
            LayerKind::RoundedRect {
                rect: Rect::new(cx, cy, card_w, card_h),
                radii: CornerRadii::uniform(16.0),
                fill: Paint::Solid(Color::rgba(20, 22, 29, 240).into()),
                border: Some(Border::solid(1.0, Color::rgba(255, 255, 255, 22))),
            },
        )
        .with_style(card_style),
    );

    let icon_tint = if copy.is_network {
        Color::rgb(255, 114, 48)
    } else {
        BAD
    };
    let icon_bg = if copy.is_network {
        Color::rgba(255, 85, 0, 34)
    } else {
        Color::rgba(248, 113, 113, 34)
    };
    let icon_border = if copy.is_network {
        Color::rgba(255, 114, 48, 72)
    } else {
        Color::rgba(248, 113, 113, 72)
    };
    scene.layers.push(Layer::new(
        "err-badge",
        LayerKind::RoundedRect {
            rect: Rect::new(cx + 28.0, cy + 28.0, 44.0, 44.0),
            radii: CornerRadii::uniform(12.0),
            fill: Paint::Solid(icon_bg.into()),
            border: Some(Border::solid(1.0, icon_border)),
        },
    ));
    let badge_icon = if copy.is_network {
        UiIcon::WifiOff
    } else {
        UiIcon::Alert
    };
    scene.layers.push(svg_icon(
        "err-badge-ic",
        Rect::new(cx + 39.0, cy + 39.0, 22.0, 22.0),
        badge_icon.key(),
        icon_tint,
    ));

    let text_x = cx + 86.0;
    let header_w = (card_w - 114.0).max(160.0);
    scene.layers.push(text_line(
        "err-title",
        copy.title,
        Rect::new(text_x, cy + 29.0, header_w, 24.0),
        18.0,
        FontWeight::BOLD,
        TEXT_BRIGHT,
        view.font.clone(),
        TextAlign::Left,
    ));
    scene.layers.push(text_line(
        "err-brand",
        "SoundCloud Desktop",
        Rect::new(text_x, cy + 54.0, header_w, 16.0),
        12.0,
        FontWeight::NORMAL,
        TEXT_SUBTLE_SOFT,
        view.font.clone(),
        TextAlign::Left,
    ));

    let inner_x = cx + 28.0;
    let inner_w = (card_w - 56.0).max(200.0);
    scene.layers.push(text_sans_multi(
        "err-summary",
        copy.summary,
        Rect::new(inner_x, cy + 92.0, inner_w, 60.0),
        13.5,
        FontWeight::NORMAL,
        TEXT_BODY_SOFT,
        3,
    ));

    let hint_y = cy + 160.0;
    let hint_h = 68.0;
    scene.layers.push(Layer::new(
        "err-hint-box",
        LayerKind::RoundedRect {
            rect: Rect::new(inner_x, hint_y, inner_w, hint_h),
            radii: CornerRadii::uniform(10.0),
            fill: Paint::Solid(VISUAL_BG.into()),
            border: Some(Border::solid(1.0, VISUAL_BORDER)),
        },
    ));
    scene.layers.push(text_sans_multi(
        "err-hint-text",
        copy.hint,
        Rect::new(inner_x + 14.0, hint_y + 11.0, inner_w - 28.0, 48.0),
        12.5,
        FontWeight::NORMAL,
        TEXT_MUTED_SOFT,
        3,
    ));

    let btn_y = cy + 244.0;
    let btn_h = 34.0;
    let gap = 10.0;
    let mut x = inner_x;

    let retry_w = (estimate_sans_width(copy.retry_label, 12.5) + 46.0).clamp(112.0, 170.0);
    push_button(
        &mut scene,
        DialogButtonSpec {
            id: BTN_RETRY,
            rect: Rect::new(x, btn_y, retry_w, btn_h),
            radius: 9.0,
            label: copy.retry_label,
            icon_key: Some(UiIcon::Retry.key()),
            tone: ButtonTone::Primary,
        },
        None,
        false,
    );
    x += retry_w + gap;

    if view.can_safe_render {
        let safe_w = (estimate_sans_width(copy.safe_render_label, 12.5) + 44.0).clamp(124.0, 196.0);
        if x + safe_w <= inner_x + inner_w {
            push_button(
                &mut scene,
                DialogButtonSpec {
                    id: BTN_SAFE_RENDER,
                    rect: Rect::new(x, btn_y, safe_w, btn_h),
                    radius: 9.0,
                    label: copy.safe_render_label,
                    icon_key: Some(UiIcon::Settings.key()),
                    tone: ButtonTone::GhostSoft,
                },
                None,
                false,
            );
            x += safe_w + gap;
        }
    }

    let logs_w = (estimate_sans_width(copy.open_logs_label, 12.5) + 44.0).clamp(112.0, 170.0);
    if x + logs_w <= inner_x + inner_w + 2.0 {
        push_button(
            &mut scene,
            DialogButtonSpec {
                id: BTN_OPEN_LOGS,
                rect: Rect::new(x, btn_y, logs_w, btn_h),
                radius: 9.0,
                label: copy.open_logs_label,
                icon_key: Some(UiIcon::Folder.key()),
                tone: ButtonTone::GhostSoft,
            },
            None,
            false,
        );
    }

    let footer_sep_y = cy + card_h - 42.0;
    scene.layers.push(Layer::new(
        "err-footer-sep",
        LayerKind::Rect {
            rect: Rect::new(inner_x, footer_sep_y, inner_w, 1.0),
            fill: Paint::Solid(DIVIDER.into()),
            border: None,
        },
    ));
    scene.layers.push(text_mono(
        "err-detail",
        copy.detail,
        Rect::new(inner_x, footer_sep_y + 12.0, inner_w, 16.0),
        11.0,
        FontWeight::NORMAL,
        TEXT_SUBTLE_SOFT,
        TextAlign::Left,
    ));

    push_close_button(
        &mut scene,
        BTN_CLOSE,
        Rect::new(w - 38.0, 14.0, 24.0, 24.0),
        UiIcon::Close.key(),
        copy.close_label,
        None,
        false,
    );
    push_window_rim(&mut scene, w, h, 0.0, 24.0, MODAL_SHEEN);

    scene
}

fn blend_bg(bg: (u8, u8, u8, u8), fallback: Color) -> Color {
    if bg.0 == 0 && bg.1 == 0 && bg.2 == 0 {
        return fallback;
    }
    let mix = |a: u8, b: u8| -> u8 { ((u16::from(a) * 3 + u16::from(b)) / 4) as u8 };
    Color::rgb(
        mix(bg.0, fallback.r),
        mix(bg.1, fallback.g),
        mix(bg.2, fallback.b),
    )
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use scd_native_ui::dialog::modal_dialog_palette;
    use scd_native_ui::register_icons;
    use scd_paint::{InteractionState, Point, Renderer};

    use super::*;

    fn sample_view(lang: Lang, kind: LoadErrorKind, dpi_tool: Option<&str>) -> LoadErrorView {
        LoadErrorView {
            lang,
            kind,
            diagnosis: LoadDiagnosis {
                dpi_tool: dpi_tool.map(str::to_owned),
                loopback_ok: Some(false),
                proxy_env: false,
                port: 36529,
            },
            bg: (8, 8, 10, 255),
            can_safe_render: true,
            font: FontFamily::SansSerif,
        }
    }

    #[test]
    fn copy_mentions_zapret_when_dpi_tool_detected_and_has_no_em_or_en_dashes() {
        for lang in [Lang::Ru, Lang::En] {
            for view in [
                sample_view(
                    lang,
                    LoadErrorKind::NetworkBlocked { detail: None },
                    Some("zapret (nfqws)"),
                ),
                sample_view(
                    lang,
                    LoadErrorKind::NetworkBlocked {
                        detail: Some("connection refused".into()),
                    },
                    None,
                ),
                sample_view(
                    lang,
                    LoadErrorKind::ProcessCrashed {
                        detail: Some("Crashed".into()),
                    },
                    None,
                ),
                sample_view(lang, LoadErrorKind::PaintTimedOut, None),
                sample_view(
                    lang,
                    LoadErrorKind::CreateFailed {
                        detail: "init error".into(),
                    },
                    None,
                ),
            ] {
                let copy = build_copy(&view);
                for text in [
                    copy.title,
                    copy.summary.as_str(),
                    copy.hint.as_str(),
                    copy.detail.as_str(),
                    copy.retry_label,
                    copy.safe_render_label,
                    copy.open_logs_label,
                    copy.close_label,
                ] {
                    assert!(
                        !text.contains('\u{2014}') && !text.contains('\u{2013}'),
                        "unexpected em/en dash in: {text}"
                    );
                }
            }
        }
        let ru_dpi = build_copy(&sample_view(
            Lang::Ru,
            LoadErrorKind::NetworkBlocked { detail: None },
            Some("zapret (nfqws)"),
        ));
        assert!(ru_dpi.summary.contains("zapret (nfqws)"));
        assert!(ru_dpi.hint.contains("127.0.0.0/8"));
    }

    #[test]
    fn scene_renders_non_empty_pixels_and_hits_interactive_buttons() {
        let view = sample_view(
            Lang::Ru,
            LoadErrorKind::NetworkBlocked { detail: None },
            Some("zapret (nfqws)"),
        );
        let scene = build_load_error_scene(&view, 960.0, 640.0, 1.0);
        let mut renderer = Renderer::new();
        register_icons(renderer.cache());
        let state = InteractionState::default();
        renderer
            .render(&scene, &modal_dialog_palette(), Duration::ZERO, &state)
            .expect("load error scene renders cleanly");
        assert_eq!(renderer.dimensions(), Some((960, 640)));
        assert!(
            renderer
                .premul_rgba()
                .expect("rendered pixels present")
                .iter()
                .any(|&b| b != 0),
            "rendered error scene must not be blank"
        );
        let close_hit = scene.hit_test(Point::new(934.0, 26.0), Duration::ZERO, &state);
        assert_eq!(close_hit.as_ref().map(|id| id.as_str()), Some(BTN_CLOSE));
    }
}
