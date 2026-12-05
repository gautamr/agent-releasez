//! The range law of docs/algebra.md on generated commit graphs, through real git: for `a` an
//! ancestor of `b` and `b` an ancestor of `c`, the commits of `a..c` are the disjoint union of
//! those of `a..b` and `b..c`. Each resolved range is also checked against a model of git's
//! `x..y` (the commits reachable from `y` and not from `x`).

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::fmt::Write as _;
    use std::io::Write as _;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};
    use std::sync::atomic::{AtomicU32, Ordering};

    use arz_core::ObjectId;
    use arz_core::range::Shape;
    use arz_io::{EnvSnapshot, Git};
    use proptest::prelude::*;

    /// A new folder under the system's temporary folder, removed when dropped.
    struct TestDir(PathBuf);

    impl TestDir {
        fn new() -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let dir = std::env::temp_dir().join(format!(
                "arz-test-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            let _stale = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ignored = std::fs::remove_dir_all(&self.0);
        }
    }

    /// A commit graph: commit `i` has parents among commits `0..i`, so it is acyclic.
    #[derive(Debug, Clone)]
    struct Graph {
        parents: Vec<Vec<usize>>,
    }

    impl Graph {
        fn ancestors_or_self(&self, commit: usize) -> BTreeSet<usize> {
            let mut seen = BTreeSet::new();
            let mut stack = vec![commit];
            while let Some(next) = stack.pop() {
                if seen.insert(next) {
                    stack.extend(self.parents[next].iter().copied());
                }
            }
            seen
        }

        /// git's `x..y`.
        fn range(&self, x: usize, y: usize) -> BTreeSet<usize> {
            let excluded = self.ancestors_or_self(x);
            self.ancestors_or_self(y)
                .into_iter()
                .filter(|commit| !excluded.contains(commit))
                .collect()
        }
    }

    fn graph() -> impl Strategy<Value = Graph> {
        (2..12_usize)
            .prop_flat_map(|size| {
                prop::collection::vec(
                    (
                        any::<prop::sample::Index>(),
                        any::<prop::sample::Index>(),
                        prop::bool::weighted(0.3),
                    ),
                    size - 1,
                )
            })
            .prop_map(|choices| {
                let parents =
                    std::iter::once(Vec::new())
                        .chain(choices.into_iter().enumerate().map(
                            |(n, (first, second, merge))| {
                                let i = n + 1;
                                let (first, second) = (first.index(i), second.index(i));
                                if merge && first != second {
                                    vec![first, second]
                                } else {
                                    vec![first]
                                }
                            },
                        ))
                        .collect();
                Graph { parents }
            })
    }

    /// Writes the graph into a new repository with one branch `c<i>` per commit, and returns the
    /// commit id of each.
    fn build(graph: &Graph, dir: &Path) -> Vec<ObjectId> {
        let git = |args: &[&str]| {
            Command::new("git")
                .current_dir(dir)
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .args(args)
                .output()
                .unwrap()
        };
        assert!(git(&["init", "-q", "-b", "main"]).status.success());
        let mut stream = String::new();
        for (i, parents) in graph.parents.iter().enumerate() {
            let message = format!("commit {i}\n");
            write!(stream,
                "commit refs/heads/c{i}\nmark :{}\ncommitter T <t@t.invalid> {} +0000\ndata {}\n{message}",
                i + 1,
                1_767_225_600 + i * 60,
                message.len()
            ).unwrap();
            if let Some(first) = parents.first() {
                writeln!(stream, "from :{}", first + 1).unwrap();
            }
            for merged in parents.iter().skip(1) {
                writeln!(stream, "merge :{}", merged + 1).unwrap();
            }
            write!(stream, "M 100644 inline f{i}\ndata 2\n{}\n\n", i % 10).unwrap();
        }
        let mut import = Command::new("git")
            .current_dir(dir)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .args(["fast-import", "--quiet"])
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        import
            .stdin
            .take()
            .unwrap()
            .write_all(stream.as_bytes())
            .unwrap();
        assert!(import.wait().unwrap().success());
        (0..graph.parents.len())
            .map(|i| {
                let output = git(&["rev-parse", &format!("c{i}")]);
                ObjectId::parse(String::from_utf8(output.stdout).unwrap().trim()).unwrap()
            })
            .collect()
    }

    fn commits(git: &Git, x: usize, y: usize) -> (BTreeSet<ObjectId>, Shape) {
        let range = arz_io::range::resolve(git, &format!("c{x}"), &format!("c{y}")).unwrap();
        (range.commits, range.shape)
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(32))]

        #[test]
        fn ranges_split_at_an_intermediate_commit(
            graph in graph(),
            picks in (any::<prop::sample::Index>(), any::<prop::sample::Index>(), any::<prop::sample::Index>()),
        ) {
            let c = picks.0.index(graph.parents.len());
            let below_c: Vec<_> = graph.ancestors_or_self(c).into_iter().collect();
            let b = below_c[picks.1.index(below_c.len())];
            let below_b: Vec<_> = graph.ancestors_or_self(b).into_iter().collect();
            let a = below_b[picks.2.index(below_b.len())];

            let dir = TestDir::new();
            let ids = build(&graph, dir.path());
            let git = Git::discover(&EnvSnapshot::at(dir.path().to_path_buf())).unwrap();
            let as_ids = |set: BTreeSet<usize>| set.into_iter().map(|i| ids[i].clone()).collect::<BTreeSet<_>>();

            let (ac, ac_shape) = commits(&git, a, c);
            let (ab, ab_shape) = commits(&git, a, b);
            let (bc, bc_shape) = commits(&git, b, c);
            prop_assert_eq!([ac_shape, ab_shape, bc_shape], [Shape::Linear; 3]);
            prop_assert_eq!(&ac, &as_ids(graph.range(a, c)));
            prop_assert_eq!(&ab, &as_ids(graph.range(a, b)));
            prop_assert!(ab.is_disjoint(&bc), "a..b and b..c overlap");
            prop_assert_eq!(ac, ab.union(&bc).cloned().collect::<BTreeSet<_>>());
        }

        #[test]
        fn shapes_follow_ancestry(graph in graph(), x in any::<prop::sample::Index>(), y in any::<prop::sample::Index>()) {
            let (x, y) = (x.index(graph.parents.len()), y.index(graph.parents.len()));
            let dir = TestDir::new();
            let ids = build(&graph, dir.path());
            let git = Git::discover(&EnvSnapshot::at(dir.path().to_path_buf())).unwrap();
            let range = arz_io::range::resolve(&git, &format!("c{x}"), &format!("c{y}")).unwrap();
            let x_under_y = graph.ancestors_or_self(y).contains(&x);
            let y_under_x = graph.ancestors_or_self(x).contains(&y);
            let expected = match (x_under_y, y_under_x) {
                (true, _) => Shape::Linear,
                (false, true) => Shape::Rollback,
                (false, false) => Shape::Diverged,
            };
            prop_assert_eq!(range.shape, expected);
            prop_assert_eq!(range.dropped, graph.range(y, x).len());
            prop_assert_eq!(
                range.commits,
                graph.range(x, y).into_iter().map(|i| ids[i].clone()).collect::<BTreeSet<_>>()
            );
        }
    }
}
