//@ only-x86_64
//@ revisions: without_z with_z
//@ compile-flags: -Ctarget-cpu=haswell
//@ [with_z] compile-flags: -Zunstable-target-features
//@ [with_z] check-pass

// Verify crate-root attributes consistently use the stable cfg view unless
// `-Zunstable-target-features` is passed, even when `#![feature(ermsb_target_feature)]` is set.
// In `without_z`, `ermsb_target_feature` must also trigger `unused_features` rather than being
// silently marked used by the crate-root attribute.

#![feature(ermsb_target_feature)]
//[without_z]~^ ERROR feature `ermsb_target_feature` is declared but not used
#![cfg_attr(without_z, deny(unused_features))]
#![warn(dead_code)]
#![cfg_attr(target_feature = "ermsb", allow(dead_code))]

fn unused_fn() {}
//[without_z]~^ WARN function `unused_fn` is never used

fn main() {}
