# Windows 7 port notes

EdenExplorer still targets Windows 10/11 for its official builds. This branch
adds the source changes needed to experiment with Windows 7 SP1 x64; builds and
runtime behavior on Windows 7 still need verification on real hardware or a VM.

## What changed

- The wgpu backend list drops DX12 when `RtlGetVersion` reports Windows 7 or
  older, leaving Vulkan and OpenGL. An explicit `WGPU_BACKEND` override is kept
  when it names a usable backend; a DX12-only override falls back to Vulkan +
  OpenGL.
- Adapter selection ranks DX12 > Vulkan > OpenGL at the same hardware tier, so
  Windows 7 prefers Vulkan over OpenGL when both are available.
- `GetDpiForWindow` is loaded at runtime from `user32.dll`. Windows 7 falls back
  to `GetDeviceCaps(LOGPIXELSX)`, with 96 DPI as the last resort.
- Windows 11-only DWM attributes (rounded corners and caption colors) fail
  harmlessly on Windows 7; the Vista+ frame handling remains unchanged.

## Requirements

- Windows 7 SP1 x64
- KB2533623 and KB2670838 (required by VxKex; KB2670838 also provides the
  DirectWrite/Platform Update pieces used by the shell integration)
- A graphics driver with Vulkan support, or OpenGL 3.3+; older Intel drivers
  that only expose OpenGL 3.1 can use a Mesa/llvmpipe `opengl32.dll` fallback
- Visual C++ 2015-2022 Redistributable (x64) and the Universal C Runtime
  (KB2999226), or a build made with `.\scripts\build-windows7.ps1 -StaticCrt`
- Visual Studio Build Tools with the MSVC linker (for native builds)

## Running the existing release with VxKex

VxKex can supply some post-Windows 7 user-mode APIs, but it does **not**
implement DX12: its `d3d12.dll` exports are stubs returning
`DXGI_ERROR_UNSUPPORTED`. Do not rely on DX12.

1. Install Windows 7 SP1 plus the two updates above.
2. Enable VxKex for `EdenExplorer.exe`.
3. Force a supported renderer before launching:

   ```powershell
   $env:WGPU_BACKEND = "vulkan"   # or "gl"
   .\EdenExplorer.exe
   ```

   If the release binary fails to load due to missing Rust runtime imports,
   VxKex's Rust runtime shims or a native Windows 7 build below are required.

## Building for the Windows 7 target

Rust's standard `x86_64-pc-windows-msvc` target requires Windows 10+. Use the
tier-3 `x86_64-win7-windows-msvc` target with nightly `build-std`:

```powershell
rustup toolchain install nightly --component rust-src --profile minimal
cargo +nightly build --release --target x86_64-win7-windows-msvc `
  -Z build-std=std,panic_abort --bins
```

Or run the helper script:

```powershell
.\scripts\build-windows7.ps1
```

Pass `-StaticCrt` to build with the statically linked C runtime if the target
machine does not have the Visual C++ runtime installed:

```powershell
.\scripts\build-windows7.ps1 -StaticCrt
```

The output binaries are placed in `target\x86_64-win7-windows-msvc\release\`
and copied to `release-windows7\`.

The `Windows 7 Build Check` workflow
(`.github/workflows/windows7-check.yml`) runs on pushes to `win7-port` and can
also be dispatched manually once it is on the default branch. It compiles the
win7 target and runs unit tests on a Windows runner.

## Known limitations

- This port is experimental; accessibility support (AccessKit/UIA) and shell
  extensions still need testing on Windows 7.
- Windows 11 rounded corners, caption colors, and Mica-style chrome are not
  available on Windows 7.
- Hardware-accelerated rendering requires a Vulkan ICD or an OpenGL 3.3+
  WGL implementation; otherwise use `WGPU_BACKEND=gl` with Mesa/llvmpipe.
