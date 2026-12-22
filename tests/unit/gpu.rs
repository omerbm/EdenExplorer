use super::{adapter_rank, wgpu_backends_for_windows};
use eframe::wgpu::{Backend, Backends, DeviceType};

fn pick(adapters: &[(DeviceType, Backend)]) -> (DeviceType, Backend) {
    *adapters
        .iter()
        .max_by_key(|(device_type, backend)| adapter_rank(*device_type, *backend))
        .unwrap()
}

#[test]
fn discrete_gpu_on_dx12_is_preferred() {
    let adapters = [
        (DeviceType::DiscreteGpu, Backend::Dx12),
        (DeviceType::DiscreteGpu, Backend::Vulkan),
        (DeviceType::IntegratedGpu, Backend::Dx12),
        (DeviceType::Cpu, Backend::Dx12),
    ];
    assert_eq!(pick(&adapters), (DeviceType::DiscreteGpu, Backend::Dx12));
}

#[test]
fn integrated_gpu_beats_the_software_renderer() {
    let adapters = [
        (DeviceType::IntegratedGpu, Backend::Dx12),
        (DeviceType::IntegratedGpu, Backend::Vulkan),
        (DeviceType::Cpu, Backend::Dx12),
    ];
    assert_eq!(pick(&adapters), (DeviceType::IntegratedGpu, Backend::Dx12));
}

#[test]
fn integrated_gpu_without_dx12_still_beats_the_software_renderer() {
    let adapters = [
        (DeviceType::Cpu, Backend::Dx12),
        (DeviceType::IntegratedGpu, Backend::Gl),
    ];
    assert_eq!(pick(&adapters), (DeviceType::IntegratedGpu, Backend::Gl));
}

#[test]
fn vulkan_is_preferred_over_opengl_at_the_same_hardware_tier() {
    let adapters = [
        (DeviceType::DiscreteGpu, Backend::Gl),
        (DeviceType::DiscreteGpu, Backend::Vulkan),
    ];
    assert_eq!(pick(&adapters), (DeviceType::DiscreteGpu, Backend::Vulkan));
}

#[test]
fn windows_7_drops_dx12_but_keeps_explicit_vulkan_or_opengl() {
    assert_eq!(
        wgpu_backends_for_windows(true, Some(Backends::VULKAN | Backends::GL)),
        Backends::VULKAN | Backends::GL
    );
    assert_eq!(
        wgpu_backends_for_windows(true, Some(Backends::GL)),
        Backends::GL
    );
    assert_eq!(
        wgpu_backends_for_windows(false, Some(Backends::DX12 | Backends::VULKAN)),
        Backends::DX12 | Backends::VULKAN
    );
}

#[test]
fn windows_7_falls_back_when_only_dx12_is_requested() {
    assert_eq!(
        wgpu_backends_for_windows(true, Some(Backends::DX12)),
        Backends::VULKAN | Backends::GL
    );
    let default_backends = wgpu_backends_for_windows(true, None);
    assert!(!default_backends.contains(Backends::DX12));
    assert!(default_backends.contains(Backends::VULKAN));
    assert!(default_backends.contains(Backends::GL));
}
