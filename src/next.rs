//! 다음에 볼 영상 찾기. 필요할 때마다 폴더의 이름만 한 번 읽고, 목록은 갖고 있지 않는다.

use crate::{assoc, wide};
use std::cmp::Ordering;
use std::path::{Path, PathBuf};
use windows_sys::Win32::UI::Shell::StrCmpLogicalW;

/// 탐색기와 같은 이름순. a2 가 a10 보다 앞이다.
fn order(a: &str, b: &str) -> Ordering { unsafe { StrCmpLogicalW(wide(a).as_ptr(), wide(b).as_ptr()).cmp(&0) } }

/// 폴더 바로 안에 있는 영상의 이름.
fn names(dir: &Path) -> Vec<String> {
    let video = |n: &str| !n.starts_with("._") && n.rsplit_once('.').is_some_and(|(_, e)| assoc::VIDEO.contains(&e.to_lowercase().as_str()));
    let Ok(all) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut v: Vec<String> = all.flatten().filter(|e| !e.path().is_dir()).map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| video(n)).collect();
    v.sort_by(|a, b| order(a, b));
    v
}

fn split(file: &str) -> Option<(PathBuf, String)> {
    let p = std::path::absolute(file).ok()?;
    Some((p.parent()?.to_path_buf(), p.file_name()?.to_string_lossy().into_owned()))
}
fn join(dir: &Path, name: &str) -> String { dir.join(name).to_string_lossy().into_owned() }

/// 폴더의 첫 영상.
pub fn first(dir: &str) -> Option<String> {
    let dir = std::path::absolute(dir).ok()?;
    names(&dir).first().map(|n| join(&dir, n))
}

/// 같은 폴더에서 이름순으로 다음(`back` 이면 이전) 영상.
pub fn in_folder(file: &str, back: bool) -> Option<String> {
    let (dir, cur) = split(file)?;
    let all = names(&dir);
    let n = if back { all.iter().rev().find(|n| order(n, &cur) == Ordering::Less) } else { all.iter().find(|n| order(n, &cur) == Ordering::Greater) };
    n.map(|n| join(&dir, n))
}

/// 같은 폴더에서 번호만 하나 큰(`back` 이면 작은) 영상.
pub fn by_number(file: &str, back: bool) -> Option<String> {
    let (dir, cur) = split(file)?;
    pick(&names(&dir), &cur, back).map(|n| join(&dir, n))
}

/// 이름을 글자와 숫자로 나눈다. 확장자는 뺀다. 숫자는 앞의 0 을 떼어 비교한다.
fn parts(name: &str) -> Vec<Result<u64, String>> {
    let stem = name.rsplit_once('.').map_or(name, |s| s.0).to_lowercase();
    let mut v: Vec<(bool, String)> = Vec::new();
    for c in stem.chars() {
        let digit = c.is_ascii_digit();
        match v.last_mut() { Some((d, s)) if *d == digit => s.push(c), _ => v.push((digit, c.into())) }
    }
    v.into_iter().map(|(d, s)| if d { s.parse().map_err(|_| s) } else { Err(s) }).collect()
}

/// 번호가 여럿이면(시즌과 회차) 다른 파일과 달라지는 것 가운데 맨 뒤의 것이 회차다. 그래서 다음 시즌으로는 넘어가지 않는다.
fn pick<'a>(names: &'a [String], cur: &str, back: bool) -> Option<&'a str> {
    let me = parts(cur);
    let mut found: Vec<(usize, u64, &str)> = Vec::new();
    for n in names {
        let it = parts(n);
        if it.len() != me.len() { continue }
        let mut other = (0..me.len()).filter(|&i| me[i] != it[i]);
        if let (Some(i), None) = (other.next(), other.next()) {
            if let (Ok(_), Ok(b)) = (&me[i], &it[i]) { found.push((i, *b, n)) }
        }
    }
    let at = found.iter().map(|f| f.0).max()?;
    let now = me[at].as_ref().ok()?;
    let want = if back { now.checked_sub(1)? } else { now.checked_add(1)? };
    let ext = |n: &str| n.rsplit_once('.').map(|e| e.1.to_lowercase());
    let mut same: Vec<&str> = found.iter().filter(|f| f.0 == at && f.1 == want).map(|f| f.2).collect();
    same.sort_by_key(|n| ext(n) != ext(cur));
    same.first().copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn go(names: &[&str], cur: &str, back: bool) -> Option<String> { pick(&names.iter().map(|s| s.to_string()).collect::<Vec<_>>(), cur, back).map(|s| s.into()) }
    fn next(names: &[&str], cur: &str) -> Option<String> { go(names, cur, false) }

    #[test]
    fn numbers() {
        let a = ["a1.mp4", "a2.mp4", "a9.mp4", "a10.mkv", "b3.mp4"];
        assert_eq!(next(&a, "a1.mp4").as_deref(), Some("a2.mp4"));
        assert_eq!(next(&a, "a2.mp4"), None); // a3 이 없다
        assert_eq!(next(&a, "a9.mp4").as_deref(), Some("a10.mkv"));
        assert_eq!(next(&a, "a10.mkv"), None);
        assert_eq!(go(&a, "a10.mkv", true).as_deref(), Some("a9.mp4"));
        assert_eq!(go(&a, "a1.mp4", true), None);
        assert_eq!(go(&["a0.mp4", "a1.mp4"], "a0.mp4", true), None);
        assert_eq!(next(&["A01 강의.mp4", "a02 강의.MP4", "a03 다른 강의.mp4"], "A01 강의.mp4").as_deref(), Some("a02 강의.MP4"));
        assert_eq!(next(&["a1.mp4", "a2.avi", "a2.mp4"], "a1.mp4").as_deref(), Some("a2.mp4"));
        assert_eq!(next(&["영상.mp4", "다른 영상.mp4"], "영상.mp4"), None);
        assert_eq!(next(&["99999999999999999999999.mp4", "a.mp4"], "99999999999999999999999.mp4"), None);
    }

    #[test]
    fn seasons() {
        let s = ["S01E11 1080p.mkv", "S01E12 1080p.mkv", "S02E01 1080p.mkv", "S02E12 1080p.mkv"];
        assert_eq!(next(&s, "S01E11 1080p.mkv").as_deref(), Some("S01E12 1080p.mkv"));
        assert_eq!(next(&s, "S01E12 1080p.mkv"), None);
        assert_eq!(go(&s, "S02E12 1080p.mkv", true), None);
    }

    #[test]
    fn folder() {
        let d = std::env::temp_dir().join(format!("simpleplayer-next-{}", std::process::id()));
        std::fs::create_dir_all(d.join("안.mp4")).unwrap();
        for n in ["나 10.mp4", "나 2.mkv", "가.avi", "메모.txt", "._가.avi"] { std::fs::write(d.join(n), "").unwrap() }
        let f = |n: &str| d.join(n).to_string_lossy().into_owned();
        assert_eq!(first(&d.to_string_lossy()), Some(f("가.avi")));
        assert_eq!(in_folder(&f("가.avi"), false), Some(f("나 2.mkv")));
        assert_eq!(in_folder(&f("나 2.mkv"), false), Some(f("나 10.mp4")));
        assert_eq!(in_folder(&f("나 10.mp4"), false), None);
        assert_eq!(in_folder(&f("나 10.mp4"), true), Some(f("나 2.mkv")));
        assert_eq!(in_folder(&f("가.avi"), true), None);
        for n in ["나 10.mp4", "나 2.mkv", "가.avi", "메모.txt", "._가.avi"] { std::fs::remove_file(d.join(n)).unwrap() }
        std::fs::remove_dir(d.join("안.mp4")).unwrap();
        std::fs::remove_dir(d).unwrap();
    }
}
