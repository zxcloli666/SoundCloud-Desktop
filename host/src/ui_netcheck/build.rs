use std::collections::HashSet;

use sc_i18n::Lang;
use sc_netcheck::model::{Hint, NetReport, TargetId, Verdict};
use sc_netcheck::{
    COLUMNS, CutPlan, DpiAdvice, EnvInfo, ManualStep, Os, RelayRoute, TargetCheck, Tone,
    VpnProbeInfo, cell_title, cut_plan, dpi_advice, fix_command, hint_text, manual_steps,
    show_manual, shown_verdict, speed_text, verdict_text, volume_title, volume_tone,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

const MAX_CHIPS: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum NetCheckChipTone {
    Amber,
    Sky,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum NetCheckChipKind {
    Dpi,
    TimestampsOff,
    Proxy,
    Vpn,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct NetCheckChip {
    pub key: String,
    pub tone: NetCheckChipTone,
    pub kind: NetCheckChipKind,
    pub name: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct NetCheckRow {
    pub id: TargetId,
    pub node: Option<String>,
    pub host: String,
    pub cells: [Tone; 4],
    pub cell_titles: [String; 4],
    pub volume_tone: Tone,
    pub volume_title: String,
    pub total_ms: Option<u32>,
    pub speed: Option<String>,
    pub route: Option<RelayRoute>,
    pub vpn: Option<VpnProbeInfo>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct NetCheckManual {
    pub os_windows: bool,
    pub host: String,
    pub steps: Vec<ManualStep>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct NetCheckUi {
    pub open: bool,
    pub running: bool,
    pub failed: bool,
    pub has_report: bool,
    pub verdict: Verdict,
    pub settled: bool,
    pub worth_sending: bool,
    pub title: String,
    pub hint: String,
    #[ts(type = "number | null")]
    pub checked_at_ms: Option<u64>,
    pub chips: Vec<NetCheckChip>,
    pub fix_command: Option<String>,
    pub fix_admin: bool,
    pub dpi_advice: Option<DpiAdvice>,
    pub cut_plan: Option<CutPlan>,
    pub targets: Vec<NetCheckRow>,
    pub manual: Option<NetCheckManual>,
}

impl Default for NetCheckUi {
    fn default() -> Self {
        build_view(false, false, false, None, Lang::En, Os::current())
    }
}

pub fn build_view(
    open: bool,
    running: bool,
    failed: bool,
    report: Option<&NetReport>,
    lang: Lang,
    os: Os,
) -> NetCheckUi {
    let verdict = shown_verdict(report, running, failed);
    let settled = report.is_some_and(|r| verdict != Verdict::Checking && r.verdict == verdict);
    let hint_kind = if settled {
        report.map_or(Hint::None, |r| r.hint)
    } else {
        Hint::None
    };
    let broken = failed && !settled;
    let env = settled
        .then(|| report.and_then(|r| r.env.as_ref()))
        .flatten();
    let addrs = if settled {
        report.map_or(&[][..], |r| r.addrs.as_slice())
    } else {
        &[][..]
    };
    let title = verdict_text(lang, verdict).title;
    let hint = if verdict == Verdict::Checking || (!broken && verdict == Verdict::Cut) {
        String::new()
    } else {
        hint_text(lang, verdict, hint_kind, broken, env, addrs, os)
    };
    let fix = (!broken && hint_kind == Hint::ZapretTimestamps)
        .then(|| fix_command(os).map(str::to_owned))
        .flatten();
    let advice = (!broken && fix.is_none() && hint_kind != Hint::None && verdict != Verdict::Cut)
        .then(|| dpi_advice(env, addrs, os));
    let plan = (!broken && verdict == Verdict::Cut).then(|| {
        let backups = report.is_none_or(backups_carry);
        cut_plan(lang, env, addrs, os, hint_kind == Hint::ZapretCut, backups)
    });
    let chips = if settled && !is_calm(verdict) {
        env_chips(env, hint_kind)
    } else {
        Vec::new()
    };
    let targets = report
        .map(|r| r.targets.iter().map(|t| row_of(t, lang)).collect())
        .unwrap_or_default();
    let manual = report
        .filter(|_| show_manual(verdict))
        .and_then(|r| r.targets.iter().find(|t| t.id == TargetId::Relay))
        .map(|relay| NetCheckManual {
            os_windows: os == Os::Windows,
            host: relay.host.clone(),
            steps: manual_steps(os, &relay.host),
        });

    NetCheckUi {
        open,
        running,
        failed,
        has_report: report.is_some(),
        verdict,
        settled,
        worth_sending: !running && worth_sending(verdict),
        title,
        hint,
        checked_at_ms: settled.then(|| report.map(|r| r.at_ms)).flatten(),
        chips,
        fix_admin: fix.is_some() && os == Os::Windows,
        fix_command: fix,
        dpi_advice: advice,
        cut_plan: plan,
        targets,
        manual,
    }
}

fn row_of(target: &TargetCheck, lang: Lang) -> NetCheckRow {
    let cell_titles = [
        cell_title(lang, COLUMNS[0], target),
        cell_title(lang, COLUMNS[1], target),
        cell_title(lang, COLUMNS[2], target),
        cell_title(lang, COLUMNS[3], target),
    ];
    let speed = target
        .volume
        .as_ref()
        .filter(|v| v.speed > 0)
        .map(|v| speed_text(lang, v.speed));
    NetCheckRow {
        id: target.id,
        node: target
            .node
            .clone()
            .or_else(|| target.vpn.as_ref().map(|v| v.server_name.clone())),
        host: target.host.clone(),
        cells: target.cells,
        cell_titles,
        volume_tone: volume_tone(target),
        volume_title: volume_title(lang, target),
        total_ms: target.total_ms,
        speed,
        route: target.route.clone(),
        vpn: target.vpn.clone(),
    }
}

fn backups_carry(report: &NetReport) -> bool {
    let answering = report
        .targets
        .iter()
        .any(|target| target.id == TargetId::Relay && target.ok);
    let all_cut = !report.relay_volume.is_empty() && report.relay_volume.iter().all(|p| p.cut);
    let through_pro = !report.edge.pro.is_empty();
    let through_vpn = !report.edge.vpn.is_empty();
    through_pro || through_vpn || (answering && !all_cut)
}

fn is_calm(verdict: Verdict) -> bool {
    matches!(verdict, Verdict::Ok | Verdict::BackupDown | Verdict::Down)
}

fn worth_sending(verdict: Verdict) -> bool {
    matches!(
        verdict,
        Verdict::Partial
            | Verdict::RelayOnly
            | Verdict::Cut
            | Verdict::Dns
            | Verdict::DnsFailed
            | Verdict::Reset
            | Verdict::Timeout
            | Verdict::Cert
            | Verdict::Offline
            | Verdict::Unknown
    )
}

fn env_chips(env: Option<&EnvInfo>, hint: Hint) -> Vec<NetCheckChip> {
    let Some(env) = env else {
        return Vec::new();
    };
    let mut chips = Vec::new();
    let mut seen = HashSet::new();
    for tool in &env.dpi {
        if seen.insert(tool.name.as_str()) {
            chips.push(NetCheckChip {
                key: format!("dpi-{}", tool.name),
                tone: NetCheckChipTone::Amber,
                kind: NetCheckChipKind::Dpi,
                name: Some(tool.name.clone()),
            });
        }
    }
    if env.dpi.is_empty() {
        for service in &env.services {
            if service.is_running() && seen.insert(service.name.as_str()) {
                chips.push(NetCheckChip {
                    key: format!("dpi-{}", service.name),
                    tone: NetCheckChipTone::Amber,
                    kind: NetCheckChipKind::Dpi,
                    name: Some(service.name.clone()),
                });
            }
        }
    }
    if hint == Hint::ZapretTimestamps {
        chips.push(NetCheckChip {
            key: "ts".to_owned(),
            tone: NetCheckChipTone::Amber,
            kind: NetCheckChipKind::TimestampsOff,
            name: None,
        });
    }
    if env.proxy {
        chips.push(NetCheckChip {
            key: "proxy".to_owned(),
            tone: NetCheckChipTone::Sky,
            kind: NetCheckChipKind::Proxy,
            name: None,
        });
    }
    if let Some(vpn) = env.vpn.first() {
        chips.push(NetCheckChip {
            key: "vpn".to_owned(),
            tone: NetCheckChipTone::Sky,
            kind: NetCheckChipKind::Vpn,
            name: Some(vpn.clone()),
        });
    }
    chips.truncate(MAX_CHIPS);
    chips
}
