use crate::common;

use std::time::Duration;

use sc_app::Change;
use sc_i18n::Lang;
use sc_netcheck::model::{
    EdgeSnapshot, Hint, Internet, NetReport, REPORT_VERSION, Remote, ReportAppInfo, TargetId,
    Trigger, Verdict,
};
use sc_netcheck::{
    DnsAnswer, DnsState, DpiTool, EnvInfo, NetCheck, Os, ServiceInfo, ServiceState, TargetCheck,
    Tone, VolumeProbe, VpnProbeInfo, VpnReferralItem,
};
use scd_host::{NetCheckChipKind, UI_NETCHECK_KEY, ui_netcheck_build_view};
use serde_json::json;
use tokio::time::timeout;

#[tokio::test]
async fn netcheck_open_and_close_updates_ui_slice() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let initial = fixture.host.app().store().get(UI_NETCHECK_KEY).unwrap();
    assert_eq!(initial.value["open"], false);

    let opened = fixture.rpc(&cookie, "ui.netcheck_open", json!(null)).await;
    assert_eq!(opened["open"], true);

    let closed = fixture.rpc(&cookie, "ui.netcheck_close", json!(null)).await;
    assert_eq!(closed["open"], false);
}

#[test]
fn netcheck_view_builds_chips_manual_steps_and_localized_titles() {
    let report = NetReport {
        version: REPORT_VERSION,
        at_ms: 1_700_000_000_000,
        trigger: Trigger::Manual,
        reason: None,
        duration_ms: 420,
        app: ReportAppInfo::default(),
        verdict: Verdict::Reset,
        hint: Hint::ZapretTimestamps,
        remote: Remote::Up,
        internet: Internet::Online,
        targets: vec![TargetCheck {
            id: TargetId::Relay,
            node: Some("r1".into()),
            host: "r1.relay.scnative.dev".into(),
            proxied: false,
            system: DnsAnswer::default(),
            doh: None,
            dns: DnsState::Sane,
            probe: None,
            doh_probe: None,
            app: None,
            ok: false,
            cells: [Tone::Ok, Tone::Ok, Tone::Fail, Tone::Skip],
            total_ms: Some(120),
            volume: Some(VolumeProbe {
                host: "storage.r1.relay.scnative.dev".into(),
                shape: "clear".into(),
                bytes: 65_536,
                ms: 200,
                cut: false,
                speed: 2 * 1024 * 1024,
            }),
            route: None,
            vpn: None,
        }],
        doh: Vec::new(),
        env: Some(EnvInfo {
            dpi: vec![DpiTool {
                name: "winws".into(),
                args: None,
            }],
            proxy: true,
            vpn: vec!["WireGuard".into()],
            ..EnvInfo::default()
        }),
        probe_missing: false,
        edge: EdgeSnapshot::default(),
        recent: Vec::new(),
        addrs: Vec::new(),
        volume: None,
        relay_volume: Vec::new(),
        pro_volume: Vec::new(),
        call: None,
        vpn_referrals: Vec::new(),
    };

    let en = ui_netcheck_build_view(true, false, false, Some(&report), Lang::En, Os::Windows);
    assert!(en.open);
    assert!(en.settled);
    assert!(en.worth_sending);
    assert_eq!(en.verdict, Verdict::Reset);
    assert!(en.fix_command.is_some());
    assert!(en.fix_admin);
    assert_eq!(en.chips.len(), 3);
    assert_eq!(en.chips[0].kind, NetCheckChipKind::Dpi);
    assert_eq!(en.chips[1].kind, NetCheckChipKind::TimestampsOff);
    assert_eq!(en.chips[2].kind, NetCheckChipKind::Proxy);
    assert_eq!(en.targets.len(), 1);
    assert_eq!(en.targets[0].id, TargetId::Relay);
    assert!(en.targets[0].vpn.is_none());
    assert_eq!(en.targets[0].volume_tone, Tone::Ok);
    assert!(en.targets[0].speed.as_deref().unwrap().contains("2.0"));
    assert!(en.manual.as_ref().unwrap().os_windows);
    assert_eq!(en.manual.as_ref().unwrap().steps.len(), 3);

    let ru = ui_netcheck_build_view(true, false, false, Some(&report), Lang::Ru, Os::Mac);
    assert_ne!(ru.title, en.title);
    assert!(ru.fix_command.is_none());
    assert!(!ru.fix_admin);
    assert!(!ru.manual.as_ref().unwrap().os_windows);
}

#[test]
fn netcheck_view_shows_dpi_chip_for_running_windivert_service_when_process_list_is_empty() {
    let mut report = NetReport {
        version: REPORT_VERSION,
        at_ms: 1_700_000_000_000,
        trigger: Trigger::Manual,
        reason: None,
        duration_ms: 420,
        app: ReportAppInfo::default(),
        verdict: Verdict::Timeout,
        hint: Hint::Zapret,
        remote: Remote::Up,
        internet: Internet::Online,
        targets: Vec::new(),
        doh: Vec::new(),
        env: Some(EnvInfo {
            services: vec![ServiceInfo {
                name: "WinDivert".into(),
                start: Some(4),
                state: Some(ServiceState::Running),
                ..ServiceInfo::default()
            }],
            ..EnvInfo::default()
        }),
        probe_missing: false,
        edge: EdgeSnapshot::default(),
        recent: Vec::new(),
        addrs: Vec::new(),
        volume: None,
        relay_volume: Vec::new(),
        pro_volume: Vec::new(),
        call: None,
        vpn_referrals: Vec::new(),
    };

    let running = ui_netcheck_build_view(true, false, false, Some(&report), Lang::Ru, Os::Windows);
    assert_eq!(running.chips.len(), 1);
    assert_eq!(running.chips[0].kind, NetCheckChipKind::Dpi);
    assert_eq!(running.chips[0].name.as_deref(), Some("WinDivert"));
    assert!(running.dpi_advice.is_some());

    report.hint = Hint::None;
    report.env.as_mut().unwrap().services[0].state = Some(ServiceState::Stopped);
    let stopped = ui_netcheck_build_view(true, false, false, Some(&report), Lang::Ru, Os::Windows);
    assert!(stopped.chips.is_empty());
    assert!(stopped.dpi_advice.is_none());
}

#[tokio::test]
async fn hidden_probe_publishes_zero_slices_and_rebuilds_once_on_show() {
    let fixture = common::start().await;
    let app = fixture.host.app().clone();
    fixture.host.set_surface("main", false);
    assert!(!app.drawing());

    let mut bus = app.store().bus().subscribe();
    let probe = app.state::<NetCheck>().run().await;
    assert!(probe.is_ok(), "probe should produce a report");
    tokio::time::sleep(Duration::from_millis(120)).await;

    let mut saw_raw_probe = false;
    let mut ui_publishes_while_hidden = 0usize;
    while let Ok(change) = bus.try_recv() {
        if let Change::Slice(slice) = change {
            if slice.key.as_ref() == sc_netcheck::SLICE_KEY {
                saw_raw_probe = true;
            } else if slice.key.as_ref() == UI_NETCHECK_KEY {
                ui_publishes_while_hidden += 1;
            }
        }
    }
    assert!(saw_raw_probe, "sc-netcheck should publish a probe update");
    assert_eq!(ui_publishes_while_hidden, 0);

    fixture.host.set_surface("main", true);
    let mut saw_ui_on_show = 0usize;
    let mut has_report = false;
    let show_deadline = tokio::time::Instant::now() + Duration::from_secs(2);
    while tokio::time::Instant::now() < show_deadline {
        match timeout(Duration::from_millis(150), bus.recv()).await {
            Ok(Ok(Change::Slice(slice))) if slice.key.as_ref() == UI_NETCHECK_KEY => {
                saw_ui_on_show += 1;
                has_report = slice.value["has_report"] == true && slice.value["running"] == false;
            }
            Ok(Ok(_)) => {}
            _ => {
                if saw_ui_on_show > 0 {
                    break;
                }
            }
        }
    }
    assert_eq!(saw_ui_on_show, 1);
    assert!(has_report);
}

#[test]
fn netcheck_view_maps_vpn_target_only_when_present() {
    let relay = TargetCheck {
        id: TargetId::Relay,
        node: Some("r1".into()),
        host: "r1.relay.scnative.dev".into(),
        proxied: false,
        system: DnsAnswer::default(),
        doh: None,
        dns: DnsState::Sane,
        probe: None,
        doh_probe: None,
        app: None,
        ok: false,
        cells: [Tone::Ok, Tone::Fail, Tone::Skip, Tone::Skip],
        total_ms: None,
        volume: None,
        route: None,
        vpn: None,
    };

    let without_vpn = NetReport {
        version: REPORT_VERSION,
        at_ms: 1_700_000_000_000,
        trigger: Trigger::Manual,
        reason: None,
        duration_ms: 200,
        app: ReportAppInfo::default(),
        verdict: Verdict::Ok,
        hint: Hint::None,
        remote: Remote::Up,
        internet: Internet::Online,
        targets: vec![relay.clone()],
        doh: Vec::new(),
        env: None,
        probe_missing: false,
        edge: EdgeSnapshot::default(),
        recent: Vec::new(),
        addrs: Vec::new(),
        volume: None,
        relay_volume: Vec::new(),
        pro_volume: Vec::new(),
        call: None,
        vpn_referrals: Vec::new(),
    };

    let view_without =
        ui_netcheck_build_view(true, false, false, Some(&without_vpn), Lang::En, Os::Mac);
    assert_eq!(view_without.targets.len(), 1);
    assert!(view_without.targets.iter().all(|row| row.id != TargetId::Vpn));
    assert!(view_without.targets[0].vpn.is_none());

    let mut with_vpn = without_vpn;
    with_vpn.targets.push(TargetCheck {
        id: TargetId::Vpn,
        node: None,
        host: "r1.relay.scnative.dev".into(),
        proxied: true,
        system: DnsAnswer::default(),
        doh: None,
        dns: DnsState::Unchecked,
        probe: None,
        doh_probe: None,
        app: None,
        ok: true,
        cells: [Tone::Skip, Tone::Ok, Tone::Ok, Tone::Ok],
        total_ms: Some(85),
        volume: None,
        route: None,
        vpn: Some(VpnProbeInfo {
            profile_name: "STAR EU".into(),
            server_name: "de-fra-1".into(),
            transport: "tcp".into(),
            security: "reality".into(),
        }),
    });

    let view_with = ui_netcheck_build_view(true, false, false, Some(&with_vpn), Lang::En, Os::Mac);
    assert_eq!(view_with.targets.len(), 2);
    let vpn_row = view_with
        .targets
        .iter()
        .find(|row| row.id == TargetId::Vpn)
        .expect("vpn row should be mapped");
    assert_eq!(vpn_row.node.as_deref(), Some("de-fra-1"));
    assert_eq!(vpn_row.total_ms, Some(85));
    let info = vpn_row.vpn.as_ref().expect("vpn probe metadata should be present");
    assert_eq!(info.profile_name, "STAR EU");
    assert_eq!(info.server_name, "de-fra-1");
    assert_eq!(info.transport, "tcp");
    assert_eq!(info.security, "reality");
}

#[test]
fn netcheck_view_maps_vpn_referrals_when_present_and_empty_when_absent() {
    let empty_view = ui_netcheck_build_view(true, false, false, None, Lang::Ru, Os::Mac);
    assert!(empty_view.referrals.is_empty());

    let mut report = NetReport {
        version: REPORT_VERSION,
        at_ms: 1_700_000_000_000,
        trigger: Trigger::Manual,
        reason: None,
        duration_ms: 180,
        app: ReportAppInfo::default(),
        verdict: Verdict::Ok,
        hint: Hint::None,
        remote: Remote::Up,
        internet: Internet::Online,
        targets: Vec::new(),
        doh: Vec::new(),
        env: None,
        probe_missing: false,
        edge: EdgeSnapshot::default(),
        recent: Vec::new(),
        addrs: Vec::new(),
        volume: None,
        relay_volume: Vec::new(),
        pro_volume: Vec::new(),
        call: None,
        vpn_referrals: Vec::new(),
    };

    let absent_view =
        ui_netcheck_build_view(true, false, false, Some(&report), Lang::Ru, Os::Windows);
    assert!(absent_view.referrals.is_empty());

    report.vpn_referrals = vec![
        VpnReferralItem {
            text: "Обход БС при поддержке XXX.VPN".into(),
            url: Some("https://xxx.vpn/ref".into()),
        },
        VpnReferralItem {
            text: "Powered by Partner".into(),
            url: None,
        },
    ];

    let present_view =
        ui_netcheck_build_view(true, false, false, Some(&report), Lang::Ru, Os::Windows);
    assert_eq!(present_view.referrals, report.vpn_referrals);
}
