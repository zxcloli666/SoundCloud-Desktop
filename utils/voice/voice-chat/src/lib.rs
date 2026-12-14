pub mod anthropic;
mod body;
#[cfg(test)]
mod body_tests;
#[cfg(test)]
mod caps_tests;
#[cfg(test)]
mod direct_tests;
mod event;
pub mod openai;
pub mod prompt;
mod sse;

pub use body::{
    ArgSpec, ArgType, ArgsSchema, BLOCK_BYTES, BodyInput, CallResult, ChatBody, ChatMessage,
    ChatRole, HISTORY_MAX, ListenerBody, ListenerInput, NAME_MAX, NOTES_MAX, OWN_MAX, RESULTS_MAX,
    RelationBody, RelationInput, TEXT_MAX, TOOLS_MAX, ToolSpec, build_body, bytes_of, clip,
    one_line,
};
pub use event::{ChatEvent, refusal};
pub use prompt::{DirectMessage, PronunciationStream, build_prompt, split_pronunciation};
pub use sse::{Frame, Parser};
