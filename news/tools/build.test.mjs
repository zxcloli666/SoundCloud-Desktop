import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import {
  cpSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { test } from 'node:test';
import { loadItem } from './item.mjs';
import { GIT_REV, SHA256 } from './rules.mjs';

const tools = import.meta.dirname;
const goodChat = join(tools, 'fixtures', 'good-chat');
const goodBanner = join(tools, 'fixtures', 'good-banner');
const ISO_TIME = /^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ$/;

function createRepo() {
  const dir = mkdtempSync(join(tmpdir(), 'news-repo-'));
  const outs = [];
  const env = {
    ...process.env,
    GIT_AUTHOR_NAME: 'test',
    GIT_AUTHOR_EMAIL: 'test@example.com',
    GIT_COMMITTER_NAME: 'test',
    GIT_COMMITTER_EMAIL: 'test@example.com',
  };
  const git = (args, input) =>
    execFileSync('git', ['-c', 'commit.gpgsign=false', '-c', 'core.hooksPath=/dev/null', ...args], {
      cwd: dir,
      env,
      input,
      encoding: 'utf8',
    }).trim();
  git(['init', '-q', '-b', 'main']);
  const commit = (message) => {
    git(['add', '-A']);
    git(['commit', '-q', '-m', message]);
    return git(['rev-parse', 'HEAD']);
  };
  const addItem = (id, src = goodChat) => {
    const target = join(dir, 'news', id);
    cpSync(src, target, { recursive: true });
    const meta = JSON.parse(readFileSync(join(target, 'news.json'), 'utf8'));
    writeFileSync(join(target, 'news.json'), JSON.stringify({ ...meta, id }, null, 2));
  };
  const publish = (out) => {
    const blob = git(['hash-object', '-w', join(out, 'v1', 'index.json')]);
    const v1 = git(['mktree'], `100644 blob ${blob}\tindex.json\n`);
    const top = git(['mktree'], `040000 tree ${v1}\tv1\n`);
    const dist = git(['commit-tree', top, '-m', 'dist']);
    git(['update-ref', 'refs/heads/news-dist', dist]);
  };
  const build = (rev, previous) => {
    const out = mkdtempSync(join(tmpdir(), 'news-out-'));
    outs.push(out);
    const args = [join(tools, 'build.mjs'), '--rev', rev, '--out', out];
    if (previous) args.push('--previous', previous);
    const result = spawnSync(process.execPath, args, {
      cwd: dir,
      encoding: 'utf8',
      env: { ...process.env, GITHUB_STEP_SUMMARY: '' },
    });
    const file = join(out, 'v1', 'index.json');
    const text = existsSync(file) ? readFileSync(file, 'utf8') : null;
    return {
      status: result.status,
      out,
      text,
      index: text && JSON.parse(text),
      log: result.stdout + result.stderr,
    };
  };
  const time = (rev) =>
    new Date(Number(git(['log', '-1', '--format=%ct', rev])) * 1000)
      .toISOString()
      .replace('.000Z', 'Z');
  const cleanup = () => {
    rmSync(dir, { recursive: true, force: true });
    for (const out of outs) rmSync(out, { recursive: true, force: true });
  };
  return { dir, git, commit, addItem, publish, build, time, cleanup };
}

const byId = (index) => Object.fromEntries(index.items.map((item) => [item.id, item]));

test('hash is stable across key order in news.json', () => {
  const base = mkdtempSync(join(tmpdir(), 'news-hash-'));
  try {
    const a = join(base, 'same-item');
    cpSync(goodChat, a, { recursive: true });
    const meta = JSON.parse(readFileSync(join(a, 'news.json'), 'utf8'));
    writeFileSync(join(a, 'news.json'), JSON.stringify({ ...meta, id: 'same-item' }));
    const hashA = loadItem(a, null).entry.hash;

    const reversed = {
      actions: [
        {
          label: { ru: 'На главную', en: 'Open Home' },
          style: 'primary',
          page: 'home',
          target: 'page',
          type: 'route',
          id: 'open-home',
        },
      ],
      media: [{ alt: { ru: 'Обложка', en: 'Cover preview' }, role: 'cover', path: 'media/cover.png' }],
      text: Object.fromEntries(Object.entries(meta.text).reverse()),
      style: { tone: 'feature', accent: 'sky' },
      publishedAt: meta.publishedAt,
      kind: 'chat',
      id: 'same-item',
    };
    writeFileSync(join(a, 'news.json'), JSON.stringify(reversed, null, 2));
    const hashB = loadItem(a, null).entry.hash;
    assert.equal(hashA, hashB);
  } finally {
    rmSync(base, { recursive: true, force: true });
  }
});

test('build publishes per-item revs, keeps previous broken items and applies exact and wildcard revokes', () => {
  const repo = createRepo();
  try {
    repo.addItem('alpha-news', goodChat);
    repo.addItem('beta-alert', goodBanner);
    writeFileSync(join(repo.dir, 'news', 'revoked.json'), '[]\n');
    const first = repo.commit('add news');

    const betaPath = join(repo.dir, 'news', 'beta-alert', 'news.json');
    const betaMeta = JSON.parse(readFileSync(betaPath, 'utf8'));
    betaMeta.text.en.title = 'Maintenance extended';
    writeFileSync(betaPath, JSON.stringify(betaMeta, null, 2));
    const second = repo.commit('update beta');

    const clean = repo.build(second);
    assert.equal(clean.status, 0, clean.log);
    assert.ok(!clean.text.includes('\n'));
    assert.deepEqual(Object.keys(clean.index), ['schema', 'generated', 'rev', 'items', 'revoked']);
    assert.equal(clean.index.schema, 1);
    assert.equal(clean.index.rev, second);
    assert.equal(clean.index.generated, repo.time(second));
    assert.match(clean.index.generated, ISO_TIME);
    assert.deepEqual(
      clean.index.items.map((item) => item.id),
      ['alpha-news', 'beta-alert'],
    );
    const { 'alpha-news': alpha, 'beta-alert': beta } = byId(clean.index);
    assert.equal(alpha.rev, first);
    assert.equal(beta.rev, second);
    assert.match(alpha.rev, GIT_REV);
    assert.match(alpha.hash, SHA256);
    assert.deepEqual(Object.keys(alpha.media[0]), [
      'path',
      'sha256',
      'size',
      'width',
      'height',
      'role',
      'alt',
    ]);
    assert.ok(!existsSync(join(clean.out, 'news')));
    assert.equal(
      readFileSync(join(clean.out, 'README.md'), 'utf8'),
      'Generated by .github/workflows/news.yml from main, do not edit.\n',
    );
    repo.publish(clean.out);

    writeFileSync(join(repo.dir, 'news', 'alpha-news', 'news.json'), '{"id":"alpha-news"}');
    const third = repo.commit('break alpha');
    const broken = repo.build(third, 'news-dist');
    assert.equal(broken.status, 3, broken.log);
    assert.deepEqual(byId(broken.index)['alpha-news'], alpha);

    const revoked = [{ id: 'beta-alert', hash: beta.hash, reason: 'ended' }];
    writeFileSync(join(repo.dir, 'news', 'revoked.json'), JSON.stringify(revoked));
    const fourth = repo.commit('revoke beta exact');
    const exactRevoked = repo.build(fourth, 'news-dist');
    assert.equal(exactRevoked.status, 3, exactRevoked.log);
    assert.deepEqual(
      exactRevoked.index.items.map((item) => item.id),
      ['alpha-news'],
    );
    assert.deepEqual(exactRevoked.index.revoked, [{ id: 'beta-alert', hash: beta.hash }]);

    revoked.push({ id: 'alpha-news', hash: '*', reason: 'pulled' });
    writeFileSync(join(repo.dir, 'news', 'revoked.json'), JSON.stringify(revoked));
    const fifth = repo.commit('revoke alpha wildcard');
    const wildRevoked = repo.build(fifth, 'news-dist');
    assert.equal(wildRevoked.status, 3, wildRevoked.log);
    assert.deepEqual(wildRevoked.index.items, []);
    assert.deepEqual(wildRevoked.index.revoked, [
      { id: 'beta-alert', hash: beta.hash },
      { id: 'alpha-news', hash: '*' },
    ]);
  } finally {
    repo.cleanup();
  }
});

test('build enforces the 1 MiB index size cap and rejects bad revoked.json', () => {
  const repo = createRepo();
  try {
    repo.addItem('alpha-news', goodBanner);
    writeFileSync(join(repo.dir, 'news', 'revoked.json'), '[{"id":"alpha-news"}]');
    const badRev = repo.commit('bad revoked');
    const badRes = repo.build(badRev);
    assert.equal(badRes.status, 1, badRes.log);
    assert.equal(badRes.text, null);

    writeFileSync(join(repo.dir, 'news', 'revoked.json'), '[]\n');
    const bigBody = 'x'.repeat(3900);
    for (let i = 0; i < 45; i++) {
      const id = `bulk-item-${String(i).padStart(3, '0')}`;
      const dir = join(repo.dir, 'news', id);
      mkdirSync(dir, { recursive: true });
      writeFileSync(
        join(dir, 'news.json'),
        JSON.stringify({
          id,
          kind: 'chat',
          publishedAt: '2026-12-01T10:00:00Z',
          text: {
            en: { title: id, body: bigBody },
            ru: { title: id, body: bigBody },
            tr: { title: id, body: bigBody },
            ko: { title: id, body: bigBody },
            pt: { title: id, body: bigBody },
            es: { title: id, body: bigBody },
            fr: { title: id, body: bigBody },
          },
        }),
      );
    }
    const bigRev = repo.commit('oversized catalog');
    const bigRes = repo.build(bigRev);
    assert.equal(bigRes.status, 1, bigRes.log);
    assert.equal(bigRes.text, null);
    assert.match(bigRes.log, /bigger than 1 MiB/);
  } finally {
    repo.cleanup();
  }
});

test('the real news/ folder passes check.mjs', () => {
  const worktreeRoot = resolve(tools, '..', '..');
  const result = spawnSync(process.execPath, [join(tools, 'check.mjs')], {
    cwd: worktreeRoot,
    encoding: 'utf8',
    env: { ...process.env, GITHUB_STEP_SUMMARY: '' },
  });
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /\d+ checked, 0 with errors/);
});
