use super::logs;
use serde_json::{json, Value};
use std::{
    io::{BufRead, BufReader, Read},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc::{self, Receiver},
    time::Duration,
};

const STARTUP_TIMEOUT: Duration = Duration::from_secs(12);

pub(crate) struct Backend {
    process: Child,
    #[cfg(windows)]
    job: Option<std::os::windows::io::OwnedHandle>,
}

pub(crate) struct Connection {
    pub(crate) child: Backend,
    pub(crate) input: ChildStdin,
    pub(crate) events: Receiver<Value>,
}

impl Backend {
    pub(crate) fn new(child: Child) -> Self {
        Self {
            process: child,
            #[cfg(windows)]
            job: None,
        }
    }

    pub(super) fn probe_exit(&mut self) -> Result<(), String> {
        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        loop {
            match self.process.try_wait() {
                Ok(Some(status)) if status.success() => return Ok(()),
                Ok(Some(status)) => {
                    return Err(format!("La comprobación de Python terminó con {status}"))
                }
                Ok(None) if std::time::Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(20))
                }
                Ok(None) => return Err("Python no terminó después de la comprobación".into()),
                Err(error) => {
                    return Err(format!("No se pudo consultar el estado de Python: {error}"))
                }
            }
        }
    }
}

impl Drop for Backend {
    fn drop(&mut self) {
        match self.process.try_wait() {
            Ok(Some(status)) => logs::backend(format_args!("Python terminó: {status}")),
            _ => {
                let _ = self.process.kill();
                match self.process.wait() {
                    Ok(status) => logs::backend(format_args!("Python terminó: {status}")),
                    Err(error) => logs::backend(format_args!(
                        "No se pudo recoger el proceso Python: {error}"
                    )),
                }
            }
        }
    }
}

pub(super) fn data_directory() -> Option<PathBuf> {
    std::env::var_os("MI_LAUNCHER_DATA")
        .map(PathBuf::from)
        .or_else(|| std::env::home_dir().map(|p| p.join(".mi-minecraft-launcher")))
}

pub(super) fn prepare_script(probe: bool) -> Result<PathBuf, String> {
    let cache =
        crate::runtime_cache_dir().ok_or("No se encontró el directorio de caché del usuario.")?;
    logs::launcher(format_args!("Caché del motor: {}", cache.display()));
    let prepare = || {
        let script = crate::backend_script_in(&cache, crate::BACKEND_SOURCE)?;
        if probe {
            tempfile::NamedTempFile::new_in(&cache)?;
        }
        Ok::<_, std::io::Error>(script)
    };
    prepare().map_err(|error| {
        format!(
            "No se pudo preparar el motor en la caché {}: {error}",
            cache.display()
        )
    })
}

pub(super) fn start(
    script: &Path,
    probe: bool,
    repaint: Option<eframe::egui::Context>,
    graphics_environment: &[(&str, Option<std::ffi::OsString>)],
) -> Result<(Connection, Value), String> {
    let python = crate::python_path();
    let mut command = Command::new(&python);
    command
        .arg("-u")
        .arg(script)
        .env("PYTHONIOENCODING", "utf-8")
        .env("SKYLAUNCHER_VERSION", env!("CARGO_PKG_VERSION"))
        .env(
            "SKYLAUNCHER_MICROSOFT_CLIENT_ID",
            crate::default_microsoft_client(),
        )
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (name, previous) in graphics_environment {
        if let Some(value) = previous {
            command.env(name, value);
        } else {
            command.env_remove(name);
        }
    }
    if probe {
        command.arg("--probe");
    } else {
        command.arg("--launcher-protocol");
    }
    #[cfg(windows)]
    super::windows::hide_console(&mut command);

    logs::backend(format_args!(
        "Iniciando Python: {python:?}, script={}",
        script.display()
    ));
    let mut child = Backend::new(command.spawn().map_err(|error| {
        let message = format!("No se pudo iniciar Python ({python:?}): {error}. Comprueba la instalación y MI_LAUNCHER_PYTHON.");
        logs::backend(&message);
        message
    })?);
    #[cfg(windows)]
    {
        match super::windows::backend_job(&child.process) {
            Ok(job) => child.job = Some(job),
            Err(error) => logs::backend(format_args!(
                "No se pudo asociar Python a un Job de limpieza: {error}"
            )),
        }
    }
    let input = child.process.stdin.take().ok_or("Falta stdin de Python")?;
    let output = child
        .process
        .stdout
        .take()
        .ok_or("Falta stdout de Python")?;
    let errors = child
        .process
        .stderr
        .take()
        .ok_or("Falta stderr de Python")?;
    let (stderr_done, stderr_drained) = mpsc::channel();
    std::thread::Builder::new()
        .name("python-stderr".into())
        .spawn(move || {
            capture_stderr(errors);
            let _ = stderr_done.send(());
        })
        .map_err(|error| format!("No se pudo leer stderr de Python: {error}"))?;

    let (ready, handshake) = mpsc::sync_channel(1);
    let (tx, events) = mpsc::channel();
    std::thread::Builder::new()
        .name("python-json".into())
        .spawn(move || {
            let mut ready = Some(ready);
            // Some Java installers can write non-JSON and use the system encoding.
            for line in BufReader::new(output).split(b'\n') {
                let Ok(line) = line else { break };
                if let Ok(event) = serde_json::from_slice::<Value>(&line) {
                    if let Some(sender) = ready.take() {
                        let _ = sender.send(event);
                        continue;
                    }
                    if tx.send(event).is_err() {
                        return;
                    }
                    if let Some(ctx) = &repaint {
                        ctx.request_repaint();
                    }
                }
            }
            let _ = tx.send(json!({"event":"backend_closed"}));
            if let Some(ctx) = &repaint {
                ctx.request_repaint();
            }
        })
        .map_err(|error| format!("No se pudo leer stdout de Python: {error}"))?;

    let result = handshake.recv_timeout(STARTUP_TIMEOUT);
    let report = match result {
        Ok(report) if report["event"] == "backend_ready" => report,
        _ => {
            let reason = match result {
                Err(mpsc::RecvTimeoutError::Timeout) => "tiempo de espera agotado",
                _ => "no se recibió la confirmación de arranque",
            };
            drop(child);
            let _ = stderr_drained.recv_timeout(Duration::from_millis(500));
            return Err(format!("Falló la inicialización de Python: {reason}. Revisa backend.log, las dependencias y los permisos."));
        }
    };
    logs::backend(format_args!(
        "Python listo: versión={}, bits={}",
        report["version"], report["bits"]
    ));
    Ok((
        Connection {
            child,
            input,
            events,
        },
        report,
    ))
}

pub(crate) fn status(child: &mut Backend) {
    match child.process.try_wait() {
        Ok(Some(status)) => logs::backend(format_args!("Python cerró el protocolo: {status}")),
        Ok(None) => logs::backend("Python cerró stdout sin haber terminado aún"),
        Err(error) => logs::backend(format_args!(
            "No se pudo consultar el estado de Python: {error}"
        )),
    }
}

fn capture_stderr(stream: impl Read) {
    let mut reader = BufReader::new(stream);
    let mut line = Vec::new();
    let mut omitted = 0u64;
    loop {
        // A misbehaving child may write unbounded data without newline.
        let result = reader.by_ref().take(4096).read_until(b'\n', &mut line);
        if !matches!(result, Ok(n) if n != 0) {
            break;
        }
        let text = String::from_utf8_lossy(&line);
        let text = text.trim();
        let category = [
            "ModuleNotFoundError",
            "ImportError",
            "PermissionError",
            "FileExistsError",
            "FileNotFoundError",
            "NotADirectoryError",
            "OSError",
            "SyntaxError",
            "RuntimeError",
            "ValueError",
            "UserError",
            "Exception",
            "Fatal Python error",
        ]
        .into_iter()
        .find(|kind| {
            text == *kind
                || text
                    .strip_prefix(kind)
                    .is_some_and(|tail| tail.starts_with(':'))
        });
        if let Some(kind) = category {
            logs::backend(format_args!("stderr de Python: {kind}"));
        } else {
            omitted += line.len() as u64;
        }
        line.clear();
    }
    if omitted != 0 {
        logs::backend(format_args!(
            "stderr de Python: {omitted} bytes de texto libre omitidos"
        ));
    }
}
