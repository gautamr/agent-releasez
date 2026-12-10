//! Releases and sprints add up (SPEC §2.3, ARZ-9 AC #3), on generated histories through real
//! git: the release ranges of a sprint follow one another, each starting at the release before
//! it, and together they hold exactly the sprint's commits, none twice.

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::fmt::Write as _;
    use std::io::Write as _;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};
    use std::sync::atomic::{AtomicU32, Ordering};

    use arz_core::ObjectId;
    use arz_io::{EnvSnapshot, Git};
    use proptest::prelude::*;

    struct TestDir(PathBuf);

    impl TestDir {
        fn new() -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let dir = std::env::temp_dir().join(format!(
                "arz-release-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            let _stale = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ignored = std::fs::remove_dir_all(&self.0);
        }
    }

    /// A main line of commits; main commit `i` may merge a side commit that branched from an
    /// earlier main commit. Releases are tagged on main commits, and each sprint on one of them.
    #[derive(Debug, Clone)]
    struct History {
        /// For each main commit after the first, the main commit its merged side commit starts
        /// from, if it merges one.
        sides: Vec<Option<usize>>,
        /// The main commits tagged as releases, ascending, starting with commit 0.
        releases: Vec<usize>,
        /// The indices into `releases` that close a sprint, ascending, starting with 0.
        sprints: Vec<usize>,
    }

    fn history() -> impl Strategy<Value = History> {
        (3..10_usize)
            .prop_flat_map(|size| {
                (
                    prop::collection::vec(
                        (prop::bool::weighted(0.3), any::<prop::sample::Index>()),
                        size - 1,
                    ),
                    prop::collection::btree_set(1..size, 1..size),
                    prop::collection::vec(any::<bool>(), size),
                )
            })
            .prop_map(|(sides, tagged, closes)| {
                let sides = sides
                    .into_iter()
                    .enumerate()
                    .map(|(n, (merge, from))| merge.then(|| from.index(n + 1)))
                    .collect();
                let releases: Vec<usize> = std::iter::once(0).chain(tagged).collect();
                let sprints = std::iter::once(0)
                    .chain((1..releases.len()).filter(|&r| closes.get(r).copied().unwrap_or(false)))
                    .chain(std::iter::once(releases.len() - 1))
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .collect();
                History {
                    sides,
                    releases,
                    sprints,
                }
            })
    }

    fn git_in(dir: &Path, args: &[&str]) {
        let output = Command::new("git")
            .current_dir(dir)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "git {args:?}: {output:?}");
    }

    /// Writes the history with branch `m<i>` on each main commit, and tags it.
    fn build(history: &History, dir: &Path) {
        git_in(dir, &["init", "-q", "-b", "main"]);
        let mut stream = String::new();
        let mut mark = 0;
        let mut main_marks = Vec::new();
        let mut commit = |stream: &mut String,
                          from: Option<usize>,
                          merge: Option<usize>,
                          name: &str| {
            mark += 1;
            let message = format!("{name}\n");
            write!(
                stream,
                "commit refs/heads/{name}\nmark :{mark}\ncommitter T <t@t.invalid> {} +0000\ndata {}\n{message}",
                1_767_225_600 + mark * 60,
                message.len()
            )
            .unwrap();
            if let Some(from) = from {
                writeln!(stream, "from :{from}").unwrap();
            }
            if let Some(merge) = merge {
                writeln!(stream, "merge :{merge}").unwrap();
            }
            write!(stream, "M 100644 inline f{mark}\ndata 2\nx\n\n").unwrap();
            mark
        };
        main_marks.push(commit(&mut stream, None, None, "m0"));
        for (n, side) in history.sides.iter().enumerate() {
            let side_mark = side.map(|from| {
                commit(
                    &mut stream,
                    Some(main_marks[from]),
                    None,
                    &format!("s{}", n + 1),
                )
            });
            let previous = main_marks[n];
            main_marks.push(commit(
                &mut stream,
                Some(previous),
                side_mark,
                &format!("m{}", n + 1),
            ));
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
        for (r, main) in history.releases.iter().enumerate() {
            git_in(dir, &["tag", &format!("app-v{r}"), &format!("m{main}")]);
        }
        for (n, r) in history.sprints.iter().enumerate() {
            git_in(
                dir,
                &["tag", &format!("sprint/app/{n}"), &format!("app-v{r}")],
            );
        }
    }

    fn commits(git: &Git, from: &str, to: &str) -> BTreeSet<ObjectId> {
        arz_io::range::resolve(
            git,
            &format!("refs/tags/{from}"),
            &format!("refs/tags/{to}"),
        )
        .unwrap()
        .commits
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(24))]

        #[test]
        fn the_releases_of_a_sprint_add_up_to_the_sprint(history in history()) {
            let dir = TestDir::new();
            build(&history, &dir.0);
            let git = Git::discover(&EnvSnapshot::at(dir.0.clone())).unwrap();
            for (n, window) in history.sprints.windows(2).enumerate() {
                let sprint = commits(&git, &format!("sprint/app/{n}"), &format!("sprint/app/{}", n + 1));
                let mut seen = BTreeSet::new();
                for r in window[0] + 1..=window[1] {
                    let tag = format!("app-v{r}");
                    let previous = arz_io::range::previous_release(&git, &tag, "app-v*").unwrap();
                    prop_assert_eq!(previous, Some(format!("app-v{}", r - 1)));
                    let release = commits(&git, &format!("app-v{}", r - 1), &tag);
                    prop_assert!(seen.is_disjoint(&release), "release {} repeats a commit", r);
                    seen.extend(release);
                }
                prop_assert_eq!(seen, sprint, "sprint {}", n + 1);
            }
            let first = arz_io::range::previous_release(&git, "app-v0", "app-v*").unwrap();
            prop_assert_eq!(first, None);
        }
    }
}
