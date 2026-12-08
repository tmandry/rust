//@ only-x86_64
//@ run-pass
//@ revisions: app_with_gate app_no_gate force_stable
//@ aux-build:cfg_feature_gate_dep.rs
//@ compile-flags: -Ctarget-cpu=haswell
//@ [force_stable] act-as-stable

// Verify per-crate isolation and `#[allow_internal_unstable]` macro hygiene across nightly and
// stable channels:
// - `cfg_feature_gate_dep` does not enable `#![feature(ermsb_target_feature)]`, so its own `cfg`s
//   see `false` even when compiled with `-Ctarget-cpu=haswell` and used by a crate that enables it.
// - Macros marked `#[allow_internal_unstable(ermsb_target_feature)]` still see `true` when
//   expanded inside a crate without `#![feature(ermsb_target_feature)]`, on both nightly and
//   stable (`RUSTC_BOOTSTRAP=-1`).

#![cfg_attr(app_with_gate, feature(ermsb_target_feature))]

extern crate cfg_feature_gate_dep as dep;

fn main() {
    assert!(!dep::dep_sees_ermsb());
    assert!(!dep::DEP_CFG_ERMSB);
    assert_eq!(cfg!(target_feature = "ermsb"), cfg!(app_with_gate));
    assert!(dep::macro_has_ermsb!());
    assert!(dep::macro_cfg_ermsb!());
    assert!(dep::macro_cfg_attr_ermsb!());
}
