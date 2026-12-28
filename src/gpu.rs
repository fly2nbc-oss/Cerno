//! The graphics set-up. On Windows a thread opens the graphics driver from the start of `main`,
//! while the index, the first photo and the window get ready: it is the longest single part of
//! a start (~170 ms). D3D12 has one device per adapter and process, so eframe's own set-up –
//! unchanged, with its choice of adapter and its errors – finds the driver open.

use std::sync::mpsc;

use eframe::egui_wgpu::{WgpuConfiguration, WgpuSetup, WgpuSetupCreateNew};
use eframe::wgpu;

/// Keeps the adapters the thread opened: dropped once eframe has a device of its own.
pub struct Opened(#[allow(dead_code)] mpsc::Sender<()>); // never sent on, only dropped

/// Opens the graphics driver on a thread. After the environment is set and the working
/// directory is out of the DLL search. When it fails, eframe meets the same error and reports it.
pub fn open_early() -> Option<Opened> {
    let WgpuSetup::CreateNew(setup) = options().wgpu_setup else {
        return None;
    };
    // Elsewhere nothing says that a second instance finds the driver open.
    if !cfg!(windows) || setup.instance_descriptor.backends != wgpu::Backends::DX12 {
        return None;
    }
    aware_of_dpi();
    let (opened, released) = mpsc::channel::<()>();
    std::thread::Builder::new()
        .name("gpu".into())
        .spawn(move || {
            let instance = wgpu::Instance::new(setup.instance_descriptor);
            let adapters = instance.enumerate_adapters(wgpu::Backends::DX12);
            // On the desktop the future is ready at once: it is one only for the web.
            let adapters = std::pin::pin!(adapters)
                .poll(&mut std::task::Context::from_waker(std::task::Waker::noop()));
            // Ends with an error when `Opened` is dropped.
            let _ = released.recv();
            drop(adapters);
        })
        .ok()?;
    Some(Opened(opened))
}

/// One graphics backend instead of probing all of them saves ~90 ms at start-up (OpenGL even
/// opens a helper window). DX12 on Windows – DirectML runs on it anyway; Vulkan with an OpenGL
/// fallback elsewhere. `WGPU_BACKEND` still overrides it.
pub fn options() -> WgpuConfiguration {
    let preferred = if cfg!(windows) {
        wgpu::Backends::DX12
    } else {
        wgpu::Backends::VULKAN | wgpu::Backends::GL
    };
    let mut setup = WgpuSetupCreateNew::without_display_handle();
    setup.instance_descriptor.backends = wgpu::Backends::from_env().unwrap_or(preferred);
    WgpuConfiguration {
        wgpu_setup: WgpuSetup::CreateNew(setup),
        ..Default::default()
    }
}

/// winit does the same, but only with its event loop: by then the driver may have asked for the
/// monitors, in a process that still counted as unaware of their scale.
fn aware_of_dpi() {
    #[cfg(windows)]
    {
        use windows::Win32::UI::HiDpi::{
            DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
        };
        // SAFETY: a constant of the system; only sets this process's DPI awareness.
        if let Err(err) =
            unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) }
        {
            log::info!("DPI awareness left to winit: {err}");
        }
    }
}
