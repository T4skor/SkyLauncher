use super::{logs, report, Failure, Options, Renderer};
use std::{
    env,
    io::{self, Read},
    os::windows::{
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
        process::CommandExt,
    },
    process::{Child, Command, Stdio},
    sync::mpsc,
    time::{Duration, Instant},
};

enum WorkerReport {
    Ready,
    Closed,
    Error(String),
}
use windows_sys::Win32::{
    Foundation::FreeLibrary,
    Graphics::Gdi::{EnumDisplayDevicesW, DISPLAY_DEVICEW},
    System::{
        Console::{AttachConsole, GetStdHandle, ATTACH_PARENT_PROCESS, STD_OUTPUT_HANDLE},
        JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
            SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK,
        },
        LibraryLoader::{LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32},
    },
};

pub(super) fn attach_console() {
    // Keep an existing stdout pipe (e.g. redirected by Start-Process or Wine).
    unsafe {
        let output = GetStdHandle(STD_OUTPUT_HANDLE);
        if output.is_null() || output as isize == -1 {
            AttachConsole(ATTACH_PARENT_PROCESS);
        }
    }
}

pub(super) fn alert(text: &str) {
    rfd::MessageDialog::new()
        .set_title("SkyLauncher · Error de inicio")
        .set_level(rfd::MessageLevel::Error)
        .set_description(text)
        .show();
}

pub(super) fn hide_console(command: &mut Command) {
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

pub(super) fn backend_job(child: &Child) -> io::Result<OwnedHandle> {
    let job = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
    if job.is_null() {
        return Err(io::Error::last_os_error());
    }
    // Own the non-inheritable handle. If the graphics process crashes, Windows
    // closes it and stops Python, but Minecraft and Java installers may exit
    // the job at creation and keep their original independent lifecycle.
    let job = unsafe { OwnedHandle::from_raw_handle(job) };
    let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
    limits.BasicLimitInformation.LimitFlags =
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK;
    unsafe {
        if SetInformationJobObject(
            job.as_raw_handle(),
            JobObjectExtendedLimitInformation,
            (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
            std::mem::size_of_val(&limits) as u32,
        ) == 0
            || AssignProcessToJobObject(job.as_raw_handle(), child.as_raw_handle()) == 0
        {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(job)
}

pub(super) fn diagnose(renderer: Renderer) -> bool {
    let mut graphics_found = false;
    for index in 0.. {
        // DISPLAY_DEVICEW is a C structure of integers and WCHAR arrays.
        let mut device: DISPLAY_DEVICEW = unsafe { std::mem::zeroed() };
        device.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as u32;
        if unsafe { EnumDisplayDevicesW(std::ptr::null(), index, &mut device, 0) } == 0 {
            break;
        }
        graphics_found = true;
        let name = String::from_utf16_lossy(&device.DeviceString);
        let id = String::from_utf16_lossy(&device.DeviceID);
        // Keep PCI vendor/device only; omit the instance path / device key.
        let hardware = id.split('\\').nth(1).unwrap_or_default();
        let hardware = hardware.split('&').take(2).collect::<Vec<_>>().join("&");
        report(format_args!(
            "Adaptador: {} ({hardware})",
            name.trim_end_matches('\0')
        ));
    }
    if !graphics_found {
        report("Windows no enumeró adaptadores de pantalla en esta sesión.");
    }

    let dll = |name: &str| {
        let wide: Vec<_> = name.encode_utf16().chain([0]).collect();
        // Search System32 only; never load diagnostics DLLs from the current directory.
        let library = unsafe {
            LoadLibraryExW(
                wide.as_ptr(),
                std::ptr::null_mut(),
                LOAD_LIBRARY_SEARCH_SYSTEM32,
            )
        };
        if library.is_null() {
            report(format_args!("DLL {name}: {}", io::Error::last_os_error()));
            false
        } else {
            unsafe {
                FreeLibrary(library);
            }
            report(format_args!("DLL {name}: OK"));
            true
        }
    };
    let runtime = dll("ucrtbase.dll");
    let glow = dll("opengl32.dll");
    let dx12 = dll("d3d12.dll") & dll("dxgi.dll") & dll("d3dcompiler_47.dll");
    let warp = dx12 & dll("d3d10warp.dll");
    let _ = dll("vulkan-1.dll");
    for (name, available) in [("glow", glow), ("dx12", dx12), ("warp", warp)] {
        report(format_args!(
            "{name}: DLL {}; dispositivo y presentación sin probar",
            if available {
                "disponibles"
            } else {
                "incompletas"
            }
        ));
    }
    runtime
        && match renderer {
            Renderer::Auto => glow || dx12 || warp,
            Renderer::Glow => glow,
            Renderer::Dx12 => dx12,
            Renderer::Warp => warp,
        }
}

pub(super) fn configure(native: &mut eframe::NativeOptions, renderer: Renderer) {
    use eframe::{egui_wgpu::WgpuSetupCreateNew, wgpu};
    use std::sync::Arc;

    if !matches!(renderer, Renderer::Dx12 | Renderer::Warp) {
        return;
    }
    let software = renderer == Renderer::Warp;
    let mut setup = WgpuSetupCreateNew::default();
    setup.instance_descriptor.backends = wgpu::Backends::DX12;
    setup
        .instance_descriptor
        .backend_options
        .dx12
        .shader_compiler = wgpu::Dx12Compiler::Fxc;
    setup.trace_path = None;
    setup.native_adapter_selector = Some(Arc::new(move |adapters, surface| {
        for adapter in adapters {
            let info = adapter.get_info();
            logs::launcher(format_args!(
                "DX12 adaptador: {} ({:?}, {:04x}:{:04x})",
                info.name, info.device_type, info.vendor, info.device
            ));
            if (info.device_type == wgpu::DeviceType::Cpu) == software
                && surface.is_none_or(|surface| adapter.is_surface_supported(surface))
            {
                logs::launcher(format_args!(
                    "DX12 seleccionado: {} ({:?})",
                    info.name, info.device_type
                ));
                return Ok(adapter.clone());
            }
        }
        Err(if software {
            "No se encontró un adaptador DX12 de software (WARP)"
        } else {
            "No se encontró un adaptador DX12 de hardware compatible"
        }
        .into())
    }));
    native.renderer = eframe::Renderer::Wgpu;
    native.wgpu_options.wgpu_setup = setup.into();
}

pub(super) fn supervise(options: &Options) -> Result<(), Failure> {
    let choices: &[Renderer] = if options.renderer == Renderer::Auto {
        &[Renderer::Glow, Renderer::Dx12, Renderer::Warp]
    } else {
        std::slice::from_ref(&options.renderer)
    };
    let exe = env::current_exe()
        .map_err(|error| Failure::app(format!("Ruta del launcher no disponible: {error}")))?;
    let mut failures = Vec::new();
    for &renderer in choices {
        let name = renderer.name();
        logs::launcher(format_args!("Probando {name} en un proceso aislado"));
        let mut command = Command::new(&exe);
        command
            .args(["--renderer-worker", "--renderer", name])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit());
        if options.debug {
            command.arg("--debug");
        }
        if let Some(dir) = logs::directory() {
            command.env("SKYLAUNCHER_WORKER_LOGS", dir);
        }
        let mut child = command.spawn().map_err(|error| {
            Failure::app(format!("No se pudo ejecutar SkyLauncher ({name}): {error}"))
        })?;
        let output = child.stdout.take();
        let (sender, receiver) = mpsc::sync_channel(1);
        let reader = std::thread::Builder::new()
            .name("renderer-ready".into())
            .spawn(move || {
                if let Some(mut output) = output {
                    let mut byte = [0];
                    if output.read_exact(&mut byte).is_ok() {
                        let report = match byte[0] {
                            b'R' => WorkerReport::Ready,
                            b'C' => WorkerReport::Closed,
                            b'E' => {
                                let mut message = Vec::new();
                                let _ = output.take(8192).read_to_end(&mut message);
                                WorkerReport::Error(
                                    String::from_utf8_lossy(&message).trim().to_owned(),
                                )
                            }
                            _ => return,
                        };
                        let _ = sender.send(report);
                    }
                }
            });
        if let Err(error) = reader {
            let _ = child.kill();
            let _ = child.wait();
            return Err(Failure::app(format!(
                "No se pudo supervisar el renderizador: {error}"
            )));
        }
        let deadline = Instant::now() + Duration::from_secs(30);
        let mut report = None;
        let status = loop {
            if let Ok(message) = receiver.try_recv() {
                report = Some(message);
                break child.wait();
            }
            match child.try_wait() {
                Ok(Some(status)) => {
                    // Windows can report process exit before the pipe reader
                    // has been scheduled. Drain the pending ready byte first.
                    report = receiver.recv_timeout(Duration::from_millis(250)).ok();
                    break Ok(status);
                }
                Ok(None) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(25))
                }
                Ok(None) => {
                    logs::launcher(format_args!("{name}: tiempo de inicio agotado"));
                    let _ = child.kill();
                    break child.wait();
                }
                Err(error) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    break Err(error);
                }
            }
        }
        .map_err(|error| {
            Failure::app(format!("No se pudo consultar la salida de {name}: {error}"))
        })?;
        let ready = matches!(report, Some(WorkerReport::Ready));
        logs::launcher(format_args!(
            "Proceso {name}: {status}; interfaz iniciada={ready}"
        ));
        match status.code() {
            Some(0) if ready || matches!(report, Some(WorkerReport::Closed)) => return Ok(()),
            Some(40) => {
                return Err(Failure::app(match report {
                    Some(WorkerReport::Error(message)) => message,
                    _ => "SkyLauncher no pudo preparar el motor o sus componentes. Consulta launcher.log y backend.log.".into(),
                }));
            }
            _ if ready || status.code() == Some(42) => {
                return Err(Failure {
                    message: format!(
                        "SkyLauncher se cerró durante la ejecución ({name}, {status})."
                    ),
                    code: 42,
                });
            }
            _ => failures.push(format!("{name}: {status}")),
        }
    }
    Err(Failure::graphics(format!("No se pudo iniciar la interfaz gráfica ({}).\nEjecuta --diagnostics para comprobar el entorno.", failures.join("; "))))
}
