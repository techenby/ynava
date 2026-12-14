use laravel::process;
use serde::{Deserialize, Serialize};

use crate::pull_requests::is_personal;

/// A pull request and the changes it makes, file by file, as GitHub's "Files changed" tab shows them.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Diff {
    pub pull_request: PullRequest,
    pub files: Vec<File>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PullRequest {
    pub repository: String,
    pub number: u64,
    pub title: String,
    pub url: String,
    pub author: Option<String>,
    pub is_draft: bool,
    pub is_personal: bool,
    /// The commit at its head, which review threads remember they were written against.
    pub head: String,
    pub head_branch: String,
    pub base_branch: String,
    pub additions: u64,
    pub deletions: u64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct File {
    pub path: String,
    pub previous_path: Option<String>,
    /// GitHub's hash of the file's new contents, which tells whether it has changed since the user viewed it.
    pub sha: Option<String>,
    /// What happened to it, as GitHub words it: added, removed, modified or renamed.
    pub status: String,
    pub additions: u64,
    pub deletions: u64,
    /// Empty when GitHub leaves out the patch, as it does for binary and very large files.
    pub hunks: Vec<Hunk>,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Hunk {
    pub header: String,
    pub lines: Vec<Line>,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Line {
    pub kind: LineKind,
    pub old: Option<u32>,
    pub new: Option<u32>,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LineKind {
    Context,
    Added,
    Removed,
}

/// Whether `name` can be a GitHub owner or repo name, so it's safe to put in an API path.
pub fn is_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && name
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.'))
}

pub async fn of(repository: &str, number: u64) -> laravel::Result<Diff> {
    let files_path = format!("repos/{repository}/pulls/{number}/files");
    let files = ["api", &files_path, "--paginate", "--slurp"];
    let (pull_request, pages) = tokio::try_join!(pull_request(repository, number), gh::<Vec<Vec<GitHubFile>>>(&files))?;

    Ok(Diff {
        pull_request,
        files: pages.into_iter().flatten().map(GitHubFile::into_file).collect(),
    })
}

pub async fn pull_request(repository: &str, number: u64) -> laravel::Result<PullRequest> {
    let number = number.to_string();
    let view: View = gh(&[
        "pr",
        "view",
        &number,
        "--repo",
        repository,
        "--json",
        "number,title,url,author,isDraft,headRefOid,headRefName,baseRefName,additions,deletions",
    ])
    .await?;

    Ok(view.into_pull_request(repository))
}

/// The files that changed from one commit to another, such as since a review thread was written.
pub async fn paths_changed(repository: &str, from: &str, to: &str) -> laravel::Result<Vec<String>> {
    let path = format!("repos/{repository}/compare/{from}...{to}");
    let comparison: Comparison = gh(&["api", &path]).await?;

    Ok(comparison.files.into_iter().map(|file| file.filename).collect())
}

/// The hunks in a unified diff patch, each line numbered in the old file, the new file or both.
fn hunks(patch: &str) -> Vec<Hunk> {
    let mut hunks: Vec<Hunk> = Vec::new();
    let (mut old, mut new) = (0, 0);

    for text in patch.lines() {
        if let Some((old_start, new_start)) = hunk_starts(text) {
            (old, new) = (old_start, new_start);
            hunks.push(Hunk {
                header: text.to_owned(),
                lines: Vec::new(),
            });
            continue;
        }

        let Some(hunk) = hunks.last_mut() else { continue };
        let (kind, rest) = match text.split_at_checked(1) {
            Some(("+", rest)) => (LineKind::Added, rest),
            Some(("-", rest)) => (LineKind::Removed, rest),
            Some((" ", rest)) => (LineKind::Context, rest),
            None => (LineKind::Context, ""),
            // "\ No newline at end of file" describes the line before it...
            _ => continue,
        };

        let line = Line {
            kind,
            old: (kind != LineKind::Added).then_some(old),
            new: (kind != LineKind::Removed).then_some(new),
            text: rest.to_owned(),
        };
        old += u32::from(kind != LineKind::Added);
        new += u32::from(kind != LineKind::Removed);
        hunk.lines.push(line);
    }

    hunks
}

/// Where a hunk starts in the old and new files, from a header like "@@ -12,7 +12,9 @@ fn main() {".
fn hunk_starts(header: &str) -> Option<(u32, u32)> {
    let ranges = header.strip_prefix("@@ -")?.split(" @@").next()?;
    let (old, new) = ranges.split_once(" +")?;
    let start = |range: &str| range.split(',').next()?.parse().ok();

    Some((start(old)?, start(new)?))
}

async fn gh<T: serde::de::DeserializeOwned>(arguments: &[&str]) -> laravel::Result<T> {
    let command = ["gh"].iter().chain(arguments).copied();
    let result = process::run(command).await?.ensure_successful()?;

    Ok(serde_json::from_str(&result.output())?)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct View {
    number: u64,
    title: String,
    url: String,
    author: Option<Login>,
    is_draft: bool,
    head_ref_oid: String,
    head_ref_name: String,
    base_ref_name: String,
    additions: u64,
    deletions: u64,
}

impl View {
    fn into_pull_request(self, repository: &str) -> PullRequest {
        PullRequest {
            repository: repository.to_owned(),
            number: self.number,
            title: self.title,
            url: self.url,
            author: self.author.map(|author| author.login),
            is_draft: self.is_draft,
            is_personal: is_personal(repository),
            head: self.head_ref_oid,
            head_branch: self.head_ref_name,
            base_branch: self.base_ref_name,
            additions: self.additions,
            deletions: self.deletions,
        }
    }
}

#[derive(Deserialize)]
struct Login {
    login: String,
}

#[derive(Deserialize)]
struct Comparison {
    #[serde(default)]
    files: Vec<ComparedFile>,
}

#[derive(Deserialize)]
struct ComparedFile {
    filename: String,
}

#[derive(Deserialize)]
struct GitHubFile {
    filename: String,
    sha: Option<String>,
    previous_filename: Option<String>,
    status: String,
    additions: u64,
    deletions: u64,
    patch: Option<String>,
}

impl GitHubFile {
    fn into_file(self) -> File {
        File {
            hunks: self.patch.as_deref().map(hunks).unwrap_or_default(),
            path: self.filename,
            previous_path: self.previous_filename,
            sha: self.sha,
            status: self.status,
            additions: self.additions,
            deletions: self.deletions,
        }
    }
}
