use crate::menu::{MenuChange, MenuEntry, MenuState, build_menu};

pub fn diff_menu(prev: &MenuState, next: &MenuState) -> Vec<MenuChange> {
    if prev == next {
        return Vec::new();
    }
    let old = build_menu(prev);
    let current = build_menu(next);
    let mut changes = Vec::new();
    diff_entries(&old, &current, &mut changes);
    changes
}

fn diff_entries(old: &[MenuEntry], current: &[MenuEntry], changes: &mut Vec<MenuChange>) {
    for (before, after) in old.iter().zip(current.iter()) {
        match (before, after) {
            (
                MenuEntry::Action {
                    label: ol,
                    enabled: oe,
                    visible: ov,
                    icon: oi,
                    ..
                },
                MenuEntry::Action {
                    id,
                    label: nl,
                    enabled: ne,
                    visible: nv,
                    icon: ni,
                },
            ) => {
                if ol != nl {
                    changes.push(MenuChange::SetText {
                        id: *id,
                        text: nl.clone(),
                    });
                }
                if oe != ne {
                    changes.push(MenuChange::SetEnabled {
                        id: *id,
                        enabled: *ne,
                    });
                }
                if ov != nv {
                    changes.push(MenuChange::SetVisible {
                        id: *id,
                        visible: *nv,
                    });
                }
                if oi != ni {
                    changes.push(MenuChange::SetIcon { id: *id, icon: *ni });
                }
            }
            (
                MenuEntry::Check {
                    label: ol,
                    enabled: oe,
                    visible: ov,
                    checked: oc,
                    ..
                },
                MenuEntry::Check {
                    id,
                    label: nl,
                    enabled: ne,
                    visible: nv,
                    checked: nc,
                },
            )
            | (
                MenuEntry::Radio {
                    label: ol,
                    enabled: oe,
                    visible: ov,
                    checked: oc,
                    ..
                },
                MenuEntry::Radio {
                    id,
                    label: nl,
                    enabled: ne,
                    visible: nv,
                    checked: nc,
                },
            ) => {
                if ol != nl {
                    changes.push(MenuChange::SetText {
                        id: *id,
                        text: nl.clone(),
                    });
                }
                if oe != ne {
                    changes.push(MenuChange::SetEnabled {
                        id: *id,
                        enabled: *ne,
                    });
                }
                if ov != nv {
                    changes.push(MenuChange::SetVisible {
                        id: *id,
                        visible: *nv,
                    });
                }
                if oc != nc {
                    changes.push(MenuChange::SetChecked {
                        id: *id,
                        checked: *nc,
                    });
                }
            }
            (
                MenuEntry::Submenu {
                    label: ol,
                    enabled: oe,
                    visible: ov,
                    items: oitems,
                    ..
                },
                MenuEntry::Submenu {
                    id,
                    label: nl,
                    enabled: ne,
                    visible: nv,
                    items: nitems,
                },
            ) => {
                if ol != nl {
                    changes.push(MenuChange::SetText {
                        id: *id,
                        text: nl.clone(),
                    });
                }
                if oe != ne {
                    changes.push(MenuChange::SetEnabled {
                        id: *id,
                        enabled: *ne,
                    });
                }
                if ov != nv {
                    changes.push(MenuChange::SetVisible {
                        id: *id,
                        visible: *nv,
                    });
                }
                diff_entries(oitems, nitems, changes);
            }
            _ => {}
        }
    }
}
