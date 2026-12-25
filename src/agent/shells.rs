// SPDX-License-Identifier: GPL-3.0-or-later
//! Commands an agent left running in the background: find each one's processes by the mark
//! its harness puts on them, then remember only the outer PID and start time. The display
//! checks those PIDs so a finished command disappears without another hook.
//!
//! Codex tags a command's environment with its thread and tool call. Claude Code names a
//! task when a command goes to the background and points that command's stdout at
//! `.../tasks/ID.output`. A foreground command writes to such a file too, so the file alone
//! proves nothing: only IDs the harness reported as background are looked up.
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::Read,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Process {
    pid: u32,
    parent: u32,
    start: u64,
}

fn stat(root: &Path, pid: u32) -> Option<Process> {
    let text = fs::read_to_string(root.join(pid.to_string()).join("stat")).ok()?;
    let (_, tail) = text.rsplit_once(')')?;
    let fields: Vec<_> = tail.split_whitespace().collect();
    if matches!(*fields.first()?, "Z" | "X") {
        return None;
    }
    Some(Process {
        pid,
        parent: fields.get(1)?.parse().ok()?,
        start: fields.get(19)?.parse().ok()?,
    })
}

/// The outer process of every command `key` recognises, given a process's /proc directory.
/// Processes with the same key are one command; the observer and its ancestors are not.
fn roots(root: &Path, observer: u32, key: impl Fn(&Path) -> Option<Vec<u8>>) -> Vec<Process> {
    let mut excluded = HashSet::new();
    let mut pid = observer;
    while pid > 0 && excluded.len() < 64 && excluded.insert(pid) {
        let Some(p) = stat(root, pid) else { break };
        pid = p.parent;
    }
    let mut groups: HashMap<Vec<u8>, Vec<Process>> = HashMap::new();
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    for entry in entries.flatten() {
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|p| p.parse::<u32>().ok())
        else {
            continue;
        };
        if excluded.contains(&pid) {
            continue;
        }
        let Some(key) = key(&entry.path()) else {
            continue;
        };
        if let Some(p) = stat(root, pid) {
            groups.entry(key).or_default().push(p);
        }
    }
    let mut out = Vec::new();
    for group in groups.values() {
        let pids: HashSet<_> = group.iter().map(|p| p.pid).collect();
        // Sandbox, shell and its children are one command. Its outer process survives
        // while the command is running, even if the shell execs a program.
        out.extend(group.iter().filter(|p| !pids.contains(&p.parent)).copied());
    }
    out.sort_by_key(|p| p.pid);
    out.truncate(super::MAX_AGENTS as usize);
    out
}

/// The tool call a process belongs to, if it runs for this Codex thread.
fn codex_call(proc: &Path, thread: &str) -> Option<Vec<u8>> {
    let mut env = Vec::new();
    let file = fs::File::open(proc.join("environ")).ok()?;
    file.take(65536).read_to_end(&mut env).ok()?;
    let var = |name: &str| {
        env.split(|b| *b == 0)
            .find_map(|v| v.strip_prefix(name.as_bytes())?.strip_prefix(b"="))
    };
    let call = var("CODEX_TOOL_CALL_ID")?;
    (var("CODEX_THREAD_ID")? == thread.as_bytes() && !call.is_empty() && call.len() <= 256)
        .then(|| call.to_vec())
}

/// The Claude Code task a process writes its output to, if it is one of `ids`.
fn claude_task(proc: &Path, ids: &[&str]) -> Option<Vec<u8>> {
    let out = fs::read_link(proc.join("fd/1")).ok()?;
    let id = out.file_name()?.to_str()?.strip_suffix(".output")?;
    (out.parent()?.ends_with("tasks") && ids.contains(&id)).then(|| id.into())
}

fn path(win: u64) -> Option<PathBuf> {
    Some(super::feed::dir().ok()?.join(format!("shells-{win}")))
}

fn store(win: u64, processes: &[Process]) {
    let Some(path) = path(win) else { return };
    let text: String = processes
        .iter()
        .map(|p| format!("{} {}\n", p.pid, p.start))
        .collect();
    let tmp = path.with_extension("new");
    let _ = fs::write(&tmp, text).and_then(|_| fs::rename(tmp, path));
}

/// The remembered commands that still run; `None` when nothing was ever recorded.
fn running(win: u64) -> Option<Vec<Process>> {
    let text = fs::read_to_string(path(win)?).ok()?;
    let alive = |line: &str| {
        let (pid, start) = line.split_once(' ')?;
        let p = stat(Path::new("/proc"), pid.parse().ok()?)?;
        (p.start == start.parse::<u64>().ok()?).then_some(p)
    };
    Some(text.lines().filter_map(alive).collect())
}

/// Codex: everything this thread runs now.
pub(super) fn refresh(win: u64, thread: &str) {
    if !thread.is_empty() {
        let key = |proc: &Path| codex_call(proc, thread);
        store(win, &roots(Path::new("/proc"), std::process::id(), key));
    }
}

/// Claude Code: exactly these background tasks run now.
pub(super) fn set_tasks(win: u64, ids: &[&str]) {
    let key = |proc: &Path| claude_task(proc, ids);
    let none = ids.is_empty(); // the usual case, and no reason to walk /proc
    let found = (!none).then(|| roots(Path::new("/proc"), std::process::id(), key));
    store(win, &found.unwrap_or_default());
}

/// Claude Code: this command just went to the background.
pub(super) fn add_task(win: u64, id: &str) {
    let mut all = running(win).unwrap_or_default();
    let key = |proc: &Path| claude_task(proc, &[id]);
    for p in roots(Path::new("/proc"), std::process::id(), key) {
        if !all.contains(&p) {
            all.push(p);
        }
    }
    store(win, &all);
}

pub(super) fn count(win: u64) -> Option<u32> {
    Some(running(win)?.len().min(super::MAX_AGENTS as usize) as u32)
}

pub(super) fn clear(win: u64) {
    if let Some(path) = path(win) {
        let _ = fs::remove_file(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::Sandbox;

    #[test]
    fn an_exited_background_session_disappears_without_another_hook() {
        let _s = Sandbox::new("agent-shell-exit");
        let thread = format!("g13map-test-{}", std::process::id());
        let mut child = std::process::Command::new("sleep")
            .arg("0.25")
            .env("CODEX_THREAD_ID", &thread)
            .env("CODEX_TOOL_CALL_ID", "background-probe")
            .spawn()
            .unwrap();
        refresh(424242, &thread);
        assert_eq!(count(424242), Some(1));
        child.wait().unwrap();
        // No refresh: the stored PID is checked at display-read time.
        assert_eq!(count(424242), Some(0));
        clear(424242);
        assert_eq!(count(424242), None);
    }

    #[test]
    fn a_claude_task_counts_until_it_exits_and_a_foreground_command_never_does() {
        let _s = Sandbox::new("agent-claude-shells");
        let tasks = crate::config_dir().join("tasks");
        fs::create_dir_all(&tasks).unwrap();
        // Shaped like Claude Code's: a shell whose stdout is the task's file, with the
        // command as its child and the same stdout.
        let run = |id: &str, secs: &str| {
            std::process::Command::new("sh")
                .args(["-c", &format!("sleep {secs}; true")])
                .stdout(fs::File::create(tasks.join(format!("{id}.output"))).unwrap())
                .spawn()
                .unwrap()
        };
        let win = 424243;
        let (mut long, mut short, mut fore) = (run("b1", "2"), run("b2", "0.4"), run("f1", "2"));
        std::thread::sleep(std::time::Duration::from_millis(100));
        assert_eq!(count(win), None);
        add_task(win, "b1");
        add_task(win, "b2");
        add_task(win, "b2"); // a repeated report is one command
        assert_eq!(count(win), Some(2));
        short.wait().unwrap();
        assert_eq!(count(win), Some(1)); // gone without another hook
        set_tasks(win, &["b1", "f1"]);
        assert_eq!(count(win), Some(2)); // the harness's list decides
        set_tasks(win, &[]);
        assert_eq!(count(win), Some(0));
        for child in [&mut long, &mut fore] {
            child.wait().unwrap();
        }
    }

    #[test]
    fn wrappers_and_children_count_once_and_other_threads_do_not_count() {
        let _s = Sandbox::new("agent-shell-roots");
        let root = crate::config_dir().join("proc");
        let process = |pid, parent, start, thread, call| {
            let dir = root.join(format!("{pid}"));
            fs::create_dir_all(&dir).unwrap();
            let mut fields = vec!["0".to_string(); 20];
            fields[0] = "S".into();
            fields[1] = format!("{parent}");
            fields[19] = format!("{start}");
            fs::write(
                dir.join("stat"),
                format!("{pid} (shell with spaces) {}", fields.join(" ")),
            )
            .unwrap();
            fs::write(
                dir.join("environ"),
                format!("CODEX_THREAD_ID={thread}\0CODEX_TOOL_CALL_ID={call}\0"),
            )
            .unwrap();
        };
        process(101, 1, 77, "root", "a");
        process(102, 101, 78, "root", "a");
        process(201, 1, 88, "root", "b");
        process(301, 1, 99, "other", "c");
        process(401, 1, 100, "root", "observer");
        assert_eq!(
            roots(&root, 401, |proc| codex_call(proc, "root")),
            vec![
                Process {
                    pid: 101,
                    parent: 1,
                    start: 77
                },
                Process {
                    pid: 201,
                    parent: 1,
                    start: 88
                }
            ]
        );
        // A PID reused by the OS must not keep the old session alive.
        process(101, 1, 120, "root", "new");
        assert_ne!(stat(&root, 101).unwrap().start, 77);
    }
}
