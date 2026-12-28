//! 영상 파일에 연결 — 윈도의 「연결 프로그램」과 「기본 앱」 목록에 이름을 올린다.
//!
//! 지금 사용자의 것(HKCU)에만 적고, 해제하면 적은 것만 지운다. 기본 앱으로 정하는 것은 윈도 설정에서 사용자가 한다.

use crate::lang::t;
use crate::wide;
use std::ptr::{null, null_mut};
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::UI::Shell::{SHChangeNotify, SHCNE_ASSOCCHANGED, SHCNF_IDLIST};

pub const VIDEO: [&str; 20] = [
    "mp4", "mkv", "avi", "mov", "wmv", "webm", "m4v", "ts", "m2ts", "mts", "tp", "flv", "mpg", "mpeg", "vob", "ogv", "3gp", "asf", "rmvb", "divx",
];
const PROG: &str = "SimplePlayer.Video";

/// 시험할 때는 `SIMPLEPLAYER_REG` 로 준 키 아래에만 적는다.
fn root() -> String {
    std::env::var("SIMPLEPLAYER_REG").unwrap_or_else(|_| "Software".into())
}
fn exe() -> String {
    std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_default()
}

/// (키, 값 이름, 값). 우리 이름의 키는 해제할 때 통째로, 남의 키에 적은 것은 그 값만 지운다.
fn values() -> Vec<(String, String, String)> {
    let (r, exe) = (root(), exe());
    let (prog, cap) = (format!(r"{r}\Classes\{PROG}"), format!(r"{r}\SimplePlayer\Capabilities"));
    let mut v = vec![
        (prog.clone(), String::new(), t("영상", "Video").into()),
        (format!(r"{prog}\DefaultIcon"), String::new(), format!("\"{exe}\",0")),
        (format!(r"{prog}\shell\open\command"), String::new(), format!("\"{exe}\" \"%1\"")),
        (cap.clone(), "ApplicationName".into(), crate::name().into()),
        (cap.clone(), "ApplicationDescription".into(), t("영상만 보여 주는 재생기", "Video player with nothing but the video").into()),
        (format!(r"{r}\RegisteredApplications"), "SimplePlayer".into(), cap.clone()),
    ];
    for e in VIDEO {
        v.push((format!(r"{cap}\FileAssociations"), format!(".{e}"), PROG.into()));
        v.push((format!(r"{r}\Classes\.{e}\OpenWithProgids"), PROG.into(), String::new()));
    }
    v
}

pub fn registered() -> bool {
    let key = wide(&format!(r"{}\Classes\{PROG}\shell\open\command", root()));
    let (mut b, mut n) = ([0u16; 1024], 2048u32);
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), null(), RRF_RT_REG_SZ, null_mut(), b.as_mut_ptr() as _, &mut n) };
    r == 0 && String::from_utf16_lossy(&b[..n as usize / 2]).contains(&exe())
}

pub fn register() -> bool {
    let ok = values().iter().all(|(key, name, data)| {
        let d = wide(data);
        unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, wide(key).as_ptr(), wide(name).as_ptr(), REG_SZ, d.as_ptr() as _, d.len() as u32 * 2) == 0 }
    });
    if !ok {
        unregister();
    }
    refresh();
    ok
}

pub fn unregister() {
    let r = root();
    unsafe {
        for (key, name, _) in values() {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, wide(&key).as_ptr(), wide(&name).as_ptr());
        }
        for tree in [format!(r"{r}\Classes\{PROG}"), format!(r"{r}\SimplePlayer")] {
            RegDeleteTreeW(HKEY_CURRENT_USER, wide(&tree).as_ptr());
        }
    }
    refresh();
}

fn refresh() {
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED as i32, SHCNF_IDLIST, null(), null()) };
}
