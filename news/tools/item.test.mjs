import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { loadItem, readRevoked } from './item.mjs';
import { inspectMarkdown } from './markdown.mjs';
import * as rules from './rules.mjs';
import { md, table } from './summary.mjs';

const fixtures = join(import.meta.dirname, 'fixtures');
const load = (id) => loadItem(join(fixtures, id), null);

function withItem(id, manifest, fn) {
  const base = mkdtempSync(join(tmpdir(), 'news-item-'));
  try {
    const dir = join(base, id);
    mkdirSync(dir, { recursive: true });
    writeFileSync(join(dir, 'news.json'), JSON.stringify(manifest, null, 2));
    return fn(dir);
  } finally {
    rmSync(base, { recursive: true, force: true });
  }
}

const baseChat = (id = 'sample-chat') => ({
  id,
  kind: 'chat',
  publishedAt: '2026-12-01T10:00:00Z',
  text: { en: { title: 'Hello', body: 'Body text.' } },
});

test('valid chat, announce and banner fixtures pass', () => {
  const chat = load('good-chat');
  assert.deepEqual(chat.errors, []);
  assert.deepEqual(chat.warnings, []);
  assert.equal(chat.entry.id, 'good-chat');
  assert.equal(chat.entry.alsoInChat, undefined);
  assert.equal(chat.entry.priority, 0);
  assert.equal(chat.entry.media[0].width, 320);
  assert.equal(chat.entry.media[0].height, 200);
  assert.match(chat.entry.hash, rules.SHA256);

  const announce = load('good-announce');
  assert.deepEqual(announce.errors, []);
  assert.deepEqual(announce.warnings, []);
  assert.equal(announce.entry.alsoInChat, true);
  assert.equal(announce.entry.media[0].width, 640);
  assert.equal(announce.entry.media[0].height, 360);

  const banner = load('good-banner');
  assert.deepEqual(banner.errors, []);
  assert.deepEqual(banner.warnings, []);
  assert.equal(banner.entry.alsoInChat, false);
  assert.equal(banner.entry.style.dismissible, false);
});

test('bad id, id mismatch and unknown key fail', () => {
  assert.match(load('bad-id').errors.join('\n'), /id must be 4-64/);
  assert.match(load('unknown-key').errors.join('\n'), /extra is not a known key/);

  const res = withItem('folder-name', { ...baseChat('other-name') }, (dir) => loadItem(dir, null));
  assert.equal(res.entry, null);
  assert.match(res.errors.join('\n'), /must equal the folder name "folder-name"/);

  for (const reserved of ['tools', 'schema']) {
    const r = withItem(reserved, baseChat(reserved), (dir) => loadItem(dir, null));
    assert.match(r.errors.join('\n'), /id is reserved/);
  }
});

test('window from >= until, minApp > maxApp and bad semver fail', () => {
  const same = withItem(
    'bad-win',
    {
      ...baseChat('bad-win'),
      window: { from: '2026-12-02T10:00:00Z', until: '2026-12-02T10:00:00Z' },
    },
    (dir) => loadItem(dir, null),
  );
  assert.match(same.errors.join('\n'), /from must be earlier than until/);

  const later = withItem(
    'bad-win2',
    {
      ...baseChat('bad-win2'),
      window: { from: '2026-12-03T10:00:00Z', until: '2026-12-02T10:00:00Z' },
    },
    (dir) => loadItem(dir, null),
  );
  assert.match(later.errors.join('\n'), /from must be earlier than until/);

  const range = withItem(
    'bad-range',
    { ...baseChat('bad-range'), target: { minApp: '9.2.0', maxApp: '9.1.9' } },
    (dir) => loadItem(dir, null),
  );
  assert.match(range.errors.join('\n'), /minApp must not be higher than maxApp/);

  const badVer = withItem(
    'bad-ver',
    { ...baseChat('bad-ver'), target: { minApp: '09.1.0', maxApp: '9.1' } },
    (dir) => loadItem(dir, null),
  );
  assert.match(badVer.errors.join('\n'), /target\.minApp must look like 1\.0\.0/);
  assert.match(badVer.errors.join('\n'), /target\.maxApp must look like 1\.0\.0/);
});

test('dismissible false on announce and alsoInChat on chat fail', () => {
  const ann = withItem(
    'bad-ann',
    {
      id: 'bad-ann',
      kind: 'announce',
      publishedAt: '2026-12-01T10:00:00Z',
      style: { dismissible: false },
      text: { en: { title: 'Hi', body: 'Body' } },
    },
    (dir) => loadItem(dir, null),
  );
  assert.match(ann.errors.join('\n'), /dismissible can be false only on a banner/);

  const chat = withItem('bad-chat', { ...baseChat('bad-chat'), alsoInChat: true }, (dir) =>
    loadItem(dir, null),
  );
  assert.match(chat.errors.join('\n'), /alsoInChat is only allowed on announce or banner/);
});

test('missing required body fails for chat and announce but passes for banner', () => {
  for (const kind of ['chat', 'announce']) {
    const res = withItem(
      `no-body-${kind}`,
      {
        id: `no-body-${kind}`,
        kind,
        publishedAt: '2026-12-01T10:00:00Z',
        text: { en: { title: 'Title only' } },
      },
      (dir) => loadItem(dir, null),
    );
    assert.match(res.errors.join('\n'), new RegExp(`body is required for ${kind}`));
  }

  const banner = withItem(
    'banner-no-body',
    {
      id: 'banner-no-body',
      kind: 'banner',
      publishedAt: '2026-12-01T10:00:00Z',
      window: { until: '2026-12-10T00:00:00Z' },
      target: { strictLang: true },
      text: { en: { title: 'Short alert' } },
    },
    (dir) => loadItem(dir, null),
  );
  assert.deepEqual(banner.errors, []);
  assert.deepEqual(banner.warnings, []);
});

test('text over each length cap fails', () => {
  const overTitle = withItem(
    'over-title',
    {
      ...baseChat('over-title'),
      text: { en: { title: 'a'.repeat(81), body: 'ok' } },
    },
    (dir) => loadItem(dir, null),
  );
  assert.match(overTitle.errors.join('\n'), /title must be 1-80/);

  const overSummary = withItem(
    'over-summary',
    {
      ...baseChat('over-summary'),
      text: { en: { title: 'ok', summary: 's'.repeat(161), body: 'ok' } },
    },
    (dir) => loadItem(dir, null),
  );
  assert.match(overSummary.errors.join('\n'), /summary must be 1-160/);

  const overBadge = withItem(
    'over-badge',
    {
      ...baseChat('over-badge'),
      text: { en: { title: 'ok', badge: 'b'.repeat(25), body: 'ok' } },
    },
    (dir) => loadItem(dir, null),
  );
  assert.match(overBadge.errors.join('\n'), /badge must be 1-24/);

  const overBody = withItem(
    'over-body',
    {
      ...baseChat('over-body'),
      text: { en: { title: 'ok', body: 'x'.repeat(4001) } },
    },
    (dir) => loadItem(dir, null),
  );
  assert.match(overBody.errors.join('\n'), /body must be 1-4000/);

  const overBannerBody = withItem(
    'over-banner',
    {
      id: 'over-banner',
      kind: 'banner',
      publishedAt: '2026-12-01T10:00:00Z',
      text: { en: { title: 'ok', body: 'x'.repeat(201) } },
    },
    (dir) => loadItem(dir, null),
  );
  assert.match(overBannerBody.errors.join('\n'), /body must be 1-200/);

  const overLabel = withItem(
    'over-label',
    {
      ...baseChat('over-label'),
      actions: [
        {
          id: 'go',
          type: 'route',
          target: 'page',
          page: 'home',
          label: { en: 'l'.repeat(33) },
        },
      ],
    },
    (dir) => loadItem(dir, null),
  );
  assert.match(overLabel.errors.join('\n'), /label\.en must be 1-32/);
});

test('markdown rejects raw HTML, images, non-web links, tables and bad headings', () => {
  assert.match(load('raw-html').errors.join('\n'), /raw HTML is not allowed/);
  assert.match(inspectMarkdown('See ![pic](https://example.com/a.png)').join('\n'), /images/);
  assert.match(inspectMarkdown('Click [here](javascript:alert(1))').join('\n'), /http or https/);
  assert.match(inspectMarkdown('Click [here](data:text/html,hi)').join('\n'), /http or https/);
  assert.match(inspectMarkdown('Click [here](sc:track/1)').join('\n'), /http or https/);
  assert.match(inspectMarkdown('| a | b |\n| --- | --- |\n| 1 | 2 |').join('\n'), /tables/);
  assert.match(inspectMarkdown('# Heading 1').join('\n'), /only ## and ###/);
  assert.match(inspectMarkdown('#### Heading 4').join('\n'), /only ## and ###/);
  assert.deepEqual(
    inspectMarkdown('## Title\n\n- **Bold** *it* `code <tag>` [ok](https://getsoundcloud.app)'),
    [],
  );
});

test('control and BiDi characters are rejected in title and body', () => {
  for (const ch of ['\u202e', '\u200b', '\x00', '\r', '\t']) {
    const t = withItem(
      'bad-char-t',
      { ...baseChat('bad-char-t'), text: { en: { title: `Hi${ch}there`, body: 'ok' } } },
      (dir) => loadItem(dir, null),
    );
    assert.equal(t.entry, null);
    const b = withItem(
      'bad-char-b',
      { ...baseChat('bad-char-b'), text: { en: { title: 'ok', body: `Line${ch}two` } } },
      (dir) => loadItem(dir, null),
    );
    assert.equal(b.entry, null);
  }
});

test('readRevoked accepts exact hash and wildcard and rejects bad entries', () => {
  const base = mkdtempSync(join(tmpdir(), 'news-revoked-'));
  try {
    mkdirSync(join(base, 'news'));
    const write = (val) => writeFileSync(join(base, 'news', 'revoked.json'), JSON.stringify(val));
    write([
      { id: 'item-one', hash: 'a'.repeat(64), reason: 'bad' },
      { id: 'item-two', hash: '*', reason: 'pulled' },
    ]);
    assert.equal(readRevoked(base).length, 2);

    for (const bad of [
      {},
      [{ id: 'item-one' }],
      [{ id: 'item-one', hash: 'short', reason: 'bad' }],
      [{ id: 'item-one', hash: '*', reason: '' }],
      [{ id: 'tools', hash: '*', reason: 'bad' }],
      [{ id: 'item-one', hash: '*', reason: 'ok', extra: 1 }],
    ]) {
      write(bad);
      assert.equal(readRevoked(base), null);
    }
  } finally {
    rmSync(base, { recursive: true, force: true });
  }
});

test('news.schema.json stays in sync with rules.mjs and summary escapes markdown', () => {
  const schema = JSON.parse(
    readFileSync(join(import.meta.dirname, '..', 'news.schema.json'), 'utf8'),
  );
  assert.equal(schema.additionalProperties, false);
  assert.equal(schema.properties.id.pattern, rules.NEWS_ID.source);
  assert.deepEqual(schema.properties.id.not.enum, rules.NEWS_RESERVED_IDS);
  assert.deepEqual(schema.properties.kind.enum, rules.NEWS_KINDS);
  assert.deepEqual(schema.properties.target.properties.os.items.enum, rules.NEWS_OS);
  assert.deepEqual(Object.keys(schema.properties.text.properties), rules.NEWS_LANGS);
  assert.equal(schema.properties.text.maxProperties, rules.NEWS_LANGS.length);
  assert.equal(schema.$defs.altMap.maxProperties, rules.NEWS_LANGS.length);
  assert.equal(schema.$defs.labelMap.maxProperties, rules.NEWS_LANGS.length);
  assert.deepEqual(schema.$defs.showcase.properties.theme.enum, rules.NEWS_SHOWCASE_THEMES);
  assert.deepEqual(
    schema.$defs.showcase.properties.effect.properties.kind.enum,
    rules.NEWS_SHOWCASE_EFFECTS,
  );
  assert.deepEqual(
    schema.$defs.showcase.properties.visual.properties.kind.enum,
    rules.NEWS_SHOWCASE_VISUALS,
  );
  assert.deepEqual(
    schema.$defs.showcase.properties.visual.properties.boxTheme.enum,
    rules.NEWS_SHOWCASE_BOX_THEMES,
  );
  assert.deepEqual(
    schema.$defs.showcase.properties.secondaryAction.properties.kind.enum,
    rules.NEWS_SHOWCASE_ACTION_KINDS,
  );
  assert.equal(schema.$defs.version.pattern, rules.SEMVER.source);
  assert.equal(schema.$defs.utcTime.pattern, rules.UTC_TIME.source);
  assert.equal(md('a|b'), 'a&#124;b');
  assert.equal(table(['a'], [['x|y'], [['p', 'q']]]), '| a |\n| --- |\n| x&#124;y |\n| p<br>q |');
});

test('showcase config validates on banner and announce and fails on chat or bad fields', () => {
  const good = withItem(
    'promo-ny',
    {
      id: 'promo-ny',
      kind: 'banner',
      publishedAt: '2026-12-30T00:00:00Z',
      window: { from: '2026-12-30T00:00:00Z', until: '2027-01-05T20:59:59Z' },
      target: { strictLang: true },
      showcase: {
        theme: 'newyear',
        effect: { kind: 'snow', density: 1.2, speed: 1, wind: 0.25 },
        visual: { kind: 'star-box-3d', boxTheme: 'newyear', interactive3d: true },
        secondaryAction: { kind: 'star-buy', label: { en: 'Star sale', zh: 'Star 特惠' } },
      },
      text: { en: { title: 'New Year Sale' }, zh: { title: '新年特惠' } },
    },
    (dir) => loadItem(dir, null),
  );
  assert.deepEqual(good.errors, []);
  assert.equal(good.entry.showcase.effect.kind, 'snow');
  assert.equal(good.entry.showcase.secondaryAction.label.zh, 'Star 特惠');

  const onChat = withItem(
    'bad-chat-sc',
    { ...baseChat('bad-chat-sc'), showcase: { theme: 'sale' } },
    (dir) => loadItem(dir, null),
  );
  assert.match(onChat.errors.join('\n'), /showcase is only allowed on announce or banner/);

  const badFields = withItem(
    'bad-sc',
    {
      id: 'bad-sc',
      kind: 'banner',
      publishedAt: '2026-12-30T00:00:00Z',
      window: { until: '2027-01-05T20:59:59Z' },
      target: { strictLang: true },
      showcase: {
        theme: 'mars',
        accent: 'red',
        effect: { kind: 'rain', density: 9 },
        visual: { kind: 'cube', boxTheme: 'lava' },
        secondaryAction: { kind: 'route', route: 'http://evil', label: { en: 'Go' } },
      },
      text: { en: { title: 'Bad' } },
    },
    (dir) => loadItem(dir, null),
  );
  const text = badFields.errors.join('\n');
  assert.match(text, /showcase\.theme must be one of/);
  assert.match(text, /showcase\.accent must be #rrggbb/);
  assert.match(text, /showcase\.effect\.kind must be one of/);
  assert.match(text, /showcase\.effect\.density must be a number/);
  assert.match(text, /showcase\.visual\.kind must be one of/);
  assert.match(text, /showcase\.visual\.boxTheme must be one of/);
  assert.match(text, /showcase\.secondaryAction\.route must be an internal route/);
});
