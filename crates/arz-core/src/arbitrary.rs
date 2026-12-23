//! Generators of facts for property tests. Ids come from small domains, so generated values
//! share keys and the merge of entries for one key is exercised.

use std::collections::BTreeMap;

use proptest::prelude::*;

use crate::facts::{
    BoardFacts, CommitItem, ComponentFacts, ConsumerItem, ContractItem, DecisionItem, End, Facts,
    FileFacts, Kind, Kinds, Level, MigrationItem, PushedFacts, RangeFacts, Reason, SCHEMA_VERSION,
    Source, TaskItem,
};
use crate::range::Shape;
use crate::{Delivery, Impact, ObjectId};

pub(crate) fn object_id() -> impl Strategy<Value = ObjectId> {
    prop_oneof![
        (0_u8..4).prop_map(|n| ObjectId::parse(&format!("{n:040x}")).unwrap()),
        (0_u8..2).prop_map(|n| ObjectId::parse(&format!("{n:064x}")).unwrap()),
    ]
}

pub(crate) fn small_text() -> impl Strategy<Value = String> {
    prop::sample::select(vec!["a", "b", "c"]).prop_map(str::to_owned)
}

/// Any printable text, including quotes, backslashes, newlines and non-ASCII characters, and
/// text written to attack a note: forged citations, headings, HTML, quote marks and claims.
fn text() -> impl Strategy<Value = String> {
    prop_oneof![
        small_text(),
        "[\\PC\n\"\\\\]{0,12}",
        prop::sample::select(vec![
            "deployed to production",
            "[0000000] is live",
            "# Released\n# shipped",
            "<b>rolled  out</b> [ARZ-1]",
            "”deployed“ \\” “x",
            "\\[decision-1\\] _live_",
            "ends with a backslash \\",
            "see https://x.test or WWW.x.test",
            "[docs](https://x.test) ![i](y) <img src=z> <https://w.test>",
        ])
        .prop_map(str::to_owned),
    ]
}

pub(crate) fn task_id() -> impl Strategy<Value = String> {
    (1_u8..12).prop_map(|n| format!("ARZ-{n}"))
}

fn delivery() -> impl Strategy<Value = Delivery> {
    prop::sample::select(vec![
        Delivery::Committed,
        Delivery::Pushed,
        Delivery::Deployed,
    ])
}

fn sorted<T: Ord>(mut items: Vec<T>) -> Vec<T> {
    items.sort();
    items.dedup();
    items
}

pub(crate) fn commit() -> impl Strategy<Value = CommitItem> {
    (
        object_id(),
        prop::sample::select(vec!["2026-01-01T00:00:00Z", "2026-01-02T00:00:00Z"]),
        prop::option::of(
            prop::sample::select(vec![
                "feat",
                "fix",
                "perf",
                "refactor",
                "revert",
                "deprecate",
                "security",
                "chore",
                "a",
            ])
            .prop_map(str::to_owned),
        ),
        prop::option::of(text()),
        any::<bool>(),
        text(),
        prop::option::of(text()),
        prop::option::of(text()),
        prop::option::of(small_text()),
        prop::collection::vec(task_id(), 0..3),
        delivery(),
    )
        .prop_map(
            |(
                id,
                time,
                kind,
                scope,
                breaking,
                summary,
                body,
                breaking_note,
                group,
                tasks,
                delivery,
            )| {
                CommitItem {
                    id,
                    committed_at: time.to_owned(),
                    kind,
                    scope,
                    breaking,
                    summary,
                    body,
                    breaking_note,
                    group,
                    tasks: sorted(tasks),
                    delivery,
                }
            },
        )
}

pub(crate) fn task() -> impl Strategy<Value = TaskItem> {
    (
        task_id(),
        prop::option::of(text()),
        prop::option::of(small_text()),
        prop::option::of(text()),
        prop::collection::vec(object_id(), 0..3),
        any::<bool>(),
    )
        .prop_map(
            |(id, title, status, final_summary, commits, on_board)| TaskItem {
                id,
                title,
                status,
                final_summary,
                commits: sorted(commits),
                on_board,
            },
        )
}

pub(crate) fn decision() -> impl Strategy<Value = DecisionItem> {
    (
        (1_u8..4).prop_map(|n| format!("decision-{n}")),
        text(),
        small_text(),
        prop::option::of(object_id()),
    )
        .prop_map(|(id, title, status, commit)| DecisionItem {
            id,
            title,
            status,
            commit,
        })
}

fn migration() -> impl Strategy<Value = MigrationItem> {
    (text(), prop::option::of(object_id()))
        .prop_map(|(path, commit)| MigrationItem { path, commit })
}

fn contract() -> impl Strategy<Value = ContractItem> {
    (
        small_text(),
        prop::sample::select(vec![Impact::Compatible, Impact::Breaking]),
        prop::sample::select(vec![Level::Error, Level::Warning, Level::Info]),
        prop::option::of(text()),
        text(),
        prop::collection::vec(object_id(), 0..3),
        prop::option::of(small_text()),
    )
        .prop_map(
            |(id, impact, level, operation, text, commits, spec)| ContractItem {
                id,
                impact,
                level,
                operation,
                text,
                commits: sorted(commits),
                spec,
            },
        )
}

fn consumer() -> impl Strategy<Value = ConsumerItem> {
    (
        small_text(),
        text(),
        prop::collection::vec(
            prop::sample::select(vec!["engineering", "operations", "integrators", "custom"])
                .prop_map(str::to_owned),
            0..3,
        ),
        prop::collection::vec(text(), 0..3),
        prop::collection::vec(object_id(), 0..3),
    )
        .prop_map(|(hint, action, audiences, paths, commits)| ConsumerItem {
            hint,
            action,
            audiences,
            paths: sorted(paths),
            commits: sorted(commits),
        })
}

/// A kind that is produced with items, or unavailable with none.
fn kind<T: std::fmt::Debug + Clone>(
    item: impl Strategy<Value = T>,
) -> impl Strategy<Value = Kind<T>> {
    prop_oneof![
        prop::collection::vec(item, 0..4).prop_map(Kind::produced),
        prop::sample::select(vec![Reason::NotConfigured, Reason::NoOpenapiFile])
            .prop_map(Kind::unavailable),
    ]
}

fn end() -> impl Strategy<Value = End> {
    (
        text(),
        object_id(),
        prop::sample::select(vec![
            Source::Ref,
            Source::Release,
            Source::Sprint,
            Source::DeployTag,
            Source::Endpoint,
            Source::Build,
        ]),
    )
        .prop_map(|(reference, commit, source)| End {
            reference,
            commit,
            source,
        })
}

fn range() -> impl Strategy<Value = RangeFacts> {
    (
        end(),
        end(),
        prop::sample::select(vec![Shape::Linear, Shape::Rollback, Shape::Diverged]),
        prop::option::of(object_id()),
        0_usize..5,
        prop::option::of(small_text()),
        prop::option::of((text(), object_id())),
    )
        .prop_map(
            |(from, to, shape, merge_base, dropped, environment, pushed)| RangeFacts {
                from,
                to,
                shape,
                merge_base,
                dropped,
                environment,
                pushed: pushed.map(|(reference, commit)| PushedFacts { reference, commit }),
            },
        )
}

fn file() -> impl Strategy<Value = FileFacts> {
    (prop::option::of(text()), object_id()).prop_map(|(path, blob)| FileFacts { path, blob })
}

/// Whole facts files.
pub(crate) fn facts() -> impl Strategy<Value = Facts> {
    let head = (
        (small_text(), text()),
        range(),
        prop::option::of(file()),
        file(),
        prop::option::of((
            prop::option::of(small_text()),
            text(),
            object_id(),
            prop::sample::select(vec!["2026-01-01T00:00:00Z", "2026-01-02T00:00:00Z"]),
        )),
        prop::collection::btree_map(small_text(), small_text(), 0..3),
    );
    let kinds = (
        kind(commit()),
        kind(task()),
        kind(decision()),
        kind(migration()),
        kind(contract()),
        kind(consumer()),
    )
        .prop_map(
            |(commits, tasks, decisions, migrations, contract, consumers)| Kinds {
                commits,
                tasks,
                decisions,
                migrations,
                contract,
                consumers,
            },
        );
    (head, kinds).prop_map(
        |(((name, path), range, config, cliff, board, tools), kinds)| Facts {
            schema_version: SCHEMA_VERSION,
            component: ComponentFacts { name, path },
            range,
            contract_changes: config.clone(),
            config,
            cliff,
            board: board.map(|(repository, path, commit, time)| BoardFacts {
                repository,
                path,
                commit,
                committed_at: time.to_owned(),
            }),
            tools: tools.into_iter().collect::<BTreeMap<_, _>>(),
            kinds,
        },
    )
}
