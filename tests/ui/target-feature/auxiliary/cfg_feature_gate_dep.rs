//@ compile-flags: -Ctarget-cpu=haswell

// Dependency crate compiled with `-Ctarget-cpu=haswell` (which enables `ermsb` in codegen),
// WITHOUT `#![feature(ermsb_target_feature)]`.

#![feature(allow_internal_unstable)]

pub fn dep_sees_ermsb() -> bool {
    cfg!(target_feature = "ermsb")
}

#[cfg(target_feature = "ermsb")]
pub const DEP_CFG_ERMSB: bool = true;
#[cfg(not(target_feature = "ermsb"))]
pub const DEP_CFG_ERMSB: bool = false;

#[macro_export]
#[allow_internal_unstable(ermsb_target_feature)]
macro_rules! macro_has_ermsb {
    () => {
        cfg!(target_feature = "ermsb")
    };
}

#[macro_export]
#[allow_internal_unstable(ermsb_target_feature)]
macro_rules! macro_cfg_ermsb {
    () => {{
        #[cfg(target_feature = "ermsb")]
        const X: bool = true;
        #[cfg(not(target_feature = "ermsb"))]
        const X: bool = false;
        X
    }};
}

#[macro_export]
#[allow_internal_unstable(ermsb_target_feature)]
macro_rules! macro_cfg_attr_ermsb {
    () => {{
        #[cfg_attr(not(target_feature = "ermsb"), cfg(false))]
        const X: bool = true;
        #[cfg_attr(target_feature = "ermsb", cfg(false))]
        const X: bool = false;
        X
    }};
}
