// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright 2026 Mark Constable <mc@mixviu.ai>

use std::{
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

const RELEASE_VERSION_ENV: &str = "MIX_RELEASE_VERSION";
const BUILD_STAMP_ENV: &str = "MIX_BUILD_STAMP";

fn main() {
    println!("cargo:rerun-if-env-changed={RELEASE_VERSION_ENV}");
    let release = std::env::var_os(RELEASE_VERSION_ENV);
    let release = release
        .as_ref()
        .and_then(|raw| validate_release(raw.as_encoded_bytes()));
    if let Some(version) = release {
        println!("cargo:rustc-env=MIX_RELEASE={version}");
    }

    println!("cargo:rerun-if-env-changed={BUILD_STAMP_ENV}");
    let stamped = stamped(
        std::env::var("PROFILE").ok().as_deref(),
        std::env::var(BUILD_STAMP_ENV).ok().as_deref(),
    );
    let git_if_stamped = |args: &[&str]| if stamped { git(args) } else { None };
    let none = if stamped {
        "unknown".to_string()
    } else {
        "0".repeat(40)
    };

    let sha = git_if_stamped(&["rev-parse", "--short=12", "HEAD"])
        .unwrap_or_else(|| none.chars().take(12).collect());
    let sha_full = git_if_stamped(&["rev-parse", "HEAD"]).unwrap_or(none);
    let dirty = git_if_stamped(&["status", "--porcelain"])
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);

    println!("cargo:rustc-env=MIX_GIT_SHA={sha}");
    println!("cargo:rustc-env=MIX_GIT_SHA_FULL={sha_full}");
    println!(
        "cargo:rustc-env=MIX_GIT_DIRTY={}",
        if dirty { 1 } else { 0 }
    );

    let built = if stamped {
        build_time()
    } else {
        "unknown".to_string()
    };
    println!("cargo:rustc-env=MIX_BUILD_TIME={built}");

    let pkg = std::env::var("CARGO_PKG_NAME").unwrap_or_else(|_| "unknown".to_string());
    let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "unknown".to_string());
    println!(
        "cargo:rustc-env=MIX_BUILDINFO_MARKER={}{}{}",
        "MIX-BUILD",
        "INFO:1:",
        provenance_json(&pkg, &version, release, &sha, &sha_full, dirty, &built)
    );

    if let Ok(manifest) = std::env::var("CARGO_MANIFEST_DIR") {
        println!("cargo:rerun-if-changed={manifest}/src");
        println!("cargo:rerun-if-changed={manifest}/Cargo.toml");
    }
    if let Some(git_dir) = git_if_stamped(&["rev-parse", "--git-dir"]) {
        println!("cargo:rerun-if-changed={}/HEAD", git_dir.trim());
    }
    if let Some(common) = git_if_stamped(&["rev-parse", "--git-common-dir"]) {
        let c = common.trim();
        println!("cargo:rerun-if-changed={c}/packed-refs");
        if let Some(reff) = git_if_stamped(&["symbolic-ref", "--quiet", "HEAD"]) {
            println!("cargo:rerun-if-changed={c}/{}", reff.trim());
        }
    }
    if stamped {
        println!("cargo:rerun-if-env-changed=SOURCE_DATE_EPOCH");
    }
}

fn stamped(profile: Option<&str>, asked: Option<&str>) -> bool {
    profile != Some("debug") || asked == Some("1")
}

fn validate_release(raw: &[u8]) -> Option<&str> {
    let message = "MIX_RELEASE_VERSION must be at most 64 bytes of printable ASCII without spaces or quotes after trimming";
    let version = std::str::from_utf8(raw).expect(message).trim();
    assert!(
        version.len() <= 64
            && version
                .bytes()
                .all(|b| b.is_ascii_graphic() && !matches!(b, b'\'' | b'"')),
        "{message}"
    );
    (!version.is_empty()).then_some(version)
}

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() { None } else { Some(s) }
}

fn build_time() -> String {
    let epoch = match std::env::var("SOURCE_DATE_EPOCH") {
        Ok(raw) if raw.trim().parse::<i64>().is_ok() => raw.trim().parse::<i64>().unwrap(),
        Ok(_) => {
            println!(
                "cargo:warning=SOURCE_DATE_EPOCH is set but not a valid integer; \
                 using epoch 0 for MIX_BUILD_TIME (deterministic, not wall-clock)"
            );
            0
        }
        Err(_) => SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0),
    };
    rfc3339_utc(epoch)
}

fn rfc3339_utc(epoch_secs: i64) -> String {
    let days = epoch_secs.div_euclid(86_400);
    let rem = epoch_secs.rem_euclid(86_400);
    let (hour, minute, second) = (rem / 3600, (rem % 3600) / 60, rem % 60);

    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { y + 1 } else { y };

    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

fn provenance_json(
    pkg: &str,
    version: &str,
    release: Option<&str>,
    git_sha: &str,
    git_sha_full: &str,
    git_dirty: bool,
    build_time: &str,
) -> String {
    let mut json = format!(
        "{{\"component\":{},\"version\":{},\"git_sha\":{},\"git_sha_full\":{},\"git_dirty\":{},\"build_time\":{}",
        json_str(pkg),
        json_str(version),
        json_str(git_sha),
        json_str(git_sha_full),
        git_dirty,
        json_str(build_time),
    );
    if let Some(release) = release {
        json.push_str(",\"release\":");
        json.push_str(&json_str(release));
    }
    json.push('}');
    json
}

fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '{' => out.push_str("\\u007b"),
            '}' => out.push_str("\\u007d"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
