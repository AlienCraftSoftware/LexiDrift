//! Turns a page into a PDF with Microsoft Edge, which comes with Windows. Everything happens on this computer.

use crate::store::Store;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const LONGEST: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Saved {
    Pdf(PathBuf),
    /// Edge is not here, so this page opens in the browser, which can print it.
    Page(PathBuf),
}

impl Saved {
    pub fn path(&self) -> &Path {
        let (Self::Pdf(path) | Self::Page(path)) = self;
        path
    }
}

/// Saves the report in the data folder. Takes a few seconds, so it must not run where the window is drawn.
pub fn save(store: &Store, page: &str, now: &jiff::Zoned) -> Result<Saved, String> {
    match find_edge() {
        Some(edge) => {
            Ok(Saved::Pdf(store.save_report(&print(&edge, page, &WorkFolder::new()?)?, "pdf", now)?))
        }
        None => Ok(Saved::Page(store.save_report(page.as_bytes(), "html", now)?)),
    }
}

/// Opens the file with the program the person chose for it.
pub fn open(path: &Path) -> Result<(), String> {
    let opener = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    Command::new(opener).arg(path).spawn().map(drop).map_err(|e| e.to_string())
}

fn find_edge() -> Option<PathBuf> {
    let windows = ["ProgramFiles(x86)", "ProgramFiles"]
        .iter()
        .filter_map(std::env::var_os)
        .map(|folder| Path::new(&folder).join("Microsoft/Edge/Application/msedge.exe"));
    let others =
        ["/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge", "/usr/bin/microsoft-edge"];
    windows.chain(others.map(PathBuf::from)).find(|edge| edge.is_file())
}

/// The page holds typed words, so its folder goes away again, whatever happens.
struct WorkFolder(PathBuf);

impl WorkFolder {
    fn new() -> Result<Self, String> {
        let started = jiff::Timestamp::now().as_nanosecond();
        let path = std::env::temp_dir().join(format!("lexidrift-print-{}-{started}", std::process::id()));
        fs::create_dir(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Self(path))
    }
}

impl Drop for WorkFolder {
    fn drop(&mut self) {
        // Edge may hold its files for a moment after it has ended.
        for _ in 0..20 {
            if fs::remove_dir_all(&self.0).is_ok() || !self.0.exists() {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

fn print(edge: &Path, page: &str, folder: &WorkFolder) -> Result<Vec<u8>, String> {
    let (html, pdf) = (folder.0.join("report.html"), folder.0.join("report.pdf"));
    fs::write(&html, page).map_err(|e| e.to_string())?;
    let option = |name: &str, path: &Path| {
        let mut option = OsString::from(name);
        option.push(path);
        option
    };
    let edge = Command::new(edge)
        .args(["--headless", "--no-first-run", "--disable-extensions", "--disable-sync"])
        .args(["--disable-background-networking", "--disable-component-update", "--no-pdf-header-footer"])
        // A profile of its own, so an open Edge does not take over the job.
        .arg(option("--user-data-dir=", &folder.0.join("edge")))
        .arg(option("--print-to-pdf=", &pdf))
        .arg(&html)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    wait(edge)?;
    fs::read(&pdf).map_err(|e| format!("Microsoft Edge: {e}"))
}

fn wait(mut edge: Child) -> Result<(), String> {
    let started = Instant::now();
    while edge.try_wait().map_err(|e| e.to_string())?.is_none() {
        if started.elapsed() > LONGEST {
            let _ = edge.kill();
            let _ = edge.wait();
            return Err(format!("Microsoft Edge: > {} s", LONGEST.as_secs()));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edge_makes_a_pdf_and_leaves_nothing_behind() {
        let Some(edge) = find_edge() else { return };
        let folder = WorkFolder::new().unwrap();
        let path = folder.0.clone();
        let pdf = print(&edge, "<!doctype html><title>x</title><p>x", &folder).unwrap();
        assert!(pdf.starts_with(b"%PDF"));
        drop(folder);
        assert!(!path.exists());
    }
}
