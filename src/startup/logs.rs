use std::{
    env, fs,
    fs::OpenOptions,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::OnceLock,
};

const LIMIT: u64 = 1024 * 1024;
const FILES: [&str; 3] = ["launcher.log", "backend.log", "crash.log"];
static DIRECTORY: OnceLock<PathBuf> = OnceLock::new();

fn state_directory() -> Option<PathBuf> {
    let absolute = |name| {
        env::var_os(name)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    if cfg!(windows) {
        absolute("LOCALAPPDATA").map(|p| p.join("SkyLauncher"))
    } else {
        absolute("XDG_STATE_HOME")
            .or_else(|| absolute("HOME").map(|p| p.join(".local/state")))
            .map(|p| p.join("skylauncher"))
    }
}

pub(super) fn directory() -> Option<&'static Path> {
    DIRECTORY.get().map(PathBuf::as_path)
}

pub(super) fn init(debug: bool, worker: bool) -> io::Result<()> {
    let primary = worker
        .then(|| env::var_os("SKYLAUNCHER_WORKER_LOGS"))
        .flatten()
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| state_directory().map(|p| p.join("logs")));
    let setup = |path: &Path| {
        fs::create_dir_all(path)?;
        for file in FILES {
            append(path, file, "", LIMIT)?;
        }
        Ok::<(), io::Error>(())
    };
    let dir = match primary.as_deref().map(setup) {
        Some(Ok(())) => primary.unwrap_or_default(),
        failure => {
            // Use an OS-created, private directory rather than a predictable shared temp path.
            let fallback = tempfile::Builder::new()
                .prefix("skylauncher-logs-")
                .tempdir()?;
            setup(fallback.path())?;
            let path = fallback.keep();
            let _ = append(
                &path,
                "launcher.log",
                &format!("Ruta de logs habitual no disponible: {failure:?}\n"),
                LIMIT,
            );
            path
        }
    };
    let _ = DIRECTORY.set(dir);
    let _ = log::set_logger(&GraphicsLogger);
    log::set_max_level(if debug {
        log::LevelFilter::Debug
    } else {
        log::LevelFilter::Info
    });
    Ok(())
}

pub(super) fn launcher(message: impl std::fmt::Display) {
    record("launcher.log", message);
}

pub(super) fn crash(message: impl std::fmt::Display) {
    record("crash.log", message);
}

pub(super) fn backend(message: impl std::fmt::Display) {
    record("backend.log", message);
}

fn record(filename: &str, message: impl std::fmt::Display) {
    let timestamp = time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_else(|_| "UTC no disponible".into());
    let text = format!("{timestamp} pid={} {message}\n", std::process::id());
    if let Some(dir) = directory() {
        if append(dir, filename, &text, LIMIT).is_ok() {
            return;
        }
    }
    #[cfg(not(test))]
    let _ = writeln!(io::stderr(), "{text}");
}

fn append(dir: &Path, filename: &str, text: &str, limit: u64) -> io::Result<()> {
    // All instances (including renderer workers) serialize rotation and writes.
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(dir.join(format!("{filename}.lock")))?;
    lock.lock()?;
    let path = dir.join(filename);
    if path
        .metadata()
        .is_ok_and(|info| info.len() + text.len() as u64 > limit)
        && fs::rename(&path, dir.join(format!("{filename}.1"))).is_err()
    {
        // A Windows reader can deny renaming while allowing writes.
        // Continue with a bounded active file and retain the prior generation.
        OpenOptions::new().write(true).truncate(true).open(&path)?;
    }
    let end = text.floor_char_boundary(text.len().min(limit as usize));
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?
        .write_all(&text.as_bytes()[..end])
}

// Only UI/graphics dependencies are allowed to write here. HTTP, Minecraft,
// command arguments, configuration and serialized protocol messages are excluded.
struct GraphicsLogger;

impl log::Log for GraphicsLogger {
    fn enabled(&self, record: &log::Metadata<'_>) -> bool {
        let target = record.target();
        ["eframe", "glutin", "egui_glow", "egui_wgpu", "wgpu_hal"]
            .iter()
            .any(|prefix| target == *prefix || target.starts_with(&format!("{prefix}::")))
    }

    fn log(&self, record: &log::Record<'_>) {
        if self.enabled(record.metadata()) {
            launcher(format_args!(
                "{} {}: {}",
                record.level(),
                record.target(),
                record.args()
            ));
        }
    }

    fn flush(&self) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotation_keeps_only_the_current_and_previous_generation() {
        let dir = tempfile::tempdir().unwrap();
        for text in ["first\n", "second\n", "third\n"] {
            append(dir.path(), "launcher.log", text, 9).unwrap();
        }
        assert_eq!(
            fs::read_to_string(dir.path().join("launcher.log")).unwrap(),
            "third\n"
        );
        assert_eq!(
            fs::read_to_string(dir.path().join("launcher.log.1")).unwrap(),
            "second\n"
        );
    }

    #[cfg(windows)]
    #[test]
    fn rotation_keeps_writing_when_a_viewer_denies_rename() {
        use std::os::windows::fs::OpenOptionsExt;

        let dir = tempfile::tempdir().unwrap();
        let name = "launcher.log";
        append(dir.path(), name, "old\n", 9).unwrap();
        append(dir.path(), name, "to rotate\n", 9).unwrap();
        // FILE_SHARE_READ | FILE_SHARE_WRITE, without FILE_SHARE_DELETE.
        let viewer = OpenOptions::new()
            .read(true)
            .share_mode(3)
            .open(dir.path().join(name))
            .unwrap();
        append(dir.path(), name, "next\n", 9).unwrap();
        assert_eq!(fs::read_to_string(dir.path().join(name)).unwrap(), "next\n");
        assert_eq!(
            fs::read_to_string(dir.path().join("launcher.log.1")).unwrap(),
            "old\n"
        );
        drop(viewer);
    }
}
