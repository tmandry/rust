//@ only-x86_64
//@ run-pass
//@ revisions: no_gate with_gate with_gate_disabled z_flag
//@ [no_gate] compile-flags: -Ctarget-cpu=haswell -Ctarget-feature=+rtm
//@ [with_gate] compile-flags: -Ctarget-cpu=haswell -Ctarget-feature=+rtm
//@ [with_gate_disabled] compile-flags: -Ctarget-cpu=x86-64
//@ [z_flag] compile-flags: -Ctarget-cpu=haswell -Ctarget-feature=+rtm -Zunstable-target-features

// Verify that unstable target features in `cfg(target_feature = "...")` evaluate to `false` on
// nightly unless enabled via `#![feature(...)]` on the crate (or `-Zunstable-target-features`),
// and that enabling the `#![feature(...)]` on a CPU without the target feature does not trigger
// `unused_features`.

#![feature(cfg_eval, cfg_target_compact)]
#![cfg_attr(any(with_gate, with_gate_disabled), feature(ermsb_target_feature, rtm_target_feature))]
#![cfg_attr(any(with_gate, with_gate_disabled), deny(unused_features))]

#[cfg(target_feature = "ermsb")]
const CFG_ATTR_ERMSB: bool = true;
#[cfg(not(target_feature = "ermsb"))]
const CFG_ATTR_ERMSB: bool = false;

#[cfg(target_feature = "rtm")]
const CFG_ATTR_RTM: bool = true;
#[cfg(not(target_feature = "rtm"))]
const CFG_ATTR_RTM: bool = false;

#[cfg(target(feature = "ermsb"))]
const CFG_COMPACT_ERMSB: bool = true;
#[cfg(not(target(feature = "ermsb")))]
const CFG_COMPACT_ERMSB: bool = false;

// Exercise outer `#[cfg_attr]` in both the `true` and `false` directions.
#[cfg_attr(not(target_feature = "ermsb"), cfg(false))]
const OUTER_CFG_ATTR: bool = true;
#[cfg_attr(target_feature = "ermsb", cfg(false))]
const OUTER_CFG_ATTR: bool = false;

// Exercise `#[cfg_eval]` together with `#[derive(Debug)]` (`config_tokens: true`).
#[cfg_eval]
#[derive(Debug)]
#[allow(dead_code)]
struct CfgEvalCheck {
    #[cfg(target_feature = "ermsb")]
    ermsb_field: u8,
    always: u8,
}

mod submod {
    #![cfg_attr(target_feature = "ermsb", allow(dead_code))]
    #[cfg(any(with_gate, z_flag))]
    fn unused_only_when_ermsb_visible() {}

    #[cfg_attr(not(target_feature = "ermsb"), cfg(false))]
    pub const SUBMOD_CFG_ATTR: bool = true;
    #[cfg_attr(target_feature = "ermsb", cfg(false))]
    pub const SUBMOD_CFG_ATTR: bool = false;
}

fn main() {
    let expect_unstable = cfg!(any(with_gate, z_flag));
    let expect_avx2 = !cfg!(with_gate_disabled);

    assert_eq!(CFG_ATTR_ERMSB, expect_unstable);
    assert_eq!(CFG_ATTR_RTM, expect_unstable);
    assert_eq!(CFG_COMPACT_ERMSB, expect_unstable);
    assert_eq!(OUTER_CFG_ATTR, expect_unstable);
    assert_eq!(submod::SUBMOD_CFG_ATTR, expect_unstable);
    assert_eq!(cfg!(target_feature = "ermsb"), expect_unstable);
    assert_eq!(cfg!(target_feature = "rtm"), expect_unstable);
    assert_eq!(cfg!(target_feature = "avx2"), expect_avx2);

    let cfg_select_ermsb = cfg_select! {
        target_feature = "ermsb" => true,
        _ => false,
    };
    assert_eq!(cfg_select_ermsb, expect_unstable);

    let mut asm_val: u64 = 0;
    unsafe {
        core::arch::asm!(
            #[cfg(target_feature = "ermsb")]
            "mov {0}, 1",
            #[cfg(not(target_feature = "ermsb"))]
            "mov {0}, 2",
            out(reg) asm_val,
        );
    }
    assert_eq!(asm_val, if expect_unstable { 1 } else { 2 });

    #[cfg(target_feature = "ermsb")]
    let s = CfgEvalCheck { ermsb_field: 42, always: 1 };
    #[cfg(not(target_feature = "ermsb"))]
    let s = CfgEvalCheck { always: 1 };
    let expected_debug = if expect_unstable {
        "CfgEvalCheck { ermsb_field: 42, always: 1 }"
    } else {
        "CfgEvalCheck { always: 1 }"
    };
    assert_eq!(format!("{s:?}"), expected_debug);
}
