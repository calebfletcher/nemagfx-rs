# nemagfx

Rust bindings for the NemaGFX graphics library by Think Silicon.

## Setup

### Obtaining the libraries

The NemaGFX static libraries are not included in this crate. They are distributed as part of ST's
[X-CUBE-TOUCHGFX](https://www.st.com/en/embedded-software/x-cube-touchgfx.html) software package
(tested with version 4.26.1).

> **License notice:** The NemaGFX static libraries are proprietary software. ST's license agreement
> restricts their use to STMicroelectronics microcontrollers only. Review the full license terms
> before use. This crate makes no representations about your rights to use the libraries.

After installing X-CUBE-TOUCHGFX, the libraries are under:

```
C:\TouchGFX\4.26.1\touchgfx_components\gpu2d\
```

Each subdirectory packages a specific GPU IP and Cortex-M core:

| Directory | GPU | Core |
|-----------|-----|------|
| `NemaGFX_NemaP_m7_r01` | NemaP | Cortex-M7 |
| `NemaGFX_NemaP_m33_r01` | NemaP | Cortex-M33 (rev 1) |
| `NemaGFX_NemaP_m33_r02` | NemaP | Cortex-M33 (rev 2) |
| `NemaGFX_NemaP_m55_r01` | NemaP | Cortex-M55 |
| `NemaGFX_NemaPVG_m33_r01` | NemaPVG | Cortex-M33 |
| `NemaGFX_NemaPVG_m85_r01` | NemaPVG | Cortex-M85 |

GCC libraries are at `lib/core/<cortex>/gcc/` within each package.

### Building

Point `NEMAGFX_LIB_DIR` at the directory containing the `.a` files for your target:

```sh
NEMAGFX_LIB_DIR=/path/to/libs cargo build
```

On Windows (PowerShell):

```powershell
$env:NEMAGFX_LIB_DIR = "C:\TouchGFX\4.26.1\touchgfx_components\gpu2d\NemaGFX_NemaP_m33_r01\lib\core\cortex_m33\gcc"
cargo build
```

Falls back to a local `lib/` directory if `NEMAGFX_LIB_DIR` is not set.

## Library variants

| Variant                              | Float ABI | `wchar_t` |
|--------------------------------------|-----------|-----------|
| `libnemagfx.a`                       | soft      | 32-bit    |
| `libnemagfx-wc16.a`                  | soft      | 16-bit    |
| `libnemagfx-float-abi-hard.a`        | hard      | 32-bit    |
| `libnemagfx-float-abi-hard-wc16.a`   | hard      | 16-bit    |

Float ABI is selected from the target triple. For 16-bit `wchar_t`, enable the `wc16` feature:

```sh
cargo build --features wc16
```

## Third-party licenses

The C header files in [`nemagfx-sys/include/`](nemagfx-sys/include/) are copied verbatim from the X-CUBE-TOUCHGFX package and are subject to their own open source licenses, separate from this crate's license. Each file preserves its original copyright and license notice.

| File(s) | License | Copyright |
|---------|---------|-----------|
| `nema_*.h`, `tsi_malloc.h` | MIT-style (Think Silicon) | Copyright (c) 2023 Think Silicon Single Member PC |
| `nema_sys_defs.h` | BSD-3-Clause | Copyright (c) 2019 STMicroelectronics |

The ST package-level terms explicitly state that these open source components are governed by their own licenses rather than ST's proprietary terms. No modifications have been made to any of these files.
