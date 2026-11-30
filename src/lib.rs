#![forbid(unsafe_code)]
//! SigmaOS Git GUI: terminal git client session and repository management.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum GitGuiError {
    #[error("repository not found: {0}")]
    RepoNotFound(String),
    #[error("invalid path: {0}")]
    InvalidPath(String),
    #[error("session already exists: {0}")]
    DuplicateSession(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum SessionState {
    #[default]
    Idle,
    Browsing,
    Reviewing,
    Committing,
    Pushing,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitSession {
    pub id: String,
    pub repo_path: PathBuf,
    pub state: SessionState,
    pub selected_file: Option<String>,
    pub commit_message: String,
}

impl GitSession {
    pub fn new(id: &str, repo_path: &str) -> Result<Self, GitGuiError> {
        if id.is_empty() {
            return Err(GitGuiError::InvalidPath(
                "session id cannot be empty".into(),
            ));
        }
        let path = PathBuf::from(repo_path);
        if repo_path.is_empty() || !path.exists() {
            return Err(GitGuiError::InvalidPath(format!(
                "repository path does not exist: {repo_path}"
            )));
        }
        Ok(Self {
            id: id.into(),
            repo_path: path,
            state: SessionState::Idle,
            selected_file: None,
            commit_message: String::new(),
        })
    }

    pub fn select_file(&mut self, path: &str) -> Result<(), GitGuiError> {
        let full = self.repo_path.join(path);
        if !full.exists() {
            return Err(GitGuiError::InvalidPath(format!("file not found: {path}")));
        }
        self.selected_file = Some(path.to_string());
        self.state = SessionState::Browsing;
        Ok(())
    }

    pub fn set_commit_message(&mut self, msg: &str) -> Result<(), GitGuiError> {
        if msg.trim().is_empty() {
            return Err(GitGuiError::InvalidPath(
                "commit message cannot be empty".into(),
            ));
        }
        self.commit_message = msg.to_string();
        self.state = SessionState::Committing;
        Ok(())
    }

    pub fn mark_pushing(&mut self) {
        self.state = SessionState::Pushing;
    }

    pub fn reset(&mut self) {
        self.state = SessionState::Idle;
        self.selected_file = None;
        self.commit_message.clear();
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepoBookmark {
    pub name: String,
    pub path: PathBuf,
    pub pinned: bool,
}

#[derive(Debug, Default)]
pub struct GitGuiManager {
    pub sessions: BTreeMap<String, GitSession>,
    pub bookmarks: Vec<RepoBookmark>,
}

impl GitGuiManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open_session(&mut self, id: &str, path: &str) -> Result<(), GitGuiError> {
        if self.sessions.contains_key(id) {
            return Err(GitGuiError::DuplicateSession(id.into()));
        }
        let session = GitSession::new(id, path)?;
        self.sessions.insert(id.into(), session);
        Ok(())
    }

    pub fn get_session(&self, id: &str) -> Result<&GitSession, GitGuiError> {
        self.sessions
            .get(id)
            .ok_or_else(|| GitGuiError::RepoNotFound(id.into()))
    }

    pub fn get_session_mut(&mut self, id: &str) -> Result<&mut GitSession, GitGuiError> {
        self.sessions
            .get_mut(id)
            .ok_or_else(|| GitGuiError::RepoNotFound(id.into()))
    }

    pub fn close_session(&mut self, id: &str) -> Result<(), GitGuiError> {
        self.sessions
            .remove(id)
            .map(|_| ())
            .ok_or_else(|| GitGuiError::RepoNotFound(id.into()))
    }

    pub fn add_bookmark(
        &mut self,
        name: &str,
        path: &str,
        pinned: bool,
    ) -> Result<(), GitGuiError> {
        if name.is_empty() || path.is_empty() {
            return Err(GitGuiError::InvalidPath(
                "bookmark name and path cannot be empty".into(),
            ));
        }
        self.bookmarks.push(RepoBookmark {
            name: name.into(),
            path: PathBuf::from(path),
            pinned,
        });
        Ok(())
    }

    pub fn pinned_bookmarks(&self) -> Vec<&RepoBookmark> {
        self.bookmarks.iter().filter(|b| b.pinned).collect()
    }

    pub fn active_sessions(&self) -> usize {
        self.sessions.len()
    }

    pub fn state_dir() -> PathBuf {
        let base = std::env::var("XDG_STATE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                let mut p = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/tmp"));
                p.push(".local/state");
                p
            });
        base.join("sigmaos/git-gui")
    }

    pub fn save(&self) -> Result<(), GitGuiError> {
        let dir = Self::state_dir();
        fs::create_dir_all(&dir)?;
        let bookmarks: Vec<RepoBookmark> = self
            .bookmarks
            .iter()
            .filter(|b| {
                // Sessions are runtime-only; persist bookmarks only.
                let _ = b;
                true
            })
            .cloned()
            .collect();
        let data = serde_json::to_string_pretty(&bookmarks)?;
        fs::write(dir.join("bookmarks.json"), data)?;
        Ok(())
    }

    pub fn load_bookmarks() -> Result<Vec<RepoBookmark>, GitGuiError> {
        let path = Self::state_dir().join("bookmarks.json");
        if !path.exists() {
            return Ok(vec![]);
        }
        let raw = fs::read_to_string(path)?;
        Ok(serde_json::from_str(&raw)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_repo() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("sigmaos-git-gui-test-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        dir
    }

    #[test]
    fn test_session_creation_aaa() {
        // Arrange
        let repo = tmp_repo();
        // Act
        let s = GitSession::new("s1", repo.to_str().unwrap()).unwrap();
        // Assert
        assert_eq!(s.state, SessionState::Idle);
        assert!(s.selected_file.is_none());
    }

    #[test]
    fn test_session_invalid_path_aaa() {
        // Arrange / Act
        let res = GitSession::new("s1", "/nonexistent/path/xyz");
        // Assert
        assert!(matches!(res, Err(GitGuiError::InvalidPath(_))));
    }

    #[test]
    fn test_session_empty_id_aaa() {
        // Arrange / Act
        let res = GitSession::new("", "/tmp");
        // Assert
        assert!(res.is_err());
    }

    #[test]
    fn test_select_file_aaa() {
        // Arrange
        let repo = tmp_repo();
        fs::write(repo.join("file.txt"), "hi").unwrap();
        let mut s = GitSession::new("s1", repo.to_str().unwrap()).unwrap();
        // Act
        s.select_file("file.txt").unwrap();
        // Assert
        assert_eq!(s.selected_file.as_deref(), Some("file.txt"));
        assert_eq!(s.state, SessionState::Browsing);
    }

    #[test]
    fn test_select_missing_file_aaa() {
        // Arrange
        let repo = tmp_repo();
        let mut s = GitSession::new("s1", repo.to_str().unwrap()).unwrap();
        // Act
        let res = s.select_file("nope.txt");
        // Assert
        assert!(res.is_err());
    }

    #[test]
    fn test_commit_message_empty_rejected_aaa() {
        // Arrange
        let repo = tmp_repo();
        let mut s = GitSession::new("s1", repo.to_str().unwrap()).unwrap();
        // Act
        let res = s.set_commit_message("   ");
        // Assert
        assert!(res.is_err());
        assert_eq!(s.state, SessionState::Idle);
    }

    #[test]
    fn test_commit_message_sets_state_aaa() {
        // Arrange
        let repo = tmp_repo();
        let mut s = GitSession::new("s1", repo.to_str().unwrap()).unwrap();
        // Act
        s.set_commit_message("fix bug").unwrap();
        // Assert
        assert_eq!(s.commit_message, "fix bug");
        assert_eq!(s.state, SessionState::Committing);
    }

    #[test]
    fn test_state_transitions_aaa() {
        // Arrange
        let repo = tmp_repo();
        let mut s = GitSession::new("s1", repo.to_str().unwrap()).unwrap();
        // Act / Assert
        s.mark_pushing();
        assert_eq!(s.state, SessionState::Pushing);
        s.reset();
        assert_eq!(s.state, SessionState::Idle);
    }

    #[test]
    fn test_manager_open_duplicate_aaa() {
        // Arrange
        let repo = tmp_repo();
        let mut mgr = GitGuiManager::new();
        mgr.open_session("s1", repo.to_str().unwrap()).unwrap();
        // Act
        let res = mgr.open_session("s1", repo.to_str().unwrap());
        // Assert
        assert!(matches!(res, Err(GitGuiError::DuplicateSession(_))));
    }

    #[test]
    fn test_manager_get_missing_aaa() {
        // Arrange
        let mgr = GitGuiManager::new();
        // Act
        let res = mgr.get_session("missing");
        // Assert
        assert!(matches!(res, Err(GitGuiError::RepoNotFound(_))));
    }

    #[test]
    fn test_manager_close_session_aaa() {
        // Arrange
        let repo = tmp_repo();
        let mut mgr = GitGuiManager::new();
        mgr.open_session("s1", repo.to_str().unwrap()).unwrap();
        // Act
        mgr.close_session("s1").unwrap();
        // Assert
        assert_eq!(mgr.active_sessions(), 0);
    }

    #[test]
    fn test_bookmark_pinned_filter_aaa() {
        // Arrange
        let mut mgr = GitGuiManager::new();
        mgr.add_bookmark("main", "/repo/main", true).unwrap();
        mgr.add_bookmark("other", "/repo/other", false).unwrap();
        // Act
        let pinned = mgr.pinned_bookmarks();
        // Assert
        assert_eq!(pinned.len(), 1);
        assert_eq!(pinned[0].name, "main");
    }

    #[test]
    fn test_bookmark_empty_rejected_aaa() {
        // Arrange
        let mut mgr = GitGuiManager::new();
        // Act
        let res = mgr.add_bookmark("", "/path", true);
        // Assert
        assert!(res.is_err());
    }

    #[test]
    fn test_session_json_roundtrip_aaa() {
        // Arrange
        let repo = tmp_repo();
        let s = GitSession::new("s1", repo.to_str().unwrap()).unwrap();
        // Act
        let json = serde_json::to_string(&s).unwrap();
        let back: GitSession = serde_json::from_str(&json).unwrap();
        // Assert
        assert_eq!(back.id, "s1");
        assert_eq!(back.state, SessionState::Idle);
    }
}
