// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright 2026 Mark Constable <mc@mixviu.ai>

//! Compile-time build provenance and `--version` handling for `av`.

use std::io::Write;

/// Compile-time build provenance captured by `build.rs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildInfo {
    pub pkg: &'static str,
    pub version: &'static str,
    pub release: Option<&'static str>,
    pub git_sha: &'static str,
    pub git_sha_full: &'static str,
    pub git_dirty: bool,
    pub build_time: &'static str,
}

impl BuildInfo {
    /// Human one-line form: `<pkg> <version> (<sha>[-dirty], built <time>)`,
    /// or with a release: `<pkg> <release> (<version>, <sha>[-dirty], built <time>)`.
    pub fn line(&self) -> String {
        let sha = self.git_sha;
        let dirty = if self.git_dirty { "-dirty" } else { "" };
        let built = self.build_time;
        match self.release {
            Some(release) => format!(
                "{} {release} ({}, {sha}{dirty}, built {built})",
                self.pkg, self.version
            ),
            None => format!(
                "{} {} ({sha}{dirty}, built {built})",
                self.pkg, self.version
            ),
        }
    }

    /// Machine JSON form carrying the full 40-hex commit SHA.
    pub fn json(&self) -> String {
        let mut json = format!(
            "{{\"component\":{},\"version\":{},\"git_sha\":{},\"git_sha_full\":{},\"git_dirty\":{},\"build_time\":{}",
            json_str(self.pkg),
            json_str(self.version),
            json_str(self.git_sha),
            json_str(self.git_sha_full),
            self.git_dirty,
            json_str(self.build_time),
        );
        if let Some(release) = self.release {
            json.push_str(",\"release\":");
            json.push_str(&json_str(release));
        }
        json.push('}');
        json
    }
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

/// Build provenance for this `av` build.
pub fn build_info() -> BuildInfo {
    #[used]
    static MIX_BUILDINFO_MARKER: Option<&str> = option_env!("MIX_BUILDINFO_MARKER");
    let _ = core::hint::black_box(&MIX_BUILDINFO_MARKER);
    BuildInfo {
        pkg: env!("CARGO_PKG_NAME"),
        version: env!("CARGO_PKG_VERSION"),
        release: option_env!("MIX_RELEASE"),
        git_sha: option_env!("MIX_GIT_SHA").unwrap_or("unknown"),
        git_sha_full: option_env!("MIX_GIT_SHA_FULL").unwrap_or("unknown"),
        git_dirty: matches!(option_env!("MIX_GIT_DIRTY"), Some("1" | "true")),
        build_time: option_env!("MIX_BUILD_TIME").unwrap_or("unknown"),
    }
}

/// Answer a `--version`/`-V` query anywhere before `--`, or `None`.
pub fn version_request(args: &[String], info: BuildInfo) -> Option<String> {
    let rest = args.get(1..).unwrap_or(&[]);
    let mut asked = false;
    let mut json = false;
    for arg in rest.iter().take_while(|a| a.as_str() != "--") {
        match arg.as_str() {
            "--version" | "-V" => asked = true,
            "--json" => json = true,
            _ => {}
        }
    }
    if !asked {
        return None;
    }
    Some(if json { info.json() } else { info.line() })
}

/// Print the version answer and exit 0 when argv asks for `--version`/`-V`.
pub fn exit_on_version() {
    let info = build_info();
    let args: Vec<String> = std::env::args_os()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    if let Some(text) = version_request(&args, info) {
        let mut out = std::io::stdout().lock();
        let _ = writeln!(out, "{text}");
        let _ = out.flush();
        std::process::exit(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn demo() -> BuildInfo {
        BuildInfo {
            pkg: "av",
            version: "0.1.2",
            release: None,
            git_sha: "abc123def456",
            git_sha_full: "abc123def456abc123def456abc123def456abc1",
            git_dirty: false,
            build_time: "2026-06-01T00:00:00Z",
        }
    }

    fn argv(rest: &[&str]) -> Vec<String> {
        std::iter::once("av")
            .chain(rest.iter().copied())
            .map(str::to_string)
            .collect()
    }

    #[test]
    fn formats_clean_dirty_and_release_lines() {
        assert_eq!(
            demo().line(),
            "av 0.1.2 (abc123def456, built 2026-06-01T00:00:00Z)"
        );
        let dirty = BuildInfo {
            git_dirty: true,
            ..demo()
        };
        assert_eq!(
            dirty.line(),
            "av 0.1.2 (abc123def456-dirty, built 2026-06-01T00:00:00Z)"
        );
        let release = BuildInfo {
            release: Some("0.1.2-rc1"),
            git_dirty: true,
            ..demo()
        };
        assert_eq!(
            version_request(&argv(&["--version"]), release).as_deref(),
            Some("av 0.1.2-rc1 (0.1.2, abc123def456-dirty, built 2026-06-01T00:00:00Z)")
        );
        assert_eq!(
            version_request(&argv(&["--version", "--json"]), release).as_deref(),
            Some(concat!(
                r#"{"component":"av","version":"0.1.2","git_sha":"abc123def456","#,
                r#""git_sha_full":"abc123def456abc123def456abc123def456abc1","git_dirty":true,"#,
                r#""build_time":"2026-06-01T00:00:00Z","release":"0.1.2-rc1"}"#,
            ))
        );
    }

    #[test]
    fn honours_version_flags_before_dashdash_only() {
        for flag in ["--version", "-V"] {
            assert_eq!(
                version_request(&argv(&[flag]), demo()).as_deref(),
                Some("av 0.1.2 (abc123def456, built 2026-06-01T00:00:00Z)")
            );
        }
        assert!(version_request(&argv(&["probe", "--version"]), demo()).is_some());
        assert!(version_request(&argv(&["probe", "--", "--version"]), demo()).is_none());
        assert!(version_request(&argv(&["--versionx"]), demo()).is_none());
        assert!(version_request(&["--version".to_string()], demo()).is_none());
    }
}
