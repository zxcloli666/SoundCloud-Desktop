use sc_chat::ConvId;
use serde_json::{Value, json};

use super::chat_data::conv_id;
use super::chat_thread_lounge::SAVED_LAST_SEQ;

pub fn dress_saved(id: ConvId, view: &mut Value) {
    if id != conv_id(0) {
        return;
    }
    view["kind"] = json!("self");
    view["peer"] = Value::Null;
    view["member_count"] = json!(1);
    view["last_seq"] = json!(SAVED_LAST_SEQ);
}
