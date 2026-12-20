//! Publish complete recovery files with a same-directory rename. Manual saves
//! and named projects are never candidates for automatic rotation.
use super::*;
use project::Project;
use std::{
    fs,
    path::{Path, PathBuf},
    time::{Instant, SystemTime, UNIX_EPOCH},
};
const DIR: &str = ".vay-recovery";
const PERIOD: Duration = Duration::from_secs(20);

fn entries(root: &Path) -> Vec<PathBuf> {
    let mut files = vec![];
    if let Ok(list) = fs::read_dir(root) {
        for e in list.flatten() {
            if !e.file_type().is_ok_and(|t| t.is_file()) {
                continue;
            }
            let name = e.file_name();
            let s = name.to_string_lossy();
            if s.strip_prefix("auto-")
                .and_then(|v| v.strip_suffix(".json"))
                .is_some_and(|v| v.len() == 20 && v.bytes().all(|b| b.is_ascii_digit()))
            {
                files.push(e.path());
            }
        }
    }
    files.sort_unstable_by(|a, b| b.cmp(a));
    files
}
fn write(root: &Path, p: &Project) -> Result<(), String> {
    let err = |e: std::io::Error| e.to_string();
    fs::create_dir_all(root).map_err(err)?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let path = root.join(format!("auto-{stamp:020}.json"));
    let tmp = path.with_extension("partial");
    p.write(&tmp)?;
    fs::rename(tmp, &path).map_err(err)?;
    for file in entries(root).into_iter().skip(8) {
        let _ = fs::remove_file(file);
    }
    Ok(())
}

#[derive(Default)]
pub struct Recovery {
    last: Option<Project>,
    next: Option<Instant>,
    pub status: String,
    recent: Vec<(String, PathBuf)>,
}
impl Recovery {
    pub fn scan(&mut self) {
        self.recent = entries(Path::new(DIR))
            .into_iter()
            .take(8)
            .filter_map(|p| {
                let project = Project::read(&p).ok()?;
                let title = match project {
                    Project::Canvas { level, .. } => level.title,
                    Project::DropLab { .. } => "Drop Lab".to_string(),
                    Project::SignalRun { .. } => "Signal Run".to_string(),
                };
                let elapsed = p
                    .metadata()
                    .ok()?
                    .modified()
                    .ok()?
                    .elapsed()
                    .unwrap_or_default()
                    .as_secs();
                let age = if elapsed < 60 {
                    "Just now".into()
                } else if elapsed < 3600 {
                    format!("{} min ago", elapsed / 60)
                } else {
                    format!("{} h ago", elapsed / 3600)
                };
                Some((format!("{title}    ·    {age}"), p))
            })
            .collect();
    }
    pub fn menu(&self, ui: &mut egui::Ui) -> Option<PathBuf> {
        let mut picked = None;
        if !self.recent.is_empty() {
            egui::CollapsingHeader::new(format!("Recover unsaved work  ·  {}", self.recent.len()))
                .show(ui, |ui| {
                    for (name, path) in &self.recent {
                        if ui
                            .button(name)
                            .on_hover_text(path.display().to_string())
                            .clicked()
                        {
                            picked = Some(path.clone());
                        }
                    }
                });
        }
        picked
    }
}
impl DropLab {
    pub fn checkpoint(&mut self) {
        if self.workspace.player || self.workspace.start || self.recovery.last.is_none() {
            return;
        }
        let p = self.snapshot();
        if self.recovery.last.as_ref() == Some(&p) {
            return;
        }
        match write(Path::new(DIR), &p) {
            Ok(()) => {
                self.recovery.last = Some(p);
                self.recovery.status = "Recovery saved".into();
            }
            Err(e) => self.recovery.status = format!("Recovery failed · {e}"),
        }
    }
    pub fn monitor(&mut self, ctx: &egui::Context) {
        if self.workspace.player || self.workspace.start {
            return;
        }
        let now = Instant::now();
        if self.recovery.next.is_none_or(|t| now >= t) {
            self.checkpoint();
            self.recovery.next = Some(now + PERIOD);
        }
        ctx.request_repaint_after(self.recovery.next.unwrap().saturating_duration_since(now));
    }
    pub fn track(&mut self, p: &Project) {
        self.recovery.last = Some(p.clone());
        self.recovery.next = None;
        self.recovery.status.clear();
    }
}
#[test]
fn interrupted_write_and_rotation() {
    let root = std::env::temp_dir().join(format!("vay-recovery-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    fs::write(root.join("auto-00000000000000000001.partial"), b"{").unwrap();
    fs::write(root.join("personal.json"), b"keep").unwrap();
    for _ in 0..10 {
        write(&root, &Project::copper()).unwrap();
        std::thread::sleep(Duration::from_millis(2));
    }
    let files = entries(&root);
    assert_eq!(files.len(), 8);
    for f in files {
        assert_eq!(Project::read(&f).unwrap(), Project::copper())
    }
    assert_eq!(fs::read(root.join("personal.json")).unwrap(), b"keep");
    fs::remove_dir_all(root).unwrap();
}
