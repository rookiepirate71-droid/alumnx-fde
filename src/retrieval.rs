//! Local, bounded retrieval. No provider call and no user data in the index.
use super::{FACTS, Fact};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::LazyLock,
};

const LIMIT: usize = 5;

// Normalize vocabulary, not intents: only the model may choose a tool.
fn terms(text: &str) -> Vec<String> {
    let lower = text.to_lowercase();
    lower
        .split(|c: char| !c.is_alphanumeric())
        .filter_map(|w| {
            let word = match w {
                "a" | "after" | "an" | "and" | "are" | "as" | "at" | "be" | "by" | "can"
                | "could" | "do" | "does" | "each" | "for" | "from" | "give" | "have" | "how"
                | "i" | "in" | "including" | "is" | "it" | "its" | "me" | "much" | "my" | "of"
                | "on" | "or" | "please" | "s" | "should" | "tell" | "that" | "the" | "their"
                | "there" | "this" | "to" | "what" | "when" | "where" | "which" | "why" | "who"
                | "will" | "with" | "would" | "you" | "your" | "alumnx" | "ai" | "about" | "" => {
                    return None;
                }
                "fees" | "cost" | "costs" | "price" | "pricing" | "tuition" => "fee",
                "eligible" => "eligibility",
                "plans" => "plan",
                "dates" => "date",
                "results" => "result",
                "programs" | "programme" | "programmes" | "course" => "program",
                "classes" => "class",
                "timings" | "times" => "timing",
                "founder" | "founded" => "founder",
                "guaranteed" | "guarantees" => "guarantee",
                "engineers" => "engineer",
                "weeks" => "week",
                "sessions" => "session",
                "starts" | "starting" | "begins" | "begin" => "start",
                "submission" | "submitting" => "submit",
                _ => w,
            };
            Some(word.to_owned())
        })
        .collect()
}

struct Document {
    fact: &'static Fact,
    tf: BTreeMap<String, usize>,
    length: usize,
    title: Vec<String>,
}

struct Index {
    docs: Vec<Document>,
    idf: BTreeMap<String, f64>,
    average: f64,
}

static INDEX: LazyLock<Index> = LazyLock::new(|| {
    let mut df = BTreeMap::new();
    let mut docs = Vec::new();
    let mut total = 0;
    for fact in FACTS.iter() {
        let mut words = terms(&fact.answer);
        words.extend(terms(&fact.id));
        words.extend(terms(&fact.aliases));
        // Title matches carry more weight than incidental mentions in an answer.
        words.extend(terms(&fact.title));
        words.extend(terms(&fact.title));
        let length = words.len();
        total += length;
        let mut tf = BTreeMap::new();
        for word in words {
            *tf.entry(word).or_default() += 1;
        }
        for word in tf.keys() {
            *df.entry(word.clone()).or_insert(0usize) += 1;
        }
        docs.push(Document {
            fact,
            tf,
            length,
            title: terms(&fact.title),
        });
    }
    let n = docs.len() as f64;
    let idf = df
        .into_iter()
        .map(|(word, count)| (word, ((n + 1.0) / (count as f64 + 0.5)).ln()))
        .collect();
    Index {
        docs,
        idf,
        average: total as f64 / n,
    }
});

/// Never forward earlier answer text as a second, unbounded source of KB passages.
pub(super) fn follow_up(state: &Value) -> &str {
    let latest = state["latest"].as_str().unwrap_or_default().to_lowercase();
    let referential = latest.split_whitespace().any(|word| {
        matches!(
            word.trim_matches(|c: char| !c.is_alphabetic()),
            "it" | "its" | "that" | "those" | "they" | "them" | "their"
        )
    }) || latest.starts_with("and ")
        || latest.starts_with("what about ");
    if !referential {
        return "";
    }
    state["previous"]
        .as_array()
        .and_then(|turns| turns.last())
        .and_then(|turn| turn["asked"].as_str())
        .unwrap_or_default()
}

pub(super) fn retrieve(question: &str, previous: &str) -> Vec<&'static Fact> {
    let mut query: BTreeSet<_> = terms(question).into_iter().collect();
    let normalized = question.to_lowercase();
    if query.is_empty() && normalized.contains("alumnx") {
        query.insert("overview".into());
    }
    if query.is_empty() && normalized.contains("how much") {
        query.insert("fee".into());
    }
    if !query.iter().any(|w| w.chars().any(char::is_alphabetic)) {
        return vec![];
    }
    // A named, unsupported course must not get a fee just because “course” and “fee” overlap.
    let unknown = query.iter().filter(|w| !INDEX.idf.contains_key(*w)).count();
    if unknown >= 2 && unknown * 2 >= query.len() {
        return vec![];
    }
    let prior: BTreeSet<_> = terms(previous)
        .into_iter()
        .filter(|s| !query.contains(s))
        .collect();
    let mut ranked = Vec::new();
    let mut contextual = false;
    for doc in &INDEX.docs {
        // BM25 (k1 = 1.2, b = 0.75). History can break ties, never qualify a passage alone.
        let norm = 1.2 * (0.25 + 0.75 * doc.length as f64 / INDEX.average);
        let weight = |term: &String| {
            let tf = doc.tf.get(term).copied().unwrap_or(0) as f64;
            INDEX.idf.get(term).copied().unwrap_or(0.0) * tf * 2.2 / (tf + norm)
        };
        let hits = query.iter().filter(|t| doc.tf.contains_key(*t)).count();
        let heading_hit = doc.title.iter().any(|w| query.contains(w));
        if unknown > 0 && hits < 3 && !heading_hit && !query.contains(&doc.fact.id) {
            continue;
        }
        if hits == 0 || (hits == 1 && query.len() > 1) || hits * 3 < query.len() {
            continue;
        }
        let score =
            query.iter().map(weight).sum::<f64>() + 0.65 * prior.iter().map(weight).sum::<f64>();
        let linked = prior.iter().any(|t| doc.tf.contains_key(t));
        contextual |= linked;
        ranked.push((score, doc.fact, linked, hits));
    }
    if contextual {
        ranked.retain(|item| item.2);
    }
    // Prefer complete query coverage over generic topic mentions.
    if ranked.iter().any(|x| x.3 == query.len()) {
        ranked.retain(|x| x.3 == query.len());
    }
    ranked.sort_by(|a, b| b.0.total_cmp(&a.0));
    let floor = ranked.first().map_or(0.0, |(best, _, _, _)| best * 0.60);
    ranked
        .into_iter()
        .take(LIMIT)
        .take_while(|(score, _, _, _)| *score >= floor)
        .map(|(_, f, _, _)| f)
        .collect()
}
