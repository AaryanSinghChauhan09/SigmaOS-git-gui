#![forbid(unsafe_code)]
//! sigmaos-git-gui — terminal git client for SigmaOS.
use sigmaos_git_gui::*;
use std::process::exit;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("open") => {
            let id = args.get(1).cloned().unwrap_or_default();
            let path = args.get(2).cloned().unwrap_or_default();
            let mut mgr = GitGuiManager::new();
            match mgr.open_session(&id, &path) {
                Ok(_) => println!("session {id} opened on {path}"),
                Err(e) => {
                    eprintln!("error: {e}");
                    exit(1);
                }
            }
        }
        Some("list") => {
            let mgr = GitGuiManager::new();
            println!("sessions: {}", mgr.active_sessions());
            match GitGuiManager::load_bookmarks() {
                Ok(bm) => {
                    for b in bm {
                        println!("bookmark: {} -> {}", b.name, b.path.display());
                    }
                }
                Err(e) => eprintln!("error loading bookmarks: {e}"),
            }
        }
        Some("bookmark") => {
            let name = args.get(1).cloned().unwrap_or_default();
            let path = args.get(2).cloned().unwrap_or_default();
            let pinned = args.get(3).map(|s| s == "pinned").unwrap_or(false);
            let mut mgr = GitGuiManager::new();
            match mgr
                .add_bookmark(&name, &path, pinned)
                .and_then(|_| mgr.save())
            {
                Ok(_) => println!("bookmark {name} saved"),
                Err(e) => {
                    eprintln!("error: {e}");
                    exit(1);
                }
            }
        }
        _ => {
            println!("Usage: sigmaos-git-gui <command>");
            println!("  open <id> <repo-path>");
            println!("  bookmark <name> <path> [pinned]");
            println!("  list");
        }
    }
}
