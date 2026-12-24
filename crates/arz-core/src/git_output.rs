//! Parsers for what git prints. git's output is read as bytes and parsed here, so every effect
//! in arz-io stays a thin call and every rule about the format is tested without a repository.

use std::collections::{BTreeMap, BTreeSet};

use crate::ObjectId;
use crate::component::{ChangedPaths, RepoPath};

/// Output git printed that arz cannot read: a bug in arz or a git it does not support.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unreadable(pub String);

/// A commit as `git cat-file --batch` prints it: its committer time and raw message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitObject {
    /// The commit's id.
    pub id: ObjectId,
    /// Committer time, in seconds since the Unix epoch.
    pub committed_at: i64,
    /// The message bytes as stored, untrusted.
    pub message: Vec<u8>,
    /// The number of parents: 0 for a root commit, more than 1 for a merge (ARZ-51).
    pub parents: usize,
}

/// Parses object ids, one per line (`git rev-list`, `git merge-base --all`, the shallow file).
///
/// # Errors
///
/// A line that is not a full object id.
pub fn object_ids(output: &[u8]) -> Result<BTreeSet<ObjectId>, Unreadable> {
    output
        .split(|&byte| byte == b'\n')
        .filter(|line| !line.is_empty())
        .map(|line| {
            ObjectId::parse_bytes(line).ok_or_else(|| {
                Unreadable(format!(
                    "expected an object id, got {:?}",
                    String::from_utf8_lossy(line)
                ))
            })
        })
        .collect()
}

/// Parses the output of `git cat-file --batch` for commit ids.
///
/// # Errors
///
/// A missing object, an object that is not a commit, or output that does not follow the batch
/// format.
pub fn commit_objects(output: &[u8]) -> Result<Vec<CommitObject>, Unreadable> {
    let mut rest = output;
    let mut objects = Vec::new();
    while !rest.is_empty() {
        let (header, after_header) = split_once(rest, b'\n')
            .ok_or_else(|| Unreadable("cat-file output ends inside a header".to_owned()))?;
        let header_text = String::from_utf8_lossy(header);
        let mut fields = header_text.split(' ');
        let (Some(id), Some(kind), Some(size), None) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            return Err(Unreadable(format!(
                "unexpected cat-file header {header_text:?}"
            )));
        };
        let id = ObjectId::parse(id)
            .ok_or_else(|| Unreadable(format!("unexpected cat-file header {header_text:?}")))?;
        if kind != "commit" {
            return Err(Unreadable(format!("{id} is a {kind}, not a commit")));
        }
        let size: usize = size
            .parse()
            .map_err(|error| Unreadable(format!("cat-file size in {header_text:?}: {error}")))?;
        let body = after_header
            .get(..size)
            .ok_or_else(|| Unreadable(format!("cat-file output for {id} is cut short")))?;
        rest = after_header
            .get(size..)
            .and_then(|tail| tail.strip_prefix(b"\n"))
            .ok_or_else(|| Unreadable(format!("cat-file output for {id} has no terminator")))?;
        objects.push(commit_object(id, body)?);
    }
    Ok(objects)
}

fn commit_object(id: ObjectId, body: &[u8]) -> Result<CommitObject, Unreadable> {
    let (headers, message) = find(body, b"\n\n").map_or((body, &b""[..]), |at| {
        (
            body.get(..at).unwrap_or_default(),
            body.get(at + 2..).unwrap_or_default(),
        )
    });
    let committed_at = headers
        .split(|&byte| byte == b'\n')
        .find_map(|line| line.strip_prefix(b"committer "))
        .and_then(|committer| {
            // `committer <name> <<email>> <seconds> <zone>`: the seconds are the second field
            // from the end, whatever the name contains, in whatever encoding.
            let mut fields = committer.rsplit(|&byte| byte == b' ');
            let _zone = fields.next()?;
            std::str::from_utf8(fields.next()?).ok()?.parse().ok()
        })
        .ok_or_else(|| Unreadable(format!("commit {id} has no readable committer time")))?;
    // Only the parent lines right after the tree line are parents, as git reads them; a later
    // header that looks like one is not.
    let parents = headers
        .split(|&byte| byte == b'\n')
        .skip(1)
        .take_while(|line| line.starts_with(b"parent "))
        .count();
    Ok(CommitObject {
        id,
        committed_at,
        message: message.to_vec(),
        parents,
    })
}

/// Parses `git diff-tree --stdin -r -z --raw --no-renames --root --diff-merges=first-parent`:
/// each commit id, then a raw record (starting with `:`) and a path for each file it changes
/// against its first parent. A path always follows a raw record, so a path that looks like an
/// object id is never mistaken for one. A commit that changes no file is absent.
///
/// # Errors
///
/// A record or path before the first commit id, or a token that fits nowhere.
pub fn changed_paths(output: &[u8]) -> Result<BTreeMap<ObjectId, ChangedPaths>, Unreadable> {
    let mut changed: BTreeMap<ObjectId, ChangedPaths> = BTreeMap::new();
    let mut current: Option<ObjectId> = None;
    let mut tokens = output.split(|&byte| byte == 0);
    while let Some(token) = tokens.next() {
        if token.starts_with(b":") {
            let path = tokens
                .next()
                .ok_or_else(|| Unreadable("diff-tree record without a path".to_owned()))?;
            let id = current
                .clone()
                .ok_or_else(|| Unreadable("diff-tree record before a commit id".to_owned()))?;
            changed
                .entry(id)
                .or_default()
                .insert(RepoPath::new(path.to_vec()));
        } else if !token.is_empty() {
            current = Some(ObjectId::parse_bytes(token).ok_or_else(|| {
                Unreadable(format!(
                    "unexpected diff-tree token {:?}",
                    String::from_utf8_lossy(token)
                ))
            })?);
        }
    }
    Ok(changed)
}

/// Parses `git cat-file --batch` for `<rev>:<path>` requests, in the order they were asked:
/// each blob's bytes, or `None` for a path that is missing or is not a file.
///
/// # Errors
///
/// Output that does not follow the batch format.
pub fn blobs(output: &[u8]) -> Result<Vec<Option<Vec<u8>>>, Unreadable> {
    let mut rest = output;
    let mut blobs = Vec::new();
    while !rest.is_empty() {
        let (header, after_header) = split_once(rest, b'\n')
            .ok_or_else(|| Unreadable("cat-file output ends inside a header".to_owned()))?;
        // A missing object echoes the request, which may hold spaces; a found one never ends
        // with a word, only with its size.
        if header.ends_with(b" missing") || header.ends_with(b" ambiguous") {
            blobs.push(None);
            rest = after_header;
            continue;
        }
        let header_text = String::from_utf8_lossy(header);
        let mut fields = header_text.split(' ');
        let (Some(_id), Some(kind), Some(size), None) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            return Err(Unreadable(format!(
                "unexpected cat-file header {header_text:?}"
            )));
        };
        let size: usize = size
            .parse()
            .map_err(|error| Unreadable(format!("cat-file size in {header_text:?}: {error}")))?;
        let body = after_header
            .get(..size)
            .ok_or_else(|| Unreadable("cat-file output is cut short".to_owned()))?;
        rest = after_header
            .get(size..)
            .and_then(|tail| tail.strip_prefix(b"\n"))
            .ok_or_else(|| Unreadable("cat-file output has no terminator".to_owned()))?;
        blobs.push((kind == "blob").then(|| body.to_vec()));
    }
    Ok(blobs)
}

/// The paths of NUL-separated output (`git ls-tree -z --name-only`, `git diff-tree -z
/// --name-only`) that are UTF-8 and hold no line break; others cannot be named to git again on a
/// line of input, and no board or migration file has such a name.
#[must_use]
pub fn utf8_paths(output: &[u8]) -> Vec<String> {
    output
        .split(|&byte| byte == 0)
        .filter(|name| !name.is_empty() && !name.contains(&b'\n'))
        .filter_map(|name| String::from_utf8(name.to_vec()).ok())
        .collect()
}

/// What a commit holds at one path, from `git ls-tree -z --full-tree <commit> -- <path>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeEntry {
    /// Nothing is there.
    Missing,
    /// A regular or executable file.
    File,
    /// A folder, a symbolic link or a submodule.
    Other,
}

/// Reads the entry `git ls-tree -z` printed for one path: `<mode> <type> <id>\t<path>\0`.
#[must_use]
pub fn tree_entry(output: &[u8]) -> TreeEntry {
    match output.split(|&byte| byte == b' ').next() {
        None | Some([]) => TreeEntry::Missing,
        Some(b"100644" | b"100755") => TreeEntry::File,
        Some(_) => TreeEntry::Other,
    }
}

/// Whether `git rev-parse --is-shallow-repository` said the clone is shallow.
#[must_use]
pub fn is_true(output: &[u8]) -> bool {
    output.trim_ascii() == b"true"
}

/// The version `git version` prints, as `(major, minor)`: `git version 2.50.1 (Apple Git-155)`
/// is `(2, 50)`.
#[must_use]
pub fn git_version(output: &[u8]) -> Option<(u32, u32)> {
    let text = std::str::from_utf8(output).ok()?;
    let number = text
        .trim()
        .strip_prefix("git version ")?
        .split(' ')
        .next()?;
    let mut parts = number.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    Some((major, minor))
}

/// The oldest git arz supports (SPEC §7.1): `--end-of-options` and
/// `--diff-merges=first-parent` are older, and 2.34 is the floor arz is tested on.
pub const MINIMUM_GIT: (u32, u32) = (2, 34);

fn split_once(bytes: &[u8], separator: u8) -> Option<(&[u8], &[u8])> {
    let at = bytes.iter().position(|&byte| byte == separator)?;
    Some((bytes.get(..at)?, bytes.get(at + 1..)?))
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

#[cfg(test)]
mod tests {
    use super::{TreeEntry, changed_paths, commit_objects, git_version, object_ids, tree_entry};
    use crate::ObjectId;
    use crate::component::RepoPath;

    const A: &str = "1111111111111111111111111111111111111111";
    const B: &str = "2222222222222222222222222222222222222222";

    fn id(text: &str) -> ObjectId {
        ObjectId::parse(text).unwrap()
    }

    #[test]
    fn a_tree_entry_is_a_file_only_for_a_regular_or_executable_blob() {
        let entry = |mode: &str, kind: &str| format!("{mode} {kind} {A}\tapi/openapi.yaml\0");
        assert_eq!(tree_entry(b""), TreeEntry::Missing);
        assert_eq!(
            tree_entry(entry("100644", "blob").as_bytes()),
            TreeEntry::File
        );
        assert_eq!(
            tree_entry(entry("100755", "blob").as_bytes()),
            TreeEntry::File
        );
        assert_eq!(
            tree_entry(entry("120000", "blob").as_bytes()),
            TreeEntry::Other
        );
        assert_eq!(
            tree_entry(entry("040000", "tree").as_bytes()),
            TreeEntry::Other
        );
        assert_eq!(
            tree_entry(entry("160000", "commit").as_bytes()),
            TreeEntry::Other
        );
    }

    #[test]
    fn reads_a_commit_with_a_signature_and_a_hostile_name() {
        let body = format!(
            "tree {B}\nparent {A}\nauthor x <x@x> 1 +0000\ncommitter Evil 1 2 <e@e> 1767225600 +0530\ngpgsig -----BEGIN-----\n committer fake 9 +0000\n -----END-----\n\nfeat: x\n\nbody\n"
        );
        let output = format!("{A} commit {}\n{body}\n", body.len());
        let objects = commit_objects(output.as_bytes()).unwrap();
        assert_eq!(objects.len(), 1);
        assert_eq!(objects[0].id, id(A));
        assert_eq!(objects[0].committed_at, 1_767_225_600);
        assert_eq!(objects[0].message, b"feat: x\n\nbody\n");
        assert_eq!(objects[0].parents, 1);
    }

    // ARZ-51: a merge has more than one parent and a root commit none; a parent line inside the
    // message does not count.
    #[test]
    fn counts_the_parents_of_a_commit() {
        let merge = format!(
            "tree {B}\nparent {A}\nparent {B}\ncommitter a <a> 5 +0000\n\nMerge x\nparent {A}\n"
        );
        let root = format!("tree {B}\ncommitter a <a> 6 +0000\n\nfeat: root");
        let output = format!(
            "{A} commit {}\n{merge}\n{B} commit {}\n{root}\n",
            merge.len(),
            root.len()
        );
        let objects = commit_objects(output.as_bytes()).unwrap();
        assert_eq!(objects[0].parents, 2);
        assert_eq!(objects[1].parents, 0);
        let late = format!("tree {B}\nparent {A}\ncommitter a <a> 5 +0000\nparent {B}\n\nupdate");
        let output = format!("{A} commit {}\n{late}\n", late.len());
        assert_eq!(commit_objects(output.as_bytes()).unwrap()[0].parents, 1);
    }

    #[test]
    fn a_committer_name_that_is_not_utf8_still_gives_the_time() {
        let mut body = format!("tree {B}\ncommitter ").into_bytes();
        body.extend_from_slice(b"Jos\xe9 <j@j> 1767225600 +0100\n\nfix: x\n");
        let mut output = format!("{A} commit {}\n", body.len()).into_bytes();
        output.extend_from_slice(&body);
        output.push(b'\n');
        let objects = commit_objects(&output).unwrap();
        assert_eq!(objects[0].committed_at, 1_767_225_600);
    }

    #[test]
    fn reads_several_commits_and_a_message_holding_a_fake_header() {
        let first = format!("tree {B}\ncommitter a <a> 5 +0000\n\n{A} commit 9\n");
        let second = format!("tree {B}\ncommitter a <a> 6 +0000\n\nsecond");
        let output = format!(
            "{A} commit {}\n{first}\n{B} commit {}\n{second}\n",
            first.len(),
            second.len()
        );
        let objects = commit_objects(output.as_bytes()).unwrap();
        assert_eq!(objects.len(), 2);
        assert_eq!(objects[0].message, format!("{A} commit 9\n").as_bytes());
        assert_eq!(objects[1].committed_at, 6);
    }

    #[test]
    fn refuses_missing_objects_and_other_kinds() {
        assert!(commit_objects(format!("{A} missing\n").as_bytes()).is_err());
        assert!(commit_objects(format!("{A} blob 1\nx\n").as_bytes()).is_err());
        assert!(commit_objects(format!("{A} commit 99\nshort\n").as_bytes()).is_err());
    }

    #[test]
    fn a_path_shaped_like_an_object_id_stays_a_path() {
        let output = format!(
            "{A}\0:100644 100644 0 0 M\0{B}\0:000000 100644 0 0 A\0dir/file\0{B}\0:100644 000000 0 0 D\0x\0"
        );
        let changed = changed_paths(output.as_bytes()).unwrap();
        let paths_of_a: Vec<_> = changed[&id(A)].iter().cloned().collect();
        assert_eq!(
            paths_of_a,
            vec![RepoPath::new(B.into()), RepoPath::new("dir/file".into())]
        );
        assert_eq!(changed[&id(B)].len(), 1);
    }

    #[test]
    fn reads_blobs_and_missing_paths_in_order() {
        let output = format!("{A} blob 3\nabc\nHEAD:a path missing\n{B} tree 0\n\n{A} blob 0\n\n");
        let read = super::blobs(output.as_bytes()).unwrap();
        assert_eq!(
            read,
            vec![Some(b"abc".to_vec()), None, None, Some(Vec::new())]
        );
        assert!(super::blobs(format!("{A} blob 9\nabc\n").as_bytes()).is_err());
    }

    #[test]
    fn utf8_paths_skips_names_git_cannot_take_back() {
        assert_eq!(
            super::utf8_paths(b"a/b.md\0bad\nname\0\xff.md\0c d.md\0"),
            vec!["a/b.md".to_owned(), "c d.md".to_owned()]
        );
    }

    #[test]
    fn a_record_before_a_commit_is_unreadable() {
        assert!(changed_paths(b":100644 100644 0 0 M\0x\0").is_err());
    }

    #[test]
    fn reads_id_lists_and_git_versions() {
        assert_eq!(
            object_ids(format!("{B}\n{A}\n").as_bytes()).unwrap().len(),
            2
        );
        assert!(object_ids(b"not an id\n").is_err());
        assert_eq!(
            git_version(b"git version 2.50.1 (Apple Git-155)\n"),
            Some((2, 50))
        );
        assert_eq!(git_version(b"git version 2.34.0\n"), Some((2, 34)));
        assert_eq!(git_version(b"hub version 1\n"), None);
    }
}
