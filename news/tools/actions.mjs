import {
  ACTION_ID,
  ENTITY_ID,
  HOST_ID,
  isCleanText,
  isHttpUrl,
  isObject,
  NEWS_ACTION_STYLES,
  NEWS_CLUSTERS,
  NEWS_LANGS,
  NEWS_LIBRARY_SECTIONS,
  NEWS_LIMITS,
  NEWS_PAGES,
  NEWS_PARAM_PAGES,
  NEWS_SETTINGS,
  NEWS_STAR_INTENTS,
  NEWS_THEME_MODES,
  PLAYLIST_URN,
  ROOM_CODE,
  TEXT_LIMITS,
  THEME_ID,
  THEME_RESERVED_IDS,
  TRACK_URN,
  USER_URN,
  UUID,
} from './rules.mjs';

const BASE_KEYS = ['id', 'style', 'label', 'type'];

function checkKeys(obj, allowed, bad) {
  for (const key of Object.keys(obj)) {
    if (!allowed.includes(key)) bad(key, 'is not a known key');
  }
}

function validateLabel(label, bad) {
  if (!isObject(label)) {
    bad('label', 'must be an object of languages');
    return null;
  }
  const langs = Object.keys(label);
  if (langs.length < 1 || langs.length > NEWS_LANGS.length) {
    bad('label', `needs 1-${NEWS_LANGS.length} languages`);
  }
  for (const lang of langs) {
    if (!NEWS_LANGS.includes(lang)) {
      bad(`label.${lang}`, 'is not a supported language');
    } else if (!isCleanText(label[lang], TEXT_LIMITS.label)) {
      bad(`label.${lang}`, `must be 1-${TEXT_LIMITS.label} plain characters`);
    }
  }
  return Object.fromEntries(
    NEWS_LANGS.filter((lang) => lang in label).map((lang) => [lang, label[lang]]),
  );
}

function validatePageParam(page, param, bad) {
  if (!NEWS_PARAM_PAGES.includes(page)) {
    if (param !== undefined) bad('param', `is not allowed for page "${page}"`);
    return;
  }
  if (typeof param !== 'string') {
    bad('param', `is required for page "${page}"`);
    return;
  }
  if (page === 'librarySection' && !NEWS_LIBRARY_SECTIONS.includes(param)) {
    bad('param', `must be one of ${NEWS_LIBRARY_SECTIONS.join(', ')}`);
  } else if (page === 'track' && !TRACK_URN.test(param)) {
    bad('param', 'must be a soundcloud track urn');
  } else if (page === 'playlist' && !PLAYLIST_URN.test(param)) {
    bad('param', 'must be a soundcloud playlist urn');
  } else if (page === 'user' && !USER_URN.test(param)) {
    bad('param', 'must be a soundcloud user urn');
  } else if ((page === 'artist' || page === 'album') && !ENTITY_ID.test(param)) {
    bad('param', `must be a valid ${page} id`);
  }
}

function validateRoute(action, base, bad) {
  const target = action.target;
  if (target === 'page') {
    checkKeys(action, [...BASE_KEYS, 'target', 'page', 'param'], bad);
    if (!NEWS_PAGES.includes(action.page)) {
      bad('page', `must be one of ${NEWS_PAGES.join(', ')}`);
    } else {
      validatePageParam(action.page, action.param, bad);
    }
    return { ...base, target, page: action.page, param: action.param };
  }
  if (target === 'setting') {
    checkKeys(action, [...BASE_KEYS, 'target', 'category', 'focus'], bad);
    if (!NEWS_SETTINGS.includes(action.category)) {
      bad('category', `must be one of ${NEWS_SETTINGS.join(', ')}`);
    }
    if (
      action.focus !== undefined &&
      !(typeof action.focus === 'string' && ENTITY_ID.test(action.focus))
    ) {
      bad('focus', 'must be a valid setting focus id');
    }
    return { ...base, target, category: action.category, focus: action.focus };
  }
  if (target === 'theme') {
    checkKeys(action, [...BASE_KEYS, 'target', 'themeId', 'mode'], bad);
    if (
      typeof action.themeId !== 'string' ||
      !THEME_ID.test(action.themeId) ||
      THEME_RESERVED_IDS.includes(action.themeId)
    ) {
      bad('themeId', 'must be a valid theme id');
    }
    if (action.mode !== undefined && !NEWS_THEME_MODES.includes(action.mode)) {
      bad('mode', `must be one of ${NEWS_THEME_MODES.join(', ')}`);
    }
    return { ...base, target, themeId: action.themeId, mode: action.mode };
  }
  if (target === 'star') {
    checkKeys(action, [...BASE_KEYS, 'target', 'intent', 'plan', 'offerId'], bad);
    if (action.intent !== undefined && !NEWS_STAR_INTENTS.includes(action.intent)) {
      bad('intent', `must be one of ${NEWS_STAR_INTENTS.join(', ')}`);
    }
    for (const key of ['plan', 'offerId']) {
      if (
        action[key] !== undefined &&
        !(typeof action[key] === 'string' && ENTITY_ID.test(action[key]))
      ) {
        bad(key, 'must be a valid identifier');
      }
    }
    return { ...base, target, intent: action.intent, plan: action.plan, offerId: action.offerId };
  }
  if (target === 'chat') {
    checkKeys(action, [...BASE_KEYS, 'target', 'chat'], bad);
    const chat = action.chat;
    if (chat === 'public' || chat === 'news') {
      return { ...base, target, chat };
    }
    if (isObject(chat)) {
      checkKeys(chat, ['id'], (key, rule) => bad(`chat.${key}`, rule));
      if (typeof chat.id !== 'string' || !UUID.test(chat.id)) {
        bad('chat.id', 'must be a lowercase UUID');
      }
      return { ...base, target, chat: { id: chat.id } };
    }
    bad('chat', 'must be "public", "news", or { id: "<uuid>" }');
    return base;
  }
  if (target === 'room') {
    checkKeys(action, [...BASE_KEYS, 'target', 'code', 'hostId', 'openList'], bad);
    const modes = ['code', 'hostId', 'openList'].filter((key) => action[key] !== undefined);
    if (modes.length !== 1) {
      bad('target', 'room route needs exactly one of code, hostId, or openList');
    }
    if (
      action.code !== undefined &&
      !(typeof action.code === 'string' && ROOM_CODE.test(action.code))
    ) {
      bad('code', 'must be a valid room code');
    }
    if (
      action.hostId !== undefined &&
      !(typeof action.hostId === 'string' && HOST_ID.test(action.hostId))
    ) {
      bad('hostId', 'must be a valid host id');
    }
    if (action.openList !== undefined && action.openList !== true) {
      bad('openList', 'must be true');
    }
    return { ...base, target, code: action.code, hostId: action.hostId, openList: action.openList };
  }
  bad('target', 'must be one of page, setting, theme, star, chat, room');
  return base;
}

function validatePlay(action, base, bad) {
  const media = action.media;
  if (media === 'track') {
    checkKeys(action, [...BASE_KEYS, 'media', 'urn'], bad);
    if (typeof action.urn !== 'string' || !TRACK_URN.test(action.urn)) {
      bad('urn', 'must be a soundcloud track urn');
    }
    return { ...base, media, urn: action.urn };
  }
  if (media === 'playlist') {
    checkKeys(action, [...BASE_KEYS, 'media', 'urn', 'shuffle'], bad);
    if (typeof action.urn !== 'string' || !PLAYLIST_URN.test(action.urn)) {
      bad('urn', 'must be a soundcloud playlist urn');
    }
    if (action.shuffle !== undefined && typeof action.shuffle !== 'boolean') {
      bad('shuffle', 'must be a boolean');
    }
    return { ...base, media, urn: action.urn, shuffle: action.shuffle };
  }
  if (media === 'album') {
    checkKeys(action, [...BASE_KEYS, 'media', 'albumId', 'shuffle'], bad);
    if (typeof action.albumId !== 'string' || !ENTITY_ID.test(action.albumId)) {
      bad('albumId', 'must be a valid album id');
    }
    if (action.shuffle !== undefined && typeof action.shuffle !== 'boolean') {
      bad('shuffle', 'must be a boolean');
    }
    return { ...base, media, albumId: action.albumId, shuffle: action.shuffle };
  }
  if (media === 'station') {
    checkKeys(action, [...BASE_KEYS, 'media', 'station'], bad);
    const station = action.station;
    if (station === 'home') return { ...base, media, station };
    if (isObject(station)) {
      const keys = Object.keys(station);
      if (keys.length !== 1) {
        bad('station', 'must be "home" or an object with one of cluster, similarUrn, artistId');
        return base;
      }
      const key = keys[0];
      if (key === 'cluster') {
        if (!NEWS_CLUSTERS.includes(station.cluster)) {
          bad('station.cluster', `must be one of ${NEWS_CLUSTERS.join(', ')}`);
        }
        return { ...base, media, station: { cluster: station.cluster } };
      }
      if (key === 'similarUrn') {
        if (typeof station.similarUrn !== 'string' || !TRACK_URN.test(station.similarUrn)) {
          bad('station.similarUrn', 'must be a soundcloud track urn');
        }
        return { ...base, media, station: { similarUrn: station.similarUrn } };
      }
      if (key === 'artistId') {
        if (typeof station.artistId !== 'string' || !ENTITY_ID.test(station.artistId)) {
          bad('station.artistId', 'must be a valid artist id');
        }
        return { ...base, media, station: { artistId: station.artistId } };
      }
      bad(`station.${key}`, 'is not a known key');
      return base;
    }
    bad('station', 'must be "home" or an object with cluster, similarUrn, or artistId');
    return base;
  }
  bad('media', 'must be one of track, playlist, album, station');
  return base;
}

export function validateActions(actions, kind, errors, at) {
  if (actions === undefined) return [];
  if (!Array.isArray(actions)) {
    errors.push(`${at}/news.json: actions must be an array`);
    return [];
  }
  const max =
    kind === 'banner' ? NEWS_LIMITS.actionsCountBanner : NEWS_LIMITS.actionsCountDefault;
  if (actions.length > max) {
    errors.push(`${at}/news.json: actions has ${actions.length} items, max is ${max} for ${kind}`);
  }
  const seen = new Set();
  const result = [];
  for (let i = 0; i < actions.length; i++) {
    const action = actions[i];
    const bad = (field, rule) => errors.push(`${at}/news.json: actions[${i}].${field} ${rule}`);
    if (!isObject(action)) {
      errors.push(`${at}/news.json: actions[${i}] must be an object`);
      continue;
    }
    if (typeof action.id !== 'string' || !ACTION_ID.test(action.id)) {
      bad('id', 'must be 1-32 characters of a-z, 0-9 and -');
    } else if (seen.has(action.id)) {
      bad('id', `is duplicated ("${action.id}")`);
    } else {
      seen.add(action.id);
    }
    if (action.style !== undefined && !NEWS_ACTION_STYLES.includes(action.style)) {
      bad('style', `must be one of ${NEWS_ACTION_STYLES.join(', ')}`);
    }
    const label = validateLabel(action.label, bad);
    const base = { id: action.id, style: action.style, label, type: action.type };
    if (action.type === 'link') {
      checkKeys(action, [...BASE_KEYS, 'url'], bad);
      if (!isHttpUrl(action.url)) bad('url', 'must be an http or https URL with a host');
      result.push({ ...base, url: action.url });
    } else if (action.type === 'route') {
      result.push(validateRoute(action, base, bad));
    } else if (action.type === 'play') {
      result.push(validatePlay(action, base, bad));
    } else {
      bad('type', 'must be one of link, route, play');
    }
  }
  return result;
}
