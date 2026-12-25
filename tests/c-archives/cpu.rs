//! Say whether this processor has an x86-64 level. Usage: `cpu x86-64-v3` or `cpu x86-64-v4`.
//! Exit 0 when the processor has the level, 1 when it has not, 2 on a bad argument.
//! Build: `rustc tests/c-archives/cpu.rs`.

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn has_level(level: &str) -> Option<bool> {
    let v3 = is_x86_feature_detected!("avx")
        && is_x86_feature_detected!("avx2")
        && is_x86_feature_detected!("bmi1")
        && is_x86_feature_detected!("bmi2")
        && is_x86_feature_detected!("f16c")
        && is_x86_feature_detected!("fma")
        && is_x86_feature_detected!("lzcnt")
        && is_x86_feature_detected!("movbe");
    match level {
        "x86-64-v3" => Some(v3),
        "x86-64-v4" => Some(
            v3 && is_x86_feature_detected!("avx512f")
                && is_x86_feature_detected!("avx512bw")
                && is_x86_feature_detected!("avx512cd")
                && is_x86_feature_detected!("avx512dq")
                && is_x86_feature_detected!("avx512vl"),
        ),
        _ => None,
    }
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
fn has_level(level: &str) -> Option<bool> {
    matches!(level, "x86-64-v3" | "x86-64-v4").then_some(false)
}

fn main() {
    let level = std::env::args().nth(1).unwrap_or_default();
    match has_level(&level) {
        Some(true) => println!("{level}: yes"),
        Some(false) => {
            println!("{level}: no");
            std::process::exit(1);
        }
        None => {
            eprintln!("usage: cpu x86-64-v3|x86-64-v4");
            std::process::exit(2);
        }
    }
}
