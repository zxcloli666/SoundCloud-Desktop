use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use crate::ui_settings::search_text::{similarity, swap_layout, tokenize};

const LAYOUT_PENALTY: f64 = 0.9;
const FIELD_BONUS: f64 = 0.5;
const PRECISION_FLOOR: f64 = 0.6;
const MIN_MATCHED_MASS: f64 = 0.3;
const CUT_BELOW_TOP: f64 = 0.3;
const UNKNOWN_WORD_WEIGHT: f64 = 0.15;
const STRONG_MATCH: f64 = 0.75;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FieldKind {
    Title,
    Phrase,
    Option,
    Desc,
    Context,
}

impl FieldKind {
    fn weight(self) -> f64 {
        match self {
            Self::Title => 1.0,
            Self::Phrase => 0.9,
            Self::Option => 0.6,
            Self::Desc => 0.5,
            Self::Context => 0.25,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SearchField {
    pub kind: FieldKind,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct SearchDoc {
    pub id: String,
    pub fields: Vec<SearchField>,
}

#[derive(Debug, Clone)]
pub struct RawHit {
    pub id: String,
    pub kind: FieldKind,
    pub text: String,
}

#[derive(Clone, Copy)]
struct Posting {
    doc: usize,
    field: usize,
}

#[derive(Clone)]
struct WordMatch {
    words: Vec<(String, f64)>,
    idf: f64,
    best_sim: f64,
}

struct Scored {
    doc: usize,
    field: usize,
    score: f64,
}

pub struct SearchIndex {
    docs: Vec<SearchDoc>,
    field_lengths: Vec<Vec<usize>>,
    postings: HashMap<String, Vec<Posting>>,
    idf: HashMap<String, f64>,
    unknown_idf: f64,
    matched: Mutex<HashMap<String, WordMatch>>,
}

impl SearchIndex {
    pub fn build(docs: Vec<SearchDoc>) -> Self {
        let mut postings: HashMap<String, Vec<Posting>> = HashMap::new();
        let mut df: HashMap<String, usize> = HashMap::new();
        let mut field_lengths = Vec::with_capacity(docs.len());

        for (doc_idx, doc) in docs.iter().enumerate() {
            let mut in_doc = HashSet::new();
            let mut lengths = Vec::with_capacity(doc.fields.len());
            for (field_idx, field) in doc.fields.iter().enumerate() {
                let tokens = tokenize(&field.text);
                lengths.push(tokens.len());
                for token in tokens.into_iter().collect::<HashSet<_>>() {
                    postings.entry(token.clone()).or_default().push(Posting {
                        doc: doc_idx,
                        field: field_idx,
                    });
                    in_doc.insert(token);
                }
            }
            field_lengths.push(lengths);
            for token in in_doc {
                *df.entry(token).or_insert(0) += 1;
            }
        }

        let idf = df
            .into_iter()
            .map(|(k, c)| (k, rarity(docs.len(), c)))
            .collect();
        Self {
            unknown_idf: rarity(docs.len(), 0) * UNKNOWN_WORD_WEIGHT,
            docs,
            field_lengths,
            postings,
            idf,
            matched: Mutex::new(HashMap::new()),
        }
    }

    pub fn search(&self, query: &str, limit: usize) -> Vec<RawHit> {
        let mut variants = vec![(query.to_owned(), 1.0_f64)];
        let swapped = swap_layout(query);
        if swapped != query.to_lowercase() {
            variants.push((swapped, LAYOUT_PENALTY));
        }

        let results: Vec<(f64, f64, Vec<Scored>)> = variants
            .into_iter()
            .map(|(text, pen)| {
                let (known, scored) = self.score_docs(&tokenize(&text));
                (pen, known, scored)
            })
            .collect();
        let most_known = results.iter().map(|r| r.1).fold(0.0_f64, f64::max);

        let mut best: HashMap<usize, Scored> = HashMap::new();
        for (pen, known, list) in results {
            if known < most_known {
                continue;
            }
            for item in list {
                let score = item.score * pen;
                if best.get(&item.doc).is_none_or(|e| score > e.score) {
                    best.insert(item.doc, Scored { score, ..item });
                }
            }
        }
        let mut ranked: Vec<Scored> = best.into_values().collect();
        ranked.sort_by(|a, b| b.score.total_cmp(&a.score).then_with(|| a.doc.cmp(&b.doc)));
        let Some(top) = ranked.first() else {
            return Vec::new();
        };
        let floor = top.score * CUT_BELOW_TOP;
        ranked
            .into_iter()
            .filter(|i| i.score >= floor)
            .take(limit)
            .map(|i| {
                let doc = &self.docs[i.doc];
                let f = &doc.fields[i.field];
                RawHit {
                    id: doc.id.clone(),
                    kind: f.kind,
                    text: f.text.clone(),
                }
            })
            .collect()
    }

    fn score_docs(&self, tokens: &[String]) -> (f64, Vec<Scored>) {
        if tokens.is_empty() {
            return (0.0, Vec::new());
        }
        let matches: Vec<WordMatch> = tokens.iter().map(|t| self.match_words(t)).collect();
        let known = matches
            .iter()
            .filter(|m| m.best_sim >= STRONG_MATCH)
            .count() as f64
            / tokens.len() as f64;
        let total: f64 = matches.iter().map(|m| m.idf).sum();
        if total <= 0.0 {
            return (known, Vec::new());
        }

        let mut per_doc: HashMap<usize, HashMap<usize, Vec<f64>>> = HashMap::new();
        for (idx, m) in matches.iter().enumerate() {
            for (word, sim) in &m.words {
                for p in self.postings.get(word).into_iter().flatten() {
                    let sims = per_doc
                        .entry(p.doc)
                        .or_default()
                        .entry(p.field)
                        .or_insert_with(|| vec![0.0; tokens.len()]);
                    sims[idx] = sims[idx].max(*sim);
                }
            }
        }

        let mut scored = Vec::new();
        for (doc_idx, fields) in per_doc {
            if let Some(hit) = self.score_doc(doc_idx, &fields, &matches, total) {
                scored.push(hit);
            }
        }
        (known, scored)
    }

    fn score_doc(
        &self,
        doc_idx: usize,
        fields: &HashMap<usize, Vec<f64>>,
        matches: &[WordMatch],
        total: f64,
    ) -> Option<Scored> {
        let doc_fields = &self.docs[doc_idx].fields;
        let (mut base, mut mass) = (0.0, 0.0);
        for (idx, m) in matches.iter().enumerate() {
            let (mut weighted, mut solid) = (0.0_f64, 0.0_f64);
            for (&f_idx, sims) in fields {
                let kind = doc_fields[f_idx].kind;
                weighted = weighted.max(sims[idx] * kind.weight());
                if kind != FieldKind::Context {
                    solid = solid.max(sims[idx]);
                }
            }
            base += m.idf * weighted;
            if solid > 0.0 {
                mass += m.idf;
            }
        }
        if mass < total * MIN_MATCHED_MASS {
            return None;
        }
        let (mut best_cov, mut best_contrib, mut best_field) = (0.0_f64, -1.0_f64, None);
        for (&f_idx, sims) in fields {
            let kind = doc_fields[f_idx].kind;
            if kind == FieldKind::Context {
                continue;
            }
            let covered: f64 = sims
                .iter()
                .enumerate()
                .map(|(i, &s)| matches[i].idf * s)
                .sum();
            let contrib = covered * kind.weight();
            if contrib > best_contrib {
                best_contrib = contrib;
                best_field = Some(f_idx);
            }
            let matched = sims.iter().filter(|&&s| s > 0.0).count();
            let prec = (matched as f64 / self.field_lengths[doc_idx][f_idx].max(1) as f64).min(1.0);
            let sharp = PRECISION_FLOOR + (1.0 - PRECISION_FLOOR) * prec;
            best_cov = best_cov.max((covered / total) * kind.weight() * sharp);
        }
        best_field.map(|field| Scored {
            doc: doc_idx,
            field,
            score: base / total + FIELD_BONUS * best_cov,
        })
    }

    fn match_words(&self, token: &str) -> WordMatch {
        if let Ok(guard) = self.matched.lock()
            && let Some(known) = guard.get(token)
        {
            return known.clone();
        }
        let mut words = Vec::new();
        let (mut best_sim, mut idf) = (0.0_f64, self.unknown_idf);
        for word in self.postings.keys() {
            let sim = similarity(token, word);
            if sim > 0.0 {
                words.push((word.clone(), sim));
                if sim > best_sim {
                    best_sim = sim;
                    idf = self.idf.get(word).copied().unwrap_or(idf);
                }
            }
        }
        let found = WordMatch {
            words,
            idf,
            best_sim,
        };
        if let Ok(mut guard) = self.matched.lock() {
            guard.insert(token.to_owned(), found.clone());
        }
        found
    }
}

fn rarity(doc_count: usize, with_token: usize) -> f64 {
    let (n, df) = (doc_count as f64, with_token as f64);
    (1.0 + (n - df + 0.5) / (df + 0.5)).ln()
}
