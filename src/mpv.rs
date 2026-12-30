//! 재생 엔진(libmpv). 창이 먼저 뜬 뒤에 불러온다.

use crate::lang::t;
use crate::wide;
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::ptr::null;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::LibraryLoader::*;

type H = *mut c_void;

#[repr(C)]
struct RawEvent { id: c_int, error: c_int, user: u64, data: *mut c_void }
#[repr(C)]
struct RawProperty { name: *const c_char, format: c_int, data: *mut c_void }
#[repr(C)]
struct RawEnd { reason: c_int, error: c_int }
/// 엔진이 묶어서 주는 값. `format` 이 무엇인지 알려 준다.
#[repr(C)]
struct Node { data: *mut c_void, format: c_int }
#[repr(C)]
struct List { len: c_int, values: *const Node, keys: *const *const c_char }

/// 영상에 든 음성이나 자막 하나. 번호는 종류마다 1부터 센다.
#[derive(Clone, PartialEq)]
pub struct Track { pub id: i64, pub lang: String, pub title: String }
#[derive(Default)]
pub struct Tracks { pub audio: Vec<Track>, pub sub: Vec<Track> }

unsafe fn tracks(root: &Node) -> Tracks {
    let mut all = Tracks::default();
    if root.format != ARRAY || root.data.is_null() { return all }
    let list = &*(root.data as *const List);
    for i in 0..list.len as usize {
        let n = &*list.values.add(i);
        if n.format != MAP || n.data.is_null() { continue }
        let map = &*(n.data as *const List);
        let (mut kind, mut t) = (String::new(), Track { id: 0, lang: String::new(), title: String::new() });
        for j in 0..map.len as usize {
            let v = &*map.values.add(j);
            let text = || if v.format == STRING { CStr::from_ptr(v.data as *const c_char).to_string_lossy().into_owned() } else { String::new() };
            match CStr::from_ptr(*map.keys.add(j)).to_bytes() {
                b"type" => kind = text(),
                b"id" if v.format == INT => t.id = v.data as i64,
                b"lang" => t.lang = text(),
                b"title" => t.title = text(),
                _ => {}
            }
        }
        match kind.as_str() { "audio" => all.audio.push(t), "sub" => all.sub.push(t), _ => {} }
    }
    all
}

const STRING: c_int = 1;
const FLAG: c_int = 3;
const INT: c_int = 4;
const DOUBLE: c_int = 5;
const NODE: c_int = 6;
const ARRAY: c_int = 7;
const MAP: c_int = 8;
/// 답을 받아야 하는 일의 번호.
const SAVE: u64 = 1;
const LOOK: u64 = 2;

pub enum Event {
    Position(f64),
    Length(f64),
    Volume(f64),
    Paused(bool),
    Muted(bool),
    Ended(bool),
    /// 고른 자막의 번호. 없으면 0. 켜고 끈 것과는 상관없다.
    Subtitle(i64),
    /// 고른 음성의 번호. 없으면 0.
    Audio(i64),
    /// 고를 수 있는 음성과 자막이 바뀌었다.
    Tracks(Tracks),
    /// 새 영상을 열었다. 그 영상의 음성과 자막.
    Loaded(Tracks),
    /// 장면을 저장했는가.
    Saved(bool),
    /// 이동이 끝나고 새 장면이 나왔다.
    Moved,
    /// 열지 못했다.
    Failed,
    Other,
}

pub struct Mpv {
    h: H,
    command: unsafe extern "C" fn(H, u64, *const *const c_char) -> c_int,
    get: unsafe extern "C" fn(H, u64, *const c_char, c_int) -> c_int,
    wait: unsafe extern "C" fn(H, f64) -> *mut RawEvent,
    destroy: unsafe extern "C" fn(H),
}

impl Mpv {
    /// 새 일이 생길 때마다 `wake(owner)` 를 부른다(엔진의 다른 실행 흐름에서).
    pub fn open(video: HWND, owner: HWND, wake: unsafe extern "C" fn(*mut c_void), volume: f64, muted: bool, subtitles: bool) -> Result<Mpv, &'static str> {
        unsafe {
            let dll = std::env::current_exe().unwrap_or_default().with_file_name("libmpv-2.dll");
            // 딸린 DLL 은 이 폴더와 윈도 폴더에서만 찾는다.
            let lib = LoadLibraryExW(wide(&dll.to_string_lossy()).as_ptr(), std::ptr::null_mut(), LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32);
            if lib.is_null() {
                return Err(t("libmpv-2.dll 을 불러오지 못했습니다.\n실행 파일과 같은 폴더에 있어야 합니다.", "Could not load libmpv-2.dll.\nIt must be in the same folder as the program."));
            }
            macro_rules! f {
                ($n:literal) => {
                    match GetProcAddress(lib, concat!($n, "\0").as_ptr()) {
                        Some(p) => std::mem::transmute(p),
                        None => return Err(t("libmpv-2.dll 이 맞지 않습니다.", "This libmpv-2.dll does not match the program.")),
                    }
                };
            }
            let create: unsafe extern "C" fn() -> H = f!("mpv_create");
            let set: unsafe extern "C" fn(H, *const c_char, *const c_char) -> c_int = f!("mpv_set_option_string");
            let init: unsafe extern "C" fn(H) -> c_int = f!("mpv_initialize");
            let observe: unsafe extern "C" fn(H, u64, *const c_char, c_int) -> c_int = f!("mpv_observe_property");
            let wakeup: unsafe extern "C" fn(H, unsafe extern "C" fn(*mut c_void), *mut c_void) = f!("mpv_set_wakeup_callback");
            let m = Mpv { h: create(), command: f!("mpv_command_async"), get: f!("mpv_get_property_async"), wait: f!("mpv_wait_event"), destroy: f!("mpv_terminate_destroy") };
            if m.h.is_null() {
                return Err(t("재생 엔진을 시작하지 못했습니다.", "Could not start the playback engine."));
            }
            let option = |k: &str, v: &str| {
                if let (Ok(k), Ok(v)) = (CString::new(k), CString::new(v)) {
                    set(m.h, k.as_ptr(), v.as_ptr());
                }
            };
            option("wid", &(video as isize).to_string());
            option("volume", &format!("{volume:.0}"));
            option("mute", if muted { "yes" } else { "no" });
            option("sub-visibility", if subtitles { "yes" } else { "no" });
            for (k, v) in [
                // 설정 파일·화면 단추·확장·기록을 모두 끈다.
                ("config", "no"), ("osc", "no"), ("load-scripts", "no"), ("ytdl", "no"), ("osd-level", "0"),
                ("input-default-bindings", "no"), ("input-vo-keyboard", "no"),
                // 끝나면 마지막 장면에 머물고, 되돌리면 다시 재생한다.
                ("keep-open", "yes"), ("keep-open-pause", "no"),
                ("hwdec", "auto-safe"), ("vo", "gpu"), ("gpu-context", "d3d11"),
                ("demuxer-max-bytes", "32MiB"), ("demuxer-max-back-bytes", "8MiB"),
                ("sub-auto", "exact"), ("subs-fallback", "yes"), ("reset-on-next-file", "sid,aid,sub-delay"), ("sub-font", "Malgun Gothic"),
                ("volume-max", "100"), ("audio-client-name", crate::name()),
            ] {
                option(k, v);
            }
            // 영상 안에 자막이 여럿이면 한국어를 먼저 고른다. 영어 화면에서는 윈도 언어와 영상의 기본 표시를 따른다.
            if !crate::lang::english() { option("slang", "ko,kor"); }
            // 시험용 — 「vo=gpu-next;hwdec=no」처럼 덮어쓴다.
            for kv in std::env::var("SIMPLEPLAYER_OPTS").unwrap_or_default().split(';') {
                if let Some((k, v)) = kv.split_once('=') {
                    option(k, v);
                }
            }
            if init(m.h) < 0 {
                return Err(t("재생 엔진을 시작하지 못했습니다.", "Could not start the playback engine."));
            }
            wakeup(m.h, wake, owner);
            for (n, f) in [(c"time-pos", DOUBLE), (c"duration", DOUBLE), (c"volume", DOUBLE), (c"pause", FLAG), (c"mute", FLAG), (c"eof-reached", FLAG), (c"current-tracks/sub/id", INT), (c"current-tracks/audio/id", INT), (c"track-list", NODE)] {
                observe(m.h, 0, n.as_ptr(), f);
            }
            Ok(m)
        }
    }

    pub fn run(&self, words: &[&str]) { self.send(0, words) }

    /// 보이는 장면을 영상의 본래 크기로 저장한다. 자막은 켜 두었을 때만 들어간다.
    pub fn save(&self, file: &str) { self.send(SAVE, &["screenshot-to-file", file, "subtitles"]) }

    fn send(&self, id: u64, words: &[&str]) {
        let Ok(c) = words.iter().map(|s| CString::new(*s)).collect::<Result<Vec<_>, _>>() else { return };
        let mut p: Vec<*const c_char> = c.iter().map(|s| s.as_ptr()).collect();
        p.push(null());
        unsafe { (self.command)(self.h, id, p.as_ptr()) };
    }

    pub fn next(&self) -> Option<Event> {
        unsafe {
            let e = &*(self.wait)(self.h, 0.);
            Some(match e.id {
                0 => return None,
                7 if (*(e.data as *const RawEnd)).reason == 4 => Event::Failed,
                5 if e.user == SAVE => Event::Saved(e.error >= 0),
                // 바뀐 것을 알리는 때는 들쭉날쭉하므로, 새 영상을 연 뒤에 따로 물어 확실히 그 영상의 것을 받는다.
                8 => { (self.get)(self.h, LOOK, c"track-list".as_ptr(), NODE); Event::Other }
                3 if e.user == LOOK && e.error >= 0 && !e.data.is_null() => {
                    let p = &*(e.data as *const RawProperty);
                    if p.format == NODE && !p.data.is_null() { Event::Loaded(tracks(&*(p.data as *const Node))) } else { Event::Other }
                }
                21 => Event::Moved,
                22 => {
                    let p = &*(e.data as *const RawProperty);
                    let name = CStr::from_ptr(p.name).to_bytes();
                    if p.data.is_null() || p.format == 0 {
                        return Some(match name { b"eof-reached" => Event::Ended(false), b"current-tracks/sub/id" => Event::Subtitle(0), b"current-tracks/audio/id" => Event::Audio(0), b"track-list" => Event::Tracks(Tracks::default()), _ => Event::Other });
                    }
                    let number = || *(p.data as *const f64);
                    let flag = || *(p.data as *const c_int) != 0;
                    match name {
                        b"time-pos" => Event::Position(number()),
                        b"duration" => Event::Length(number()),
                        b"volume" => Event::Volume(number()),
                        b"pause" => Event::Paused(flag()),
                        b"mute" => Event::Muted(flag()),
                        b"current-tracks/sub/id" => Event::Subtitle(*(p.data as *const i64)),
                        b"current-tracks/audio/id" => Event::Audio(*(p.data as *const i64)),
                        b"track-list" => Event::Tracks(tracks(&*(p.data as *const Node))),
                        _ => Event::Ended(flag()),
                    }
                }
                _ => Event::Other,
            })
        }
    }
}

impl Drop for Mpv {
    fn drop(&mut self) {
        unsafe { (self.destroy)(self.h) }
    }
}
