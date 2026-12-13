pub(crate) mod backend;
mod logs;
#[cfg(windows)]
mod windows;

use eframe::egui;
use std::{
    backtrace::Backtrace,
    env,
    ffi::OsString,
    io::{self, Write},
    panic::{self, AssertUnwindSafe},
    process::ExitCode,
    sync::atomic::{AtomicBool, Ordering},
};

const HELP: &str = if cfg!(windows) {
    "SkyLauncher [--debug] [--diagnostics] [--safe-mode | --renderer auto|glow|dx12|warp]"
} else {
    "SkyLauncher [--debug] [--diagnostics] [--safe-mode | --renderer auto|glow]"
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Renderer {
    Auto,
    Glow,
    #[cfg(windows)]
    Dx12,
    #[cfg(windows)]
    Warp,
}

impl Renderer {
    fn parse(value: &str) -> Result<Self, String> {
        match value {
            "auto" => Ok(Self::Auto),
            "glow" => Ok(Self::Glow),
            #[cfg(windows)]
            "dx12" => Ok(Self::Dx12),
            #[cfg(windows)]
            "warp" => Ok(Self::Warp),
            _ => Err(format!("Renderizador no disponible. {HELP}")),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Glow => "glow",
            #[cfg(windows)]
            Self::Dx12 => "dx12",
            #[cfg(windows)]
            Self::Warp => "warp",
        }
    }
}

struct Options {
    renderer: Renderer,
    safe: bool,
    debug: bool,
    diagnostics: bool,
    help: bool,
    #[cfg(windows)]
    worker: bool,
}

impl Options {
    fn parse(args: &[OsString], default_renderer: Option<OsString>) -> Result<Self, String> {
        let mut options = Self {
            renderer: Renderer::Auto,
            safe: false,
            debug: false,
            diagnostics: false,
            help: false,
            #[cfg(windows)]
            worker: false,
        };
        let mut renderer = None;
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            match arg.to_str() {
                Some("--debug") => options.debug = true,
                Some("--safe-mode") => options.safe = true,
                Some("--diagnostics") => options.diagnostics = true,
                Some("--help" | "-h") => options.help = true,
                Some("--renderer") => {
                    renderer = Some(args.next().cloned().ok_or("--renderer requiere un valor")?);
                }
                #[cfg(windows)]
                Some("--renderer-worker") => options.worker = true,
                _ => return Err(format!("Argumento no reconocido. {HELP}")),
            }
        }
        if options.safe && renderer.is_some() {
            return Err("--safe-mode y --renderer son alternativas".into());
        }
        if options.safe {
            #[cfg(windows)]
            {
                options.renderer = Renderer::Warp;
            }
            #[cfg(not(windows))]
            {
                options.renderer = Renderer::Glow;
            }
        } else if let Some(value) = renderer.or(default_renderer) {
            options.renderer = Renderer::parse(value.to_str().unwrap_or_default())?;
        }
        #[cfg(windows)]
        if options.worker
            && (options.renderer == Renderer::Auto || options.help || options.diagnostics)
        {
            return Err("Selección interna de renderizador no válida".into());
        }
        Ok(options)
    }
}

static FIRST_FRAME: AtomicBool = AtomicBool::new(false);

fn panic_hook(info: &panic::PanicHookInfo<'_>) {
    let location = info
        .location()
        .map_or_else(|| "desconocido".into(), ToString::to_string);
    // Panic messages can come from arbitrary dependencies and contain user data.
    let known_glutin_failure = info.payload().downcast_ref::<&str>().is_some_and(|text| {
        *text == "failed to find a matching configuration for creating glutin config"
    });
    let reason = if known_glutin_failure {
        "glutin no encontró una configuración OpenGL compatible"
    } else {
        "mensaje del panic omitido"
    };
    logs::crash(format_args!(
        "Panic de Rust en {location}: {reason}\n{}",
        Backtrace::force_capture()
    ));
}

pub(crate) fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let diagnostic = args.iter().any(|arg| arg == "--diagnostics");
    let debug = args.iter().any(|arg| arg == "--debug");
    let worker = cfg!(windows) && args.iter().any(|arg| arg == "--renderer-worker");
    let log_error = logs::init(debug, worker).err();
    panic::set_hook(Box::new(panic_hook));
    #[cfg(windows)]
    if !worker && (diagnostic || debug || args.iter().any(|a| a == "--help" || a == "-h")) {
        windows::attach_console();
    }
    if let Some(error) = log_error {
        return finish(
            Err(Failure::app(format!(
                "No se pudieron abrir los logs: {error}"
            ))),
            diagnostic,
            worker,
        );
    }
    logs::launcher(format_args!(
        "SkyLauncher {} SO={} arquitectura={}",
        env!("CARGO_PKG_VERSION"),
        env::consts::OS,
        env::consts::ARCH
    ));

    let result = panic::catch_unwind(AssertUnwindSafe(|| {
        let options =
            Options::parse(&args, env::var_os("SKYLAUNCHER_RENDERER")).map_err(Failure::app)?;
        if options.help {
            report(HELP);
            return Ok(());
        }
        if options.diagnostics {
            return diagnostics(&options).map_err(Failure::app);
        }
        #[cfg(windows)]
        if !options.worker {
            return windows::supervise(&options);
        }
        gui(&options)
    }))
    .unwrap_or_else(|_| {
        Err(Failure {
            message: "SkyLauncher encontró un panic de Rust. Consulta crash.log.".into(),
            code: if FIRST_FRAME.load(Ordering::Acquire) {
                42
            } else {
                41
            },
        })
    });
    finish(result, diagnostic, worker)
}

struct Failure {
    message: String,
    code: u8,
}

impl Failure {
    fn app(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            code: 40,
        }
    }

    fn graphics(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            code: 41,
        }
    }
}

fn finish(result: Result<(), Failure>, diagnostics: bool, worker: bool) -> ExitCode {
    let code = match result {
        Ok(()) => 0,
        Err(failure) => {
            let log_path = logs::directory()
                .map_or_else(|| "no disponible".into(), |path| path.display().to_string());
            let message = format!("{}\nLogs: {log_path}", failure.message);
            logs::launcher(&message);
            logs::crash(&failure.message);
            if diagnostics {
                let _ = writeln!(io::stdout(), "{message}");
            } else {
                let _ = writeln!(io::stderr(), "{message}");
                #[cfg(windows)]
                if worker {
                    let _ = writeln!(io::stdout(), "E{}", failure.message);
                } else {
                    windows::alert(&message);
                }
                #[cfg(not(windows))]
                let _ = worker;
            }
            failure.code
        }
    };
    logs::launcher(format_args!("Código de salida del launcher: {code}"));
    ExitCode::from(code)
}

fn report(message: impl std::fmt::Display) {
    logs::launcher(&message);
    let _ = writeln!(io::stdout(), "{message}");
}

fn diagnostics(options: &Options) -> Result<(), String> {
    report(format_args!(
        "SkyLauncher {} — {} {}",
        env!("CARGO_PKG_VERSION"),
        env::consts::OS,
        env::consts::ARCH
    ));
    report(format_args!(
        "Renderizador solicitado: {} (sin crear una ventana)",
        options.renderer.name()
    ));
    if let Some(directory) = logs::directory() {
        report(format_args!("Logs: {}", directory.display()));
    }
    report(format_args!(
        "Ejecutable: {:?}",
        env::current_exe().map_err(|error| error.kind())
    ));
    report(format_args!("Python: {:?}", crate::python_path()));
    report(format_args!("Datos: {:?}", backend::data_directory()));
    #[cfg(windows)]
    let required_dlls = windows::diagnose(options.renderer);
    #[cfg(not(windows))]
    linux_graphics();

    let script = backend::prepare_script(true)?;
    report(format_args!(
        "Caché del motor: {} (escritura OK)",
        script.display()
    ));
    let (mut probe, info) = backend::start(&script, true, None, &[])?;
    probe.child.probe_exit()?;
    report(format_args!(
        "Python {} ({} bits); dependencias, extensiones nativas y escritura de datos: OK",
        info["version"], info["bits"]
    ));
    #[cfg(windows)]
    {
        report(format_args!("Build de Windows: {}", info["windows_build"]));
        if info["windows_build"]
            .as_u64()
            .is_none_or(|build| build < 10240)
            || info["bits"] != 64
            || !required_dlls
        {
            return Err(
                "Se necesita Windows 10/11 x64, Python de 64 bits y las DLL del renderizador seleccionado."
                    .into(),
            );
        }
    }
    report("Diagnóstico completado. La creación del contexto gráfico requiere abrir SkyLauncher con --debug.");
    Ok(())
}

#[cfg(not(windows))]
fn linux_graphics() {
    if let Ok(release) = std::fs::read_to_string("/proc/sys/kernel/osrelease") {
        report(format_args!("Kernel: {}", release.trim()));
    }
    report(format_args!(
        "Sesión: Wayland={}, X11={}",
        env::var_os("WAYLAND_DISPLAY").is_some(),
        env::var_os("DISPLAY").is_some()
    ));
    if let Ok(devices) = std::fs::read_dir("/sys/class/drm") {
        for entry in devices
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with("card"))
        {
            let device = entry.path().join("device");
            if let (Ok(vendor), Ok(id)) = (
                std::fs::read_to_string(device.join("vendor")),
                std::fs::read_to_string(device.join("device")),
            ) {
                let driver = std::fs::read_link(device.join("driver")).ok();
                report(format_args!(
                    "DRM {}: {}:{} driver={:?}",
                    entry.file_name().to_string_lossy(),
                    vendor.trim(),
                    id.trim(),
                    driver.as_deref().and_then(std::path::Path::file_name)
                ));
            }
        }
    }
}

#[cfg(not(windows))]
fn software_gl_environment() -> Vec<(&'static str, Option<OsString>)> {
    let mesa_json = [
        "/etc/glvnd/egl_vendor.d/50_mesa.json",
        "/usr/share/glvnd/egl_vendor.d/50_mesa.json",
    ]
    .into_iter()
    .find(|path| std::path::Path::new(path).is_file());
    // LIBGL_ALWAYS_SOFTWARE is a Mesa setting. Force the Mesa vendor as
    // well, since GLVND can otherwise select a proprietary driver on Wayland.
    let mut variables = vec![
        ("LIBGL_ALWAYS_SOFTWARE", "1"),
        ("__GLX_VENDOR_LIBRARY_NAME", "mesa"),
    ];
    if let Some(manifest) = mesa_json {
        variables.push(("__EGL_VENDOR_LIBRARY_FILENAMES", manifest));
    }
    // No eframe, Python, or other application threads have been started yet.
    variables
        .into_iter()
        .map(|(name, value)| {
            let previous = env::var_os(name);
            env::set_var(name, value);
            (name, previous)
        })
        .collect()
}

fn gui(options: &Options) -> Result<(), Failure> {
    let script = backend::prepare_script(false).map_err(Failure::app)?;
    let icon =
        eframe::icon_data::from_png_bytes(include_bytes!("../../assets/skylauncher-icon.png"))
            .map_err(|error| Failure::app(format!("Icono de SkyLauncher no válido: {error}")))?;
    let native = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport: egui::ViewportBuilder::default()
            .with_app_id("skylauncher")
            .with_icon(icon)
            .with_inner_size([1120., 820.])
            .with_min_inner_size([800., 600.]),
        ..Default::default()
    };
    #[cfg(windows)]
    let native = {
        let mut native = native;
        windows::configure(&mut native, options.renderer);
        native
    };
    #[cfg(windows)]
    let graphics_environment = [];
    #[cfg(not(windows))]
    let graphics_environment = if options.safe {
        software_gl_environment()
    } else {
        Vec::new()
    };
    let renderer = if options.renderer == Renderer::Auto {
        "glow"
    } else {
        options.renderer.name()
    };
    logs::launcher(format_args!(
        "Inicializando renderizador {renderer} (modo seguro={})",
        options.safe
    ));
    eframe::run_native(
        "SkyLauncher · by T4skor",
        native,
        Box::new(move |cc| {
            if let Some(gl) = &cc.gl {
                use eframe::glow::{self, HasContext};
                // eframe has made this context current on this thread.
                unsafe {
                    let gpu = gl.get_parameter_string(glow::RENDERER);
                    logs::launcher(format_args!(
                        "OpenGL: {} | {} | versión {} | GLSL {}",
                        gl.get_parameter_string(glow::VENDOR),
                        gpu,
                        gl.get_parameter_string(glow::VERSION),
                        gl.get_parameter_string(glow::SHADING_LANGUAGE_VERSION)
                    ));
                    #[cfg(not(windows))]
                    if !graphics_environment.is_empty()
                        && !["llvmpipe", "softpipe", "swrast", "software rasterizer"].iter()
                            .any(|name| gpu.to_ascii_lowercase().contains(name))
                    {
                        return Err("El modo seguro necesita el rasterizador por software de Mesa. Instala Mesa o inicia con --renderer glow.".into());
                    }
                }
            }
            let (connection, _) = backend::start(
                &script,
                false,
                Some(cc.egui_ctx.clone()),
                &graphics_environment,
            )?;
            Ok(Box::new(crate::Launcher::new(cc, connection)))
        }),
    )
    .map_err(|error| match error {
        eframe::Error::AppCreation(error) => Failure::app(error.to_string()),
        _ => Failure::graphics(format!("Error de inicio gráfico ({renderer}): {error}")),
    })
}

pub(crate) fn renderer_ready() {
    if !FIRST_FRAME.swap(true, Ordering::AcqRel) {
        logs::launcher("Interfaz gráfica iniciada");
        #[cfg(windows)]
        let _ = io::stdout()
            .write_all(b"R")
            .and_then(|_| io::stdout().flush());
    }
}

#[cfg(windows)]
pub(crate) enum GraphicsStartup {
    Waiting,
    Requested(std::time::Instant),
    Ready,
    Closed,
}

#[cfg(windows)]
impl GraphicsStartup {
    pub(crate) fn before_update(&mut self, ctx: &egui::Context) -> bool {
        if matches!(self, Self::Ready | Self::Closed) {
            return false;
        }
        if ctx.input(|input| input.viewport().close_requested()) {
            *self = Self::Closed;
            let _ = io::stdout()
                .write_all(b"C")
                .and_then(|_| io::stdout().flush());
            return false;
        }
        // eframe delivers this in a later frame, after drawing and the
        // swap/present call. UI passes alone can occur without a rendered frame.
        if ctx.input(|input| {
            input.events.iter().any(|event| {
                matches!(event,
                    egui::Event::Screenshot { viewport_id: egui::ViewportId::ROOT, image, .. }
                        if !image.pixels.is_empty()
                )
            })
        }) {
            *self = Self::Ready;
            renderer_ready();
            return true;
        }
        let interval = std::time::Duration::from_millis(500);
        if matches!(self, Self::Waiting)
            || matches!(self, Self::Requested(at) if at.elapsed() >= interval)
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
            *self = Self::Requested(std::time::Instant::now());
        }
        // Re-request if eframe dropped the frame on a transient surface error.
        ctx.request_repaint_after(interval);
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_renderer_overrides_environment_but_invalid_choices_error() {
        let explicit = ["--renderer".into(), "glow".into()];
        assert!(
            Options::parse(&explicit, Some("invalid".into()))
                .unwrap()
                .renderer
                == Renderer::Glow
        );
        assert!(Options::parse(&[], Some("invalid".into())).is_err());
        assert!(Options::parse(&["--renderer".into()], None).is_err());
    }
}
