//! 저장할 장면의 이름 — 윈도의 「사진」 폴더 아래 프로그램 이름의 폴더에 「영상 이름 0-12-34.567.png」.

use std::path::{Path, PathBuf};
use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::UI::Shell::{FOLDERID_Pictures, SHGetKnownFolderPath};

fn pictures() -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("SIMPLEPLAYER_DATA") { return Some(PathBuf::from(d).join("사진")) } // 시험용
    unsafe {
        let mut s = std::ptr::null_mut();
        let ok = SHGetKnownFolderPath(&FOLDERID_Pictures, 0, std::ptr::null_mut(), &mut s) >= 0;
        let d = if ok { Some(PathBuf::from(String::from_utf16_lossy(std::slice::from_raw_parts(s, (0..).take_while(|&n| *s.add(n) != 0).count())))) } else { None };
        CoTaskMemFree(s as _);
        d
    }
}

/// 폴더가 없으면 만든다. 같은 장면을 다시 저장하면 같은 파일이 된다.
pub fn path(video: &str, at: f64) -> Option<String> {
    let dir = pictures()?.join(crate::name());
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir.join(file_name(video, at)?).to_string_lossy().into_owned())
}

fn file_name(video: &str, at: f64) -> Option<String> {
    let stem: String = Path::new(video).file_stem()?.to_string_lossy().chars().take(120).collect();
    let ms = (at.max(0.) * 1000.).round() as u64;
    Some(format!("{} {}-{:02}-{:02}.{:03}.png", stem.trim_end(), ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(file_name(r"D:\영상\여행 1.5부.mp4", 3725.0304).as_deref(), Some("여행 1.5부 1-02-05.030.png"));
        assert_eq!(file_name("a.mkv", -1.).as_deref(), Some("a 0-00-00.000.png"));
    }

    #[test]
    fn pictures_folder() { assert!(pictures().unwrap().is_dir()) }
}
