use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use accesskit::{
    Action, ActionHandler, ActionRequest, ActivationHandler, Node, NodeId, Rect as AkRect, Role,
    Toggled, TreeId, TreeInfo, TreeUpdate,
};
use scd_paint::{AccessibilityNode, AccessibilityRole, LayerId};

use crate::types::A11yAction;

const ROOT_ID: NodeId = NodeId(0);

#[derive(Default)]
pub(crate) struct A11yShared {
    title: String,
    width: f64,
    height: f64,
    scale: f64,
    nodes: Vec<AccessibilityNode>,
    focused: Option<LayerId>,
    id_map: HashMap<NodeId, LayerId>,
}

impl A11yShared {
    pub(crate) fn new(title: String, width: f64, height: f64, scale: f64) -> Self {
        Self {
            title,
            width,
            height,
            scale,
            nodes: Vec::new(),
            focused: None,
            id_map: HashMap::new(),
        }
    }

    pub(crate) fn set_geometry(&mut self, width: f64, height: f64, scale: f64) {
        self.width = width;
        self.height = height;
        self.scale = scale;
    }

    pub(crate) fn update_nodes(
        &mut self,
        list: &[AccessibilityNode],
        focused: Option<&LayerId>,
    ) -> TreeUpdate {
        self.nodes = list.to_vec();
        self.focused = focused.cloned();
        self.build_tree_update()
    }

    pub(crate) fn build_tree_update(&mut self) -> TreeUpdate {
        self.id_map.clear();
        let mut ak_nodes = Vec::with_capacity(self.nodes.len() + 1);
        let mut children = Vec::with_capacity(self.nodes.len());
        let scale = self.scale.max(0.25);

        for item in &self.nodes {
            let nid = layer_node_id(&item.id);
            self.id_map.insert(nid, item.id.clone());
            children.push(nid);
            let mut node = Node::new(map_role(item.role));
            node.set_label(item.name.clone());
            if let Some(val) = &item.value {
                node.set_value(val.clone());
            }
            node.set_bounds(AkRect {
                x0: f64::from(item.bounds.x) * scale,
                y0: f64::from(item.bounds.y) * scale,
                x1: f64::from(item.bounds.right()) * scale,
                y1: f64::from(item.bounds.bottom()) * scale,
            });
            if item.disabled {
                node.set_disabled();
            } else {
                node.add_action(Action::Click);
                node.add_action(Action::Focus);
            }
            if let Some(checked) = item.checked {
                node.set_toggled(if checked {
                    Toggled::True
                } else {
                    Toggled::False
                });
            }
            ak_nodes.push((nid, node));
        }

        let mut root = Node::new(Role::Window);
        root.set_label(self.title.clone());
        root.set_bounds(AkRect {
            x0: 0.0,
            y0: 0.0,
            x1: self.width * scale,
            y1: self.height * scale,
        });
        root.set_children(children);

        let mut all = Vec::with_capacity(ak_nodes.len() + 1);
        all.push((ROOT_ID, root));
        all.extend(ak_nodes);

        let focus = self
            .focused
            .as_ref()
            .map(layer_node_id)
            .filter(|id| self.id_map.contains_key(id))
            .unwrap_or(ROOT_ID);

        TreeUpdate {
            nodes: all,
            tree: Some(TreeInfo::new(ROOT_ID)),
            tree_id: TreeId::ROOT,
            focus,
        }
    }
}

pub(crate) struct SharedActivation {
    pub(crate) shared: Arc<Mutex<A11yShared>>,
}

impl ActivationHandler for SharedActivation {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        let mut guard = self.shared.lock().ok()?;
        Some(guard.build_tree_update())
    }
}

pub(crate) struct CallbackActionHandler {
    pub(crate) shared: Arc<Mutex<A11yShared>>,
    pub(crate) on_action: Arc<dyn Fn(A11yAction) + Send + Sync>,
}

impl ActionHandler for CallbackActionHandler {
    fn do_action(&mut self, request: ActionRequest) {
        let target = self
            .shared
            .lock()
            .ok()
            .and_then(|g| g.id_map.get(&request.target_node).cloned());
        let Some(layer_id) = target else {
            return;
        };
        match request.action {
            Action::Click => (self.on_action)(A11yAction::Click(layer_id)),
            Action::Focus => (self.on_action)(A11yAction::Focus(layer_id)),
            _ => {}
        }
    }
}

#[cfg(target_os = "linux")]
pub(crate) struct NoopDeactivation;

#[cfg(target_os = "linux")]
impl accesskit::DeactivationHandler for NoopDeactivation {
    fn deactivate_accessibility(&mut self) {}
}

pub fn layer_node_id(id: &LayerId) -> NodeId {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in id.as_str().as_bytes() {
        hash ^= u64::from(*b);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    NodeId(hash.max(1))
}

fn map_role(role: AccessibilityRole) -> Role {
    match role {
        AccessibilityRole::Button => Role::Button,
        AccessibilityRole::Slider => Role::Slider,
        AccessibilityRole::Toggle => Role::Switch,
        AccessibilityRole::Checkbox => Role::CheckBox,
        AccessibilityRole::MenuItem => Role::MenuItem,
        AccessibilityRole::Menu => Role::Menu,
        AccessibilityRole::Label => Role::Label,
        AccessibilityRole::Image => Role::Image,
        AccessibilityRole::Group => Role::Group,
        AccessibilityRole::Dialog => Role::Dialog,
        AccessibilityRole::Window => Role::Window,
        AccessibilityRole::ProgressBar => Role::ProgressIndicator,
    }
}
