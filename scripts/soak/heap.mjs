import { readFileSync } from 'node:fs';

function parseSnapshot(filePath) {
  const raw = JSON.parse(readFileSync(filePath, 'utf8'));
  const meta = raw.snapshot.meta;
  const nodeFields = meta.node_fields;
  const edgeFields = meta.edge_fields;
  const nodeStride = nodeFields.length;
  const edgeStride = edgeFields.length;
  const nodeTypes = meta.node_types[0];
  const edgeTypes = meta.edge_types[0];

  const fType = nodeFields.indexOf('type');
  const fName = nodeFields.indexOf('name');
  const fSelf = nodeFields.indexOf('self_size');
  const fEdgeCount = nodeFields.indexOf('edge_count');

  const eType = edgeFields.indexOf('type');
  const eName = edgeFields.indexOf('name_or_index');
  const eTo = edgeFields.indexOf('to_node');

  const nodes = raw.nodes;
  const edges = raw.edges;
  const strings = raw.strings;
  const nodeCount = nodes.length / nodeStride;

  return {
    nodes,
    edges,
    strings,
    nodeCount,
    nodeStride,
    edgeStride,
    nodeTypes,
    edgeTypes,
    fType,
    fName,
    fSelf,
    fEdgeCount,
    eType,
    eName,
    eTo,
  };
}

function isInterestingName(name) {
  return (
    name.startsWith('Detached ') ||
    name.includes('EventListener') ||
    name === 'TransitionEvent' ||
    name === 'HTMLDivElement' ||
    name === 'HTMLButtonElement' ||
    name === 'HTMLAudioElement' ||
    name === 'HTMLVideoElement' ||
    name === 'HTMLIFrameElement' ||
    name === 'AbortController' ||
    name === 'ResizeObserver' ||
    name === 'IntersectionObserver' ||
    name === 'MutationObserver'
  );
}

function summarizeSnapshot(snap) {
  const counts = new Map();
  const sizes = new Map();
  const nodeIndicesByName = new Map();

  for (let i = 0; i < snap.nodeCount; i++) {
    const off = i * snap.nodeStride;
    const name = snap.strings[snap.nodes[off + snap.fName]] || '';
    if (!isInterestingName(name)) continue;
    counts.set(name, (counts.get(name) || 0) + 1);
    sizes.set(name, (sizes.get(name) || 0) + snap.nodes[off + snap.fSelf]);
    let list = nodeIndicesByName.get(name);
    if (!list) {
      list = [];
      nodeIndicesByName.set(name, list);
    }
    if (list.length < 32) list.push(i);
  }
  return { counts, sizes, nodeIndicesByName };
}

function buildReverseEdges(snap) {
  const incoming = new Array(snap.nodeCount);
  let edgeOffset = 0;

  for (let i = 0; i < snap.nodeCount; i++) {
    const edgeCount = snap.nodes[i * snap.nodeStride + snap.fEdgeCount];
    for (let e = 0; e < edgeCount; e++) {
      const toOff = snap.edges[edgeOffset + snap.eTo];
      const toIdx = toOff / snap.nodeStride;
      const typeCode = snap.edges[edgeOffset + snap.eType];
      const nameOrIdx = snap.edges[edgeOffset + snap.eName];
      let list = incoming[toIdx];
      if (!list) {
        list = [];
        incoming[toIdx] = list;
      }
      if (list.length < 8) {
        list.push([i, typeCode, nameOrIdx]);
      }
      edgeOffset += snap.edgeStride;
    }
  }
  return incoming;
}

function edgeLabel(snap, typeCode, nameOrIdx) {
  const kind = snap.edgeTypes[typeCode] || 'prop';
  if (kind === 'element' || kind === 'hidden') return `[${nameOrIdx}]`;
  return snap.strings[nameOrIdx] || String(nameOrIdx);
}

function nodeLabel(snap, idx) {
  const off = idx * snap.nodeStride;
  const kind = snap.nodeTypes[snap.nodes[off + snap.fType]] || '';
  const name = snap.strings[snap.nodes[off + snap.fName]] || '(anon)';
  return kind === 'synthetic' ? name : `${name} (${kind})`;
}

function findRetainerPath(snap, incoming, startIdx, maxDepth = 7) {
  const visited = new Set([startIdx]);
  const parent = new Map();
  const queue = [[startIdx, 0]];

  while (queue.length > 0) {
    const [cur, depth] = queue.shift();
    if (depth >= maxDepth) continue;
    const refs = incoming[cur];
    if (!refs) continue;
    for (const [fromIdx, typeCode, nameOrIdx] of refs) {
      if (visited.has(fromIdx)) continue;
      visited.add(fromIdx);
      parent.set(fromIdx, { next: cur, edge: edgeLabel(snap, typeCode, nameOrIdx) });
      const off = fromIdx * snap.nodeStride;
      const kind = snap.nodeTypes[snap.nodes[off + snap.fType]];
      const name = snap.strings[snap.nodes[off + snap.fName]] || '';
      if (fromIdx === 0 || kind === 'synthetic' || name === 'Window' || name === '(GC roots)') {
        const parts = [nodeLabel(snap, fromIdx)];
        let walk = fromIdx;
        while (parent.has(walk)) {
          const step = parent.get(walk);
          parts.push(`.${step.edge} -> ${nodeLabel(snap, step.next)}`);
          walk = step.next;
        }
        return parts.join(' ');
      }
      queue.push([fromIdx, depth + 1]);
    }
  }
  return '(no short path to root within depth 7)';
}

export function diffHeapSnapshots(beforePath, afterPath) {
  const before = parseSnapshot(beforePath);
  const after = parseSnapshot(afterPath);
  const sumA = summarizeSnapshot(before);
  const sumB = summarizeSnapshot(after);

  const grown = [];
  for (const [name, countB] of sumB.counts) {
    const countA = sumA.counts.get(name) || 0;
    const deltaCount = countB - countA;
    if (deltaCount <= 0) continue;
    const bytesA = sumA.sizes.get(name) || 0;
    const bytesB = sumB.sizes.get(name) || 0;
    grown.push({
      name,
      beforeCount: countA,
      afterCount: countB,
      deltaCount,
      deltaBytes: bytesB - bytesA,
    });
  }
  grown.sort((a, b) => b.deltaCount - a.deltaCount);

  const top = grown.slice(0, 20);
  const incoming = top.length > 0 ? buildReverseEdges(after) : [];

  const report = top.map((item) => {
    const samples = sumB.nodeIndicesByName.get(item.name) || [];
    const paths = [];
    for (const idx of samples.slice(0, 3)) {
      const p = findRetainerPath(after, incoming, idx);
      if (!paths.includes(p)) paths.push(p);
    }
    return { ...item, retainers: paths };
  });

  const lines = [];
  lines.push(`Heap diff: ${beforePath} -> ${afterPath}`);
  if (report.length === 0) {
    lines.push('No growth in Detached DOM trees, EventListeners, or observers.');
  } else {
    for (const entry of report) {
      lines.push(
        `+ ${entry.name}: ${entry.beforeCount} -> ${entry.afterCount} (+${entry.deltaCount}, +${entry.deltaBytes} B)`,
      );
      for (const path of entry.retainers) {
        lines.push(`    retainer: ${path}`);
      }
    }
  }
  return { grown: report, text: lines.join('\n') };
}
