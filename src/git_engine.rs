use anyhow::{Context, Result};
use chrono::{DateTime, TimeZone, Utc};
use git2::{BranchType, Repository, StatusOptions};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct CommitInfo {
    pub id: String,
    pub message: String,
    pub author: String,
    pub timestamp: DateTime<Utc>,
    pub is_merge: bool,
}

#[derive(Debug, Clone)]
pub struct BranchInfo {
    pub name: String,
    pub is_head: bool,
}

#[derive(Debug, Clone)]
pub struct ContributorInfo {
    pub name: String,
    pub commit_count: usize,
    pub color_index: usize,
}

#[derive(Debug, Clone)]
pub struct GitData {
    pub repo_name: String,
    pub current_branch: String,
    pub commits: Vec<CommitInfo>,
    pub branches: Vec<BranchInfo>,
    pub contributors: Vec<ContributorInfo>,
    pub has_conflicts: bool,
    pub commit_rate: f64,
    pub total_commits: usize,
    pub merge_count: usize,
}

pub struct GitEngine {
    repo: Repository,
}

impl GitEngine {
    pub fn new(path: &str) -> Result<Self> {
        let repo = Repository::discover(path)
            .context("Not a git repository. Run gitpulse from inside a git repo.")?;
        Ok(Self { repo })
    }

    pub fn collect(&self) -> Result<GitData> {
        let repo_name = self.get_repo_name();
        let current_branch = self.get_current_branch();
        let commits = self.get_commits(500)?;
        let branches = self.get_branches()?;
        let contributors = self.get_contributors(&commits);
        let has_conflicts = self.check_conflicts();
        let commit_rate = self.calculate_commit_rate(&commits);
        let merge_count = commits.iter().filter(|c| c.is_merge).count();
        let total_commits = commits.len();

        Ok(GitData {
            repo_name,
            current_branch,
            commits,
            branches,
            contributors,
            has_conflicts,
            commit_rate,
            total_commits,
            merge_count,
        })
    }

    fn get_repo_name(&self) -> String {
        self.repo
            .workdir()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string()
    }

    fn get_current_branch(&self) -> String {
        self.repo
            .head()
            .ok()
            .and_then(|head| head.shorthand().map(|s| s.to_string()))
            .unwrap_or_else(|| "HEAD".to_string())
    }

    fn get_commits(&self, limit: usize) -> Result<Vec<CommitInfo>> {
        let mut revwalk = self.repo.revwalk()?;
        let _ = revwalk.push_head();
        revwalk.set_sorting(git2::Sort::TIME)?;

        let mut commits = Vec::new();
        for (i, oid_result) in revwalk.enumerate() {
            if i >= limit {
                break;
            }
            let oid = match oid_result {
                Ok(o) => o,
                Err(_) => continue,
            };
            let commit = match self.repo.find_commit(oid) {
                Ok(c) => c,
                Err(_) => continue,
            };

            let message = commit.summary().unwrap_or("no message").to_string();
            let author = commit.author().name().unwrap_or("unknown").to_string();
            let timestamp = Utc
                .timestamp_opt(commit.time().seconds(), 0)
                .single()
                .unwrap_or_else(Utc::now);
            let is_merge = commit.parent_count() > 1;
            let id = format!("{:.7}", oid);

            commits.push(CommitInfo {
                id,
                message,
                author,
                timestamp,
                is_merge,
            });
        }

        Ok(commits)
    }

    fn get_branches(&self) -> Result<Vec<BranchInfo>> {
        let mut branches = Vec::new();
        let current = self.get_current_branch();

        if let Ok(branch_iter) = self.repo.branches(Some(BranchType::Local)) {
            for branch_result in branch_iter {
                if let Ok((branch, _)) = branch_result {
                    let name = branch
                        .name()
                        .unwrap_or(None)
                        .unwrap_or("unknown")
                        .to_string();
                    let is_head = name == current;
                    branches.push(BranchInfo { name, is_head });
                }
            }
        }

        if branches.is_empty() {
            branches.push(BranchInfo {
                name: current,
                is_head: true,
            });
        }

        Ok(branches)
    }

    fn get_contributors(&self, commits: &[CommitInfo]) -> Vec<ContributorInfo> {
        let mut counts: HashMap<String, usize> = HashMap::new();
        for commit in commits {
            *counts.entry(commit.author.clone()).or_insert(0) += 1;
        }

        let mut contributors: Vec<ContributorInfo> = counts
            .into_iter()
            .enumerate()
            .map(|(i, (name, count))| ContributorInfo {
                name,
                commit_count: count,
                color_index: i % 8,
            })
            .collect();

        contributors.sort_by(|a, b| b.commit_count.cmp(&a.commit_count));
        contributors.truncate(12);
        contributors
    }

    fn check_conflicts(&self) -> bool {
        let mut opts = StatusOptions::new();
        opts.include_untracked(false);
        self.repo
            .statuses(Some(&mut opts))
            .map(|statuses| statuses.iter().any(|s| s.status().is_conflicted()))
            .unwrap_or(false)
    }

    fn calculate_commit_rate(&self, commits: &[CommitInfo]) -> f64 {
        if commits.len() < 2 {
            return commits.len() as f64;
        }
        let now = Utc::now();
        let one_hour_ago = now - chrono::Duration::hours(1);
        let recent = commits
            .iter()
            .filter(|c| c.timestamp > one_hour_ago)
            .count();
        recent as f64
    }
}
