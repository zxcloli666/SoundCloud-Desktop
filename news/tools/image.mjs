function startsWith(bytes, offset, signature) {
  if (bytes.length < offset + signature.length) return false;
  for (let i = 0; i < signature.length; i++) {
    if (bytes[offset + i] !== signature.charCodeAt(i)) return false;
  }
  return true;
}

export function sniffImageType(bytes) {
  if (startsWith(bytes, 0, '\x89PNG\r\n\x1a\n')) return 'png';
  if (startsWith(bytes, 0, '\xff\xd8\xff')) return 'jpeg';
  if (startsWith(bytes, 0, 'GIF87a') || startsWith(bytes, 0, 'GIF89a')) return 'gif';
  if (startsWith(bytes, 0, 'RIFF') && startsWith(bytes, 8, 'WEBP')) return 'webp';
  if (
    startsWith(bytes, 4, 'ftyp') &&
    (startsWith(bytes, 8, 'avif') || startsWith(bytes, 8, 'avis'))
  ) {
    return 'avif';
  }
  return null;
}

const colorTableBytes = (flags) => (flags & 0x80 ? 3 << ((flags & 7) + 1) : 0);

const SIZE_READERS = {
  png(bytes, view) {
    if (bytes.length < 24 || !startsWith(bytes, 12, 'IHDR')) return null;
    return { width: view.getUint32(16), height: view.getUint32(20) };
  },

  webp(bytes, view) {
    if (startsWith(bytes, 12, 'VP8 ') && startsWith(bytes, 23, '\x9d\x01\x2a')) {
      return {
        width: view.getUint16(26, true) & 0x3fff,
        height: view.getUint16(28, true) & 0x3fff,
      };
    }
    if (startsWith(bytes, 12, 'VP8L') && bytes[20] === 0x2f) {
      const bits = view.getUint32(21, true);
      return { width: (bits & 0x3fff) + 1, height: ((bits >>> 14) & 0x3fff) + 1 };
    }
    if (startsWith(bytes, 12, 'VP8X') && bytes.length >= 30) {
      return {
        width: (view.getUint16(24, true) | (bytes[26] << 16)) + 1,
        height: (view.getUint16(27, true) | (bytes[29] << 16)) + 1,
      };
    }
    return null;
  },

  gif(bytes, view) {
    let width = view.getUint16(6, true);
    let height = view.getUint16(8, true);
    let at = 13 + colorTableBytes(bytes[10]);
    while (at < bytes.length && bytes[at] !== 0x3b) {
      if (bytes[at] === 0x2c) {
        width = Math.max(width, view.getUint16(at + 1, true) + view.getUint16(at + 5, true));
        height = Math.max(height, view.getUint16(at + 3, true) + view.getUint16(at + 7, true));
        at += 11 + colorTableBytes(bytes[at + 9]);
      } else if (bytes[at] === 0x21) {
        at += 2;
      } else {
        return null;
      }
      while (at < bytes.length && bytes[at] !== 0) at += bytes[at] + 1;
      at++;
    }
    return { width, height };
  },

  jpeg(bytes, view) {
    let at = 2;
    while (at + 9 <= bytes.length) {
      if (bytes[at] !== 0xff) return null;
      const marker = bytes[at + 1];
      if (marker === 0xff) {
        at++;
      } else if (marker >= 0xc0 && marker <= 0xcf && ![0xc4, 0xc8, 0xcc].includes(marker)) {
        return { width: view.getUint16(at + 7), height: view.getUint16(at + 5) };
      } else if (marker === 0x01 || (marker >= 0xd0 && marker <= 0xd8)) {
        at += 2;
      } else {
        const segLen = view.getUint16(at + 2);
        if (segLen < 2) return null;
        at += 2 + segLen;
      }
    }
    return null;
  },

  avif(bytes, view) {
    let width = 0;
    let height = 0;
    for (let at = 8; at + 16 <= bytes.length; at++) {
      if (!startsWith(bytes, at, 'ispe')) continue;
      width = Math.max(width, view.getUint32(at + 8));
      height = Math.max(height, view.getUint32(at + 12));
    }
    return { width, height };
  },
};

export function imageSize(bytes) {
  const type = sniffImageType(bytes);
  const read = type ? SIZE_READERS[type] : undefined;
  if (!read) return null;
  try {
    const size = read(bytes, new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength));
    return size && size.width > 0 && size.height > 0 ? size : null;
  } catch {
    return null;
  }
}
