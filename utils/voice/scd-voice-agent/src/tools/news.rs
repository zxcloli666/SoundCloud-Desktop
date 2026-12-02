use std::sync::Arc;

use sc_app::App;
use sc_news::{
    ANNOUNCEMENT_KEY, BANNER_KEY, CHANNEL_KEY, FEED_KEY, NewsAnnouncementSlice, NewsBannerSlice,
    NewsBlock, NewsChannelSlice, NewsFeedSlice, NewsInline,
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use voice_chat::ArgsSchema;

use super::args::{Args, EmptyArgs, parse_args};
use super::{Attempt, Tool, ToolEnv, fail, ok, ok_with, tool_ok};
use crate::exec::port::LatestNews;

const NEWS_TEXT_MAX: usize = 1500;

struct OpenNewsTool;

impl Tool for OpenNewsTool {
    fn name(&self) -> &'static str {
        "open_news"
    }

    fn description(&self) -> &'static str {
        "Open the News channel in the app."
    }

    fn args(&self) -> ArgsSchema {
        EmptyArgs::schema()
    }

    fn targets(&self) -> &'static [&'static str] {
        &["news.refresh"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (_, args) = parse_args::<EmptyArgs>(raw)?;
        let run = if env.port.open_news() {
            tool_ok(ok())
        } else {
            fail("unavailable")
        };
        Ok(Some((run, args)))
    }
}

struct LatestNewsTool;

impl Tool for LatestNewsTool {
    fn name(&self) -> &'static str {
        "latest_news"
    }

    fn description(&self) -> &'static str {
        "Read the newest news item title and text in the user's language."
    }

    fn args(&self) -> ArgsSchema {
        EmptyArgs::schema()
    }

    fn returns(&self) -> bool {
        true
    }

    fn targets(&self) -> &'static [&'static str] {
        &["news.refresh"]
    }

    fn run(&self, raw: &Value, env: &mut ToolEnv<'_>) -> Attempt {
        let (_, args) = parse_args::<EmptyArgs>(raw)?;
        let run = match env.port.latest_news() {
            Some(item) => tool_ok(ok_with(json!({
                "id": item.id,
                "title": item.title,
                "text": item.text,
                "published_at": item.published_at,
                "unread": item.unread,
            }))),
            None => fail("no_news"),
        };
        Ok(Some((run, args)))
    }
}

pub fn tools() -> Vec<Arc<dyn Tool>> {
    vec![Arc::new(OpenNewsTool), Arc::new(LatestNewsTool)]
}

pub(crate) fn read_latest_news(app: &App) -> Option<LatestNews> {
    let keys = [
        CHANNEL_KEY.to_owned(),
        FEED_KEY.to_owned(),
        ANNOUNCEMENT_KEY.to_owned(),
        BANNER_KEY.to_owned(),
    ];
    let snapshot = app.snapshot(&keys);
    let unread = decode_slice::<NewsChannelSlice>(&snapshot.slices, CHANNEL_KEY)
        .map(|channel| channel.unread)
        .unwrap_or(0);
    if let Some(feed) = decode_slice::<NewsFeedSlice>(&snapshot.slices, FEED_KEY)
        && let Some(item) = feed.items.into_iter().last()
    {
        return Some(LatestNews {
            id: item.id,
            title: item.title,
            text: render_text(&item.body, item.summary.as_deref()),
            published_at: item.published_at,
            unread,
        });
    }
    if let Some(announce) =
        decode_slice::<NewsAnnouncementSlice>(&snapshot.slices, ANNOUNCEMENT_KEY)
        && let Some(item) = announce.item
    {
        return Some(LatestNews {
            id: item.id,
            title: item.title,
            text: render_text(&item.body, item.summary.as_deref()),
            published_at: item.published_at,
            unread,
        });
    }
    let banner = decode_slice::<NewsBannerSlice>(&snapshot.slices, BANNER_KEY)?;
    let item = banner.item?;
    Some(LatestNews {
        id: item.id,
        title: item.title,
        text: render_text(&item.body, item.summary.as_deref()),
        published_at: 0,
        unread,
    })
}

fn decode_slice<T: DeserializeOwned>(slices: &[sc_rpc::SliceMsg], key: &str) -> Option<T> {
    let entry = slices.iter().find(|slice| slice.key.as_ref() == key)?;
    serde_json::from_value((*entry.value).clone()).ok()
}

fn render_text(blocks: &[NewsBlock], summary: Option<&str>) -> String {
    let mut parts: Vec<String> = Vec::new();
    for block in blocks {
        match block {
            NewsBlock::Paragraph { inlines }
            | NewsBlock::Heading { inlines, .. }
            | NewsBlock::Quote { inlines } => {
                let line = join_inlines(inlines);
                if !line.is_empty() {
                    parts.push(line);
                }
            }
            NewsBlock::List { items } => {
                for item in items {
                    let line = join_inlines(item);
                    if !line.is_empty() {
                        parts.push(line);
                    }
                }
            }
            NewsBlock::Divider => {}
        }
    }
    let joined = if parts.is_empty() {
        summary.unwrap_or_default().trim().to_owned()
    } else {
        parts.join("\n")
    };
    joined.chars().take(NEWS_TEXT_MAX).collect()
}

fn join_inlines(inlines: &[NewsInline]) -> String {
    let mut out = String::new();
    for inline in inlines {
        match inline {
            NewsInline::Text { text }
            | NewsInline::Bold { text }
            | NewsInline::Italic { text }
            | NewsInline::Code { text } => out.push_str(text),
            NewsInline::Link { label, .. } => out.push_str(label),
        }
    }
    out.trim().to_owned()
}
