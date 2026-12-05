//! Linker scripts for the chip build. Host builds (unit tests) need none.

fn main() {
    println!("cargo::rustc-check-cfg=cfg(one_topology)");
    let topologies = ["SINGLE", "PAIRED_MASTER", "PAIRED_FOLLOWER"]
        .iter()
        .filter(|name| std::env::var_os(format!("CARGO_FEATURE_TOPOLOGY_{name}")).is_some())
        .count();
    if topologies == 1 {
        println!("cargo::rustc-cfg=one_topology");
    }
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=partitions.csv");
    if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("riscv32") {
        println!("cargo::rustc-link-arg-bins=-Tdefmt.x");
        // linkall.x must come last.
        println!("cargo::rustc-link-arg-bins=-Tlinkall.x");
    }
}
