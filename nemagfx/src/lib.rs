#![no_std]

use core::ffi::CStr;

/// Bitmask of NemaGFX error flags.
///
/// Multiple errors can be set simultaneously. Use the provided methods to
/// test individual flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Error(pub u32);

impl Error {
    pub fn is_ok(self) -> bool {
        self.0 == nemagfx_sys::NEMA_ERR_NO_ERROR
    }

    pub fn sys_init_failure(self) -> bool {
        self.0 & nemagfx_sys::NEMA_ERR_SYS_INIT_FAILURE != 0
    }

    pub fn gpu_absent(self) -> bool {
        self.0 & nemagfx_sys::NEMA_ERR_GPU_ABSENT != 0
    }

    pub fn rb_init_failure(self) -> bool {
        self.0 & nemagfx_sys::NEMA_ERR_RB_INIT_FAILURE != 0
    }

    pub fn non_expandable_cl_full(self) -> bool {
        self.0 & nemagfx_sys::NEMA_ERR_NON_EXPANDABLE_CL_FULL != 0
    }

    pub fn cl_expansion(self) -> bool {
        self.0 & nemagfx_sys::NEMA_ERR_CL_EXPANSION != 0
    }

    pub fn out_of_gfx_memory(self) -> bool {
        self.0 & nemagfx_sys::NEMA_ERR_OUT_OF_GFX_MEMORY != 0
    }

    pub fn out_of_host_memory(self) -> bool {
        self.0 & nemagfx_sys::NEMA_ERR_OUT_OF_HOST_MEMORY != 0
    }

    pub fn no_bound_cl(self) -> bool {
        self.0 & nemagfx_sys::NEMA_ERR_NO_BOUND_CL != 0
    }

    pub fn no_bound_font(self) -> bool {
        self.0 & nemagfx_sys::NEMA_ERR_NO_BOUND_FONT != 0
    }

    pub fn gfx_memory_init(self) -> bool {
        self.0 & nemagfx_sys::NEMA_ERR_GFX_MEMORY_INIT != 0
    }

    pub fn driver_failure(self) -> bool {
        self.0 & nemagfx_sys::NEMA_ERR_DRIVER_FAILURE != 0
    }

    pub fn mutex_init(self) -> bool {
        self.0 & nemagfx_sys::NEMA_ERR_MUTEX_INIT != 0
    }

    pub fn invalid_bo(self) -> bool {
        self.0 & nemagfx_sys::NEMA_ERR_INVALID_BO != 0
    }

    pub fn invalid_cl(self) -> bool {
        self.0 & nemagfx_sys::NEMA_ERR_INVALID_CL != 0
    }

    pub fn invalid_cl_alignment(self) -> bool {
        self.0 & nemagfx_sys::NEMA_ERR_INVALID_CL_ALIGMENT != 0
    }

    pub fn no_init(self) -> bool {
        self.0 & nemagfx_sys::NEMA_ERR_NO_INIT != 0
    }

    pub fn invalid_sectored_cl_size(self) -> bool {
        self.0 & nemagfx_sys::NEMA_ERR_INVALID_SECTORED_CL_SIZE != 0
    }
}

#[cfg(feature = "defmt")]
impl defmt::Format for Error {
    fn format(&self, f: defmt::Formatter) {
        if self.is_ok() {
            defmt::write!(f, "Error(OK)");
            return;
        }
        defmt::write!(f, "Error(");
        let mut sep = false;
        macro_rules! w {
            ($cond:expr, $name:literal) => {
                if $cond {
                    if sep {
                        defmt::write!(f, " | ");
                    }
                    defmt::write!(f, $name);
                    sep = true;
                }
            };
        }
        w!(self.sys_init_failure(),       "SYS_INIT_FAILURE");
        w!(self.gpu_absent(),             "GPU_ABSENT");
        w!(self.rb_init_failure(),        "RB_INIT_FAILURE");
        w!(self.non_expandable_cl_full(), "NON_EXPANDABLE_CL_FULL");
        w!(self.cl_expansion(),           "CL_EXPANSION");
        w!(self.out_of_gfx_memory(),      "OUT_OF_GFX_MEMORY");
        w!(self.out_of_host_memory(),     "OUT_OF_HOST_MEMORY");
        w!(self.no_bound_cl(),            "NO_BOUND_CL");
        w!(self.no_bound_font(),          "NO_BOUND_FONT");
        w!(self.gfx_memory_init(),        "GFX_MEMORY_INIT");
        w!(self.driver_failure(),         "DRIVER_FAILURE");
        w!(self.mutex_init(),             "MUTEX_INIT");
        w!(self.invalid_bo(),             "INVALID_BO");
        w!(self.invalid_cl(),             "INVALID_CL");
        w!(self.invalid_cl_alignment(),   "INVALID_CL_ALIGNMENT");
        w!(self.no_init(),                "NO_INIT");
        w!(self.invalid_sectored_cl_size(), "INVALID_SECTORED_CL_SIZE");
        defmt::write!(f, ")");
    }
}

/// Returns the current accumulated error state.
pub fn get_error() -> Error {
    Error(unsafe { nemagfx_sys::nema_get_error() })
}

/// Returns `true` if a known NemaGFX GPU is present.
pub fn check_gpu_presence() -> bool {
    unsafe { nemagfx_sys::nema_checkGPUPresence() >= 0 }
}

/// Initialises the NemaGFX library.
///
/// # Errors
///
/// Returns the error state on failure.
pub fn init() -> Result<(), Error> {
    let ret = unsafe { nemagfx_sys::nema_init() };
    if ret < 0 {
        Err(get_error())
    } else {
        Ok(())
    }
}

/// Returns the architecture name the library was compiled for.
pub fn sw_device_name() -> &'static CStr {
    // SAFETY: the library returns a pointer to a static string literal.
    unsafe { CStr::from_ptr(nemagfx_sys::nema_get_sw_device_name()) }
}
