//! What a note may cite in a facts file, and what each citation stands for (SPEC §6.1).

use std::collections::{BTreeMap, BTreeSet};

use crate::facts::Facts;
use crate::markdown::escape;
use crate::{Delivery, ObjectId};

/// One citable thing: whether it is deployed, and the escaped texts a note may quote while
/// citing it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Entry {
    deployed: bool,
    texts: BTreeSet<String>,
}

/// The citable set of a facts file: its commit items, the range's ends and merge base, its
/// tasks and its decisions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Citable {
    commits: BTreeMap<ObjectId, Entry>,
    tasks: BTreeMap<String, Entry>,
    decisions: BTreeMap<String, Entry>,
}

/// What a citation names, or why it names nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resolved {
    /// A commit in the citable set.
    Commit(ObjectId),
    /// A task item.
    Task(String),
    /// A decision item.
    Decision(String),
    /// Nothing in the facts has this id.
    Unknown,
    /// A commit prefix that matches several commits.
    Ambiguous(usize),
}

/// Entries by id; two entries for one id (which facts arz writes never hold) keep both texts and
/// are deployed only when both are.
fn keyed(entries: impl Iterator<Item = (String, Entry)>) -> BTreeMap<String, Entry> {
    entries.fold(BTreeMap::new(), |mut map, (id, entry)| {
        match map.get_mut(&id) {
            Some(existing) => {
                let existing: &mut Entry = existing;
                existing.deployed &= entry.deployed;
                existing.texts.extend(entry.texts);
            }
            None => {
                map.insert(id, entry);
            }
        }
        map
    })
}

impl Citable {
    /// The citable set of `facts`. A commit item, a range end and the merge base carry their
    /// texts; a migration, contract change or consumer action is quoted through the commits it
    /// names, or through the to-commit when it names none. A task is deployed when it has
    /// commits in the facts and all are; a decision when the commit that added it is.
    #[must_use]
    pub fn of<'a>(facts: &'a Facts) -> Self {
        // Two items for one commit (which facts arz writes never hold) count as the lesser.
        let delivery: BTreeMap<&ObjectId, Delivery> =
            facts
                .kinds
                .commits
                .items
                .iter()
                .fold(BTreeMap::new(), |mut map, item| {
                    let merged = map
                        .get(&item.id)
                        .map_or(item.delivery, |seen: &Delivery| seen.meet(item.delivery));
                    map.insert(&item.id, merged);
                    map
                });
        let deployed = |id: &ObjectId| delivery.get(id).is_some_and(|d| d.is_deployed());
        let mut commits: BTreeMap<ObjectId, Entry> = BTreeMap::new();
        let mut add = |id: &ObjectId, texts: &[Option<&str>]| {
            let entry = commits.entry(id.clone()).or_insert_with(|| Entry {
                deployed: deployed(id),
                texts: BTreeSet::new(),
            });
            entry
                .texts
                .extend(texts.iter().flatten().map(|text| escape(text)));
        };
        let component = Some(facts.component.name.as_str());
        add(
            &facts.range.from.commit,
            &[Some(&facts.range.from.reference), component],
        );
        add(
            &facts.range.to.commit,
            &[Some(&facts.range.to.reference), component],
        );
        if let Some(base) = &facts.range.merge_base {
            add(base, &[]);
        }
        for item in &facts.kinds.commits.items {
            add(
                &item.id,
                &[
                    Some(&item.summary),
                    item.body.as_deref(),
                    item.kind.as_deref(),
                    item.scope.as_deref(),
                    item.breaking_note.as_deref(),
                    item.group.as_deref(),
                ],
            );
        }
        let to = &facts.range.to.commit;
        let through = |ids: Vec<&'a ObjectId>| if ids.is_empty() { vec![to] } else { ids };
        for item in &facts.kinds.migrations.items {
            for id in through(item.commit.iter().collect()) {
                add(id, &[Some(&item.path)]);
            }
        }
        for item in &facts.kinds.contract.items {
            for id in through(item.commits.iter().collect()) {
                add(
                    id,
                    &[Some(&item.id), item.operation.as_deref(), Some(&item.text)],
                );
            }
        }
        for item in &facts.kinds.consumers.items {
            let paths: Vec<Option<&str>> = item.paths.iter().map(|p| Some(p.as_str())).collect();
            for id in through(item.commits.iter().collect()) {
                add(id, &[Some(&item.hint), Some(&item.action)]);
                add(id, &paths);
            }
        }
        let tasks = keyed(facts.kinds.tasks.items.iter().map(|task| {
            let entry = Entry {
                // The meet of its commits' delivery (docs/algebra.md); a commit not in the facts
                // counts as committed, and a task with no commits backs no claim.
                deployed: task
                    .commits
                    .iter()
                    .map(|id| delivery.get(id).copied().unwrap_or(Delivery::Committed))
                    .reduce(Delivery::meet)
                    .is_some_and(Delivery::is_deployed),
                texts: [&task.title, &task.status, &task.final_summary]
                    .into_iter()
                    .flatten()
                    .map(|text| escape(text))
                    .collect(),
            };
            (task.id.clone(), entry)
        }));
        let decisions = keyed(facts.kinds.decisions.items.iter().map(|decision| {
            let entry = Entry {
                deployed: decision.commit.as_ref().is_some_and(deployed),
                texts: [escape(&decision.title), escape(&decision.status)].into(),
            };
            (decision.id.clone(), entry)
        }));
        Self {
            commits,
            tasks,
            decisions,
        }
    }

    /// What `citation`, the content of `[…]`, names: an exact task or decision id, a full
    /// commit id, or a commit prefix of at least seven hex digits that matches exactly one
    /// commit.
    #[must_use]
    pub fn resolve(&self, citation: &str) -> Resolved {
        if self.tasks.contains_key(citation) {
            return Resolved::Task(citation.to_owned());
        }
        if self.decisions.contains_key(citation) {
            return Resolved::Decision(citation.to_owned());
        }
        if let Some((id, _)) = self.commits.iter().find(|(id, _)| id.as_str() == citation) {
            return Resolved::Commit(id.clone());
        }
        let matching: Vec<&ObjectId> = if citation.len() >= 7 {
            self.commits
                .keys()
                .filter(|id| id.as_str().starts_with(citation))
                .collect()
        } else {
            Vec::new()
        };
        match matching.as_slice() {
            [] => Resolved::Unknown,
            [only] => Resolved::Commit((*only).clone()),
            several => Resolved::Ambiguous(several.len()),
        }
    }

    /// Whether what `resolved` names is deployed.
    #[must_use]
    pub fn is_deployed(&self, resolved: &Resolved) -> bool {
        self.entry(resolved).is_some_and(|entry| entry.deployed)
    }

    /// Whether `quoted`, a quoted span as written, is the escaped text of what `resolved`
    /// names.
    #[must_use]
    pub fn quotes(&self, resolved: &Resolved, quoted: &str) -> bool {
        self.entry(resolved)
            .is_some_and(|entry| entry.texts.contains(quoted))
    }

    fn entry(&self, resolved: &Resolved) -> Option<&Entry> {
        match resolved {
            Resolved::Commit(id) => self.commits.get(id),
            Resolved::Task(id) => self.tasks.get(id),
            Resolved::Decision(id) => self.decisions.get(id),
            Resolved::Unknown | Resolved::Ambiguous(_) => None,
        }
    }

    /// How a renderer cites commit `id`: its shortest prefix of at least seven digits that no
    /// other citable commit shares, or the full id when every prefix is shared.
    #[must_use]
    pub fn commit_citation(&self, id: &ObjectId) -> String {
        let full = id.as_str();
        (7..full.len())
            .filter_map(|length| full.get(..length))
            .find(|prefix| {
                self.commits
                    .keys()
                    .filter(|other| other.as_str().starts_with(prefix))
                    .count()
                    == 1
            })
            .unwrap_or(full)
            .to_owned()
    }
}
