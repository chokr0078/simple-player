//! 실행 파일 옆의 「설정.txt」 — 소리 크기와 음소거, 자막을 켰는지, 연속 재생, 마지막 폴더, 새 버전 확인, 고른 언어. 본 영상의 이름은 적지 않는다.

use crate::update::Saved;
use std::path::PathBuf;

#[derive(Clone, PartialEq)]
pub struct Settings {
    pub volume: f64,
    pub muted: bool,
    pub subtitles: bool,
    pub series: bool,
    pub folder: String,
    pub update: Saved,
    /// `ko`·`en`. 고른 적이 없으면 비어 있고 윈도 언어를 따른다.
    pub lang: String,
}

/// 시험으로 띄웠는가.
pub fn test() -> bool { std::env::var_os("SIMPLEPLAYER_DATA").is_some() }

fn file() -> PathBuf {
    match std::env::var_os("SIMPLEPLAYER_DATA") {
        Some(d) => PathBuf::from(d).join("설정.txt"), // 시험용
        None => std::env::current_exe().unwrap_or_default().with_file_name("설정.txt"),
    }
}

pub fn load() -> Settings {
    let s = std::fs::read_to_string(file()).unwrap_or_default();
    let get = |k: &str| s.lines().find_map(|l| l.trim_start_matches('\u{feff}').strip_prefix(k)).unwrap_or("").trim().to_string();
    let volume = get("소리=").parse::<f64>().ok().filter(|v| v.is_finite()).unwrap_or(100.);
    Settings {
        volume: volume.clamp(0., 100.),
        muted: get("음소거=") == "켬",
        subtitles: get("자막=") != "끔",
        series: get("연속 재생=") == "켬",
        folder: get("폴더="),
        update: Saved { daily: get("새 버전 확인=") != "끔", checked: get("확인한 날="), noticed: get("새 버전=") },
        lang: get("언어="),
    }
}

/// 창이 여럿일 때 서로의 것을 지우지 않도록 바뀐 것만 고쳐 적는다. 적지 못해도 재생은 그대로 한다.
pub fn change(f: impl FnOnce(&mut Settings)) {
    let old = load();
    let mut new = old.clone();
    f(&mut new);
    if new == old && file().exists() {
        return;
    }
    let tmp = file().with_extension(format!("{}.tmp", std::process::id()));
    let u = &new.update;
    let mut text = format!(
        "소리={:.0}\r\n음소거={}\r\n자막={}\r\n연속 재생={}\r\n폴더={}\r\n새 버전 확인={}\r\n확인한 날={}\r\n새 버전={}\r\n",
        new.volume, if new.muted { "켬" } else { "끔" }, if new.subtitles { "켬" } else { "끔" }, if new.series { "켬" } else { "끔" }, new.folder, if u.daily { "켬" } else { "끔" }, u.checked, u.noticed
    );
    if !new.lang.is_empty() {
        text += &format!("언어={}\r\n", new.lang);
    }
    if std::fs::write(&tmp, text).is_err() || std::fs::rename(&tmp, file()).is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
}
