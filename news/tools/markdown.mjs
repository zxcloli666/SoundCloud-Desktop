import { isHttpUrl } from './rules.mjs';

const RAW_HTML = /<(?:!--|![A-Za-z]|\/?[A-Za-z][A-Za-z0-9:-]*(?:\s|\/|>|$)|[A-Za-z][A-Za-z0-9+.-]*:[^\s>]+>)/;
const IMAGE_MD = /!\[[^\]]*\]\s*[([]/;
const REF_DEF = /^\s{0,3}\[[^\]]+\]:\s*\S/;
const TABLE_SEP = /^\s*(?:\|\s*:?-{3,}:?\s*\|\s*|\|?\s*:?-{3,}:?\s*(?:\|\s*:?-{3,}:?\s*)+\|?)\s*$/;
const BAD_HEADING = /^(?:#|#{4,})\s/;

function stripInlineCode(line) {
  let out = '';
  let i = 0;
  while (i < line.length) {
    if (line[i] !== '`') {
      out += line[i++];
      continue;
    }
    let ticks = 0;
    while (i + ticks < line.length && line[i + ticks] === '`') ticks++;
    const fence = '`'.repeat(ticks);
    const close = line.indexOf(fence, i + ticks);
    if (close === -1) {
      out += fence;
      i += ticks;
    } else {
      i = close + ticks;
    }
  }
  return out;
}

function scanLinks(line, errors) {
  let i = 0;
  while (i < line.length) {
    if (line[i] === '\\') {
      i += 2;
      continue;
    }
    if (line[i] !== '[' || line[i - 1] === '!') {
      i++;
      continue;
    }
    let closeBracket = i + 1;
    while (closeBracket < line.length && line[closeBracket] !== ']') {
      if (line[closeBracket] === '\\') closeBracket += 2;
      else closeBracket++;
    }
    if (closeBracket >= line.length || line[closeBracket + 1] !== '(') {
      i++;
      continue;
    }
    const label = line.slice(i + 1, closeBracket);
    let depth = 1;
    let end = closeBracket + 2;
    while (end < line.length && depth > 0) {
      if (line[end] === '\\') {
        end += 2;
        continue;
      }
      if (line[end] === '(') depth++;
      else if (line[end] === ')') depth--;
      end++;
    }
    if (depth !== 0) {
      i = closeBracket + 1;
      continue;
    }
    const target = line.slice(closeBracket + 2, end - 1);
    if (label.trim().length === 0) {
      errors.push('markdown link label must not be empty');
    } else if (!isHttpUrl(target)) {
      errors.push(`markdown link "${target}" must use http or https with a host`);
    }
    i = end;
  }
}

export function inspectMarkdown(body) {
  const errors = [];
  const lines = body.split('\n');
  let hasTable = false;
  let hasHtml = false;
  let hasImage = false;
  let hasBadHeading = false;
  let hasRefDef = false;

  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    if (!hasBadHeading && BAD_HEADING.test(line)) {
      hasBadHeading = true;
      errors.push('only ## and ### headings are allowed');
    }
    if (!hasTable && i + 1 < lines.length && line.includes('|') && TABLE_SEP.test(lines[i + 1])) {
      hasTable = true;
      errors.push('markdown tables are not allowed');
    }
    const plain = stripInlineCode(line);
    if (!hasRefDef && REF_DEF.test(plain)) {
      hasRefDef = true;
      errors.push('reference-style markdown links are not allowed');
    }
    if (!hasImage && IMAGE_MD.test(plain)) {
      hasImage = true;
      errors.push('markdown images are not allowed; use media[] instead');
    }
    if (!hasHtml && RAW_HTML.test(plain)) {
      hasHtml = true;
      errors.push('raw HTML is not allowed in body');
    }
    scanLinks(plain, errors);
  }
  return errors;
}
