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

/// A graphics card as DXGI names it.
#[cfg(any(windows, test))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    pub name: String,
    /// Memory of its own (`DedicatedVideoMemory`): a chip in the processor has little or none.
    pub memory: u64,
    /// Microsoft's software renderer (WARP), no card at all.
    pub software: bool,
}

/// The aesthetics models stay on the CPU: *Settings ▸ AI models ▸ On the processor*, or for
/// this run after the last one ended badly while they ran on the card (`app::crash`). Read when
/// a model loads – one already loaded keeps its place until Cerno starts again.
pub static ANALYSIS_ON_CPU: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// What the aesthetics models need of a card of their own: CLIP ViT-L/14 and SigLIP so400m take
/// ~3 GB together, and the window draws on the same card. A laptop with an Intel chip and a
/// GTX 1050 lost its graphics driver again and again while they ran (LiveKernelEvent, then
/// egui-wgpu's "Failed to create staging buffer" in `crash.log`; fine without the models, 2027-01).
/// A 6 GB card passes, a 4 GB one doesn't.
#[cfg(any(windows, test))]
pub const ANALYSIS_MEMORY_MIN: u64 = 5 << 30;

/// The card the aesthetics models may run on: the first real one in DXGI's high-performance
/// order – the one DirectML takes with `PerformancePreference::HighPerformance` – when it has
/// memory enough; else the reason, and they run on the CPU.
#[cfg(any(windows, test))]
pub fn analysis_card(cards: impl IntoIterator<Item = Card>) -> Result<Card, String> {
    let card = cards
        .into_iter()
        .find(|card| !card.software)
        .ok_or_else(|| "no graphics card".to_owned())?;
    if card.memory < ANALYSIS_MEMORY_MIN {
        return Err(format!(
            "{} has {} MB of its own memory, the models need {} MB",
            card.name,
            card.memory >> 20,
            ANALYSIS_MEMORY_MIN >> 20
        ));
    }
    Ok(card)
}

/// The cards in DXGI's high-performance order (the discrete card before the chip in the
/// processor on a laptop with both).
#[cfg(windows)]
pub fn cards() -> Result<Vec<Card>, String> {
    use windows::Win32::Graphics::Dxgi::{
        CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE,
        IDXGIAdapter1, IDXGIFactory6,
    };
    // SAFETY: plain COM calls on interfaces the calls themselves return; nothing is kept.
    let factory: IDXGIFactory6 =
        unsafe { CreateDXGIFactory1() }.map_err(|err| format!("DXGI: {err}"))?;
    let mut cards = Vec::new();
    for index in 0.. {
        // SAFETY: as above; the end of the list is an error (DXGI_ERROR_NOT_FOUND).
        let Ok(adapter) = (unsafe {
            factory.EnumAdapterByGpuPreference::<IDXGIAdapter1>(
                index,
                DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE,
            )
        }) else {
            break;
        };
        // SAFETY: as above.
        let Ok(desc) = (unsafe { adapter.GetDesc1() }) else {
            continue;
        };
        let end = desc
            .Description
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(desc.Description.len());
        cards.push(Card {
            name: String::from_utf16_lossy(&desc.Description[..end]),
            memory: desc.DedicatedVideoMemory as u64,
            software: desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0,
        });
    }
    Ok(cards)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(name: &str, mb: u64, software: bool) -> Card {
        Card {
            name: name.into(),
            memory: mb << 20,
            software,
        }
    }

    /// The first real card decides: a laptop's GTX 1050 or a chip in the processor runs the
    /// models on the CPU, a 6 GB card and more on the card.
    #[test]
    fn only_a_card_with_memory_enough_runs_the_models() {
        assert!(
            analysis_card([card("GTX 1050", 4096, false), card("Intel UHD", 128, false)]).is_err()
        );
        assert!(analysis_card([card("Intel UHD", 128, false)]).is_err());
        assert!(analysis_card([card("WARP", 0, true)]).is_err());
        assert!(analysis_card([]).is_err());
        assert_eq!(
            analysis_card([card("WARP", 0, true), card("RTX 3060", 6144, false)]).map(|c| c.name),
            Ok("RTX 3060".into())
        );
        assert!(analysis_card([card("RX 6700 XT", 12272, false)]).is_ok());
        let said = analysis_card([card("GTX 1050", 4096, false)]).unwrap_err();
        assert!(
            said.contains("GTX 1050") && said.contains("4096 MB"),
            "{said}"
        );
    }
}
