//! 심플재생기(Simple Player) — 영상과 두꺼운 재생바만 있는 재생기.
//!
//! 재생은 libmpv 가 하고, 창과 재생바는 윈도 창에 직접 그린다. 본 창 안에 영상 창과 재생바 창이 있고,
//! 둘 다 마우스를 받지 않게 해 두어 마우스와 글쇠는 모두 본 창으로 온다.
#![windows_subsystem = "windows"]

mod about;
mod assoc;
mod lang;
mod mpv;
mod pick;
mod settings;
mod update;

use lang::t;
use mpv::{Event, Mpv};
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use windows_sys::core::w;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::{Dwm::*, Gdi::*};
use windows_sys::Win32::System::LibraryLoader::*;
use windows_sys::Win32::System::Power::*;
use windows_sys::Win32::UI::Controls::WM_MOUSELEAVE;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const WM_MPV: u32 = WM_APP + 1;
/// 하루 한 번 하는 새 버전 확인이 끝났다.
const WM_NEWS: u32 = WM_APP + 2;
const KIT: update::App = update::App { text: include_str!("../release/app.txt"), key: include_str!("../release/key.pub"), version: env!("CARGO_PKG_VERSION") };
/// 소리 크기 글자를 지우고 크기를 적어 두는 때.
const T_SOUND: usize = 1;
/// 전체 화면에서 재생바와 커서를 숨기는 때.
const T_HIDE: usize = 2;
const NO_INDEX: [&str; 7] = ["ts", "m2ts", "mts", "tp", "mpg", "mpeg", "vob"];
const SUBTITLES: [&str; 6] = ["smi", "srt", "ass", "ssa", "sub", "vtt"];

const BACK: u32 = 0x212121;
const LINE: u32 = 0x3A3A3A;
const BLUE: u32 = 0xB0602A;
const TEXT: u32 = 0xF0F0F0;

/// 마우스로 끌고 있는 것.
#[derive(Clone, Copy, PartialEq)]
enum Drag { None, Seek(f64), Sound }

struct App {
    main: HWND, video: HWND, bar: HWND,
    mpv: Option<Mpv>,
    file: Option<String>, failed: bool,
    pos: f64, len: f64, paused: bool, ended: bool,
    /// `kept` 는 설정에 적힌 크기. 이 창에서 바꾸지 않았으면 다른 창이 적은 것을 덮지 않는다.
    volume: f64, kept: f64, muted: bool, kept_mute: bool, sound_note: bool,
    drag: Drag, asked: f64, busy: bool, hover: Option<i32>, mouse: LPARAM, cursor: (i32, i32),
    /// 전체 화면 / 그때 재생바가 보이는가.
    full: bool, shown: bool, before: WINDOWPLACEMENT,
    font: HFONT, icons: HFONT,
    /// 오늘 알아낸 새 버전. 제목 표시줄에 보인다.
    news: Option<update::Release>,
}

static mut APP: *mut App = null_mut();
fn app() -> &'static mut App { unsafe { &mut *APP } }

pub fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
/// 프로그램 이름.
pub fn name() -> &'static str { t("심플재생기", "Simple Player") }
fn px(n: i32) -> i32 { unsafe { n * GetDpiForWindow(app().main).max(96) as i32 / 96 } }
fn clock(t: f64) -> String {
    let t = t.max(0.) as i64;
    if t >= 3600 { format!("{}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60) } else { format!("{}:{:02}", t / 60, t % 60) }
}

// 재생바 — [열기 버튼 | 이동하는 부분 | 스피커, 소리 막대]
fn bar_h() -> i32 { px(29) }
fn open_w() -> i32 { px(40) }
fn speaker_w() -> i32 { px(34) }
fn slider_w() -> i32 { px(80) }
fn sound_w() -> i32 { speaker_w() + slider_w() + px(14) }

impl App {
    fn run(&self, words: &[&str]) { if let Some(m) = &self.mpv { m.run(words) } }
    fn client(&self) -> RECT { unsafe { let mut r = std::mem::zeroed(); GetClientRect(self.main, &mut r); r } }
    /// 이동하는 부분의 왼쪽 끝과 오른쪽 끝.
    fn track(&self) -> (i32, i32) { let l = open_w(); (l, (self.client().right - sound_w()).max(l + 1)) }
    fn time_at(&self, x: i32) -> f64 { let (l, r) = self.track(); ((x - l) as f64 / (r - l) as f64).clamp(0., 1.) * self.len }
    fn redraw(&self) { unsafe { InvalidateRect(self.bar, null(), 0); } }
    fn bar_visible(&self) -> bool { !self.full || self.shown }

    fn layout(&self) {
        let r = self.client();
        let h = bar_h();
        unsafe {
            MoveWindow(self.video, 0, 0, r.right, if self.full { r.bottom } else { (r.bottom - h).max(1) }, 1);
            SetWindowPos(self.bar, HWND_TOP, 0, r.bottom - h, r.right, h, SWP_NOACTIVATE | if self.bar_visible() { SWP_SHOWWINDOW } else { SWP_HIDEWINDOW });
        }
        self.redraw();
    }

    /// 전체 화면에서 재생바와 커서를 잠깐 보인다.
    fn wake(&mut self) {
        if !self.full { return }
        unsafe { SetTimer(self.main, T_HIDE, 2000, None); }
        if !self.shown {
            self.shown = true;
            self.layout();
            unsafe { SetCursor(LoadCursorW(null_mut(), IDC_ARROW)); }
        }
    }

    fn fullscreen(&mut self) {
        unsafe {
            let style = GetWindowLongPtrW(self.main, GWL_STYLE);
            self.full = !self.full;
            self.shown = false;
            let mut p = std::mem::zeroed();
            GetCursorPos(&mut p);
            self.cursor = (p.x, p.y);
            if self.full {
                self.before.length = size_of::<WINDOWPLACEMENT>() as u32;
                GetWindowPlacement(self.main, &mut self.before);
                let mut m: MONITORINFO = std::mem::zeroed();
                m.cbSize = size_of::<MONITORINFO>() as u32;
                GetMonitorInfoW(MonitorFromWindow(self.main, MONITOR_DEFAULTTONEAREST), &mut m);
                SetWindowLongPtrW(self.main, GWL_STYLE, style & !(WS_OVERLAPPEDWINDOW as isize));
                let r = m.rcMonitor;
                SetWindowPos(self.main, null_mut(), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_FRAMECHANGED | SWP_NOZORDER);
                self.wake();
            } else {
                KillTimer(self.main, T_HIDE);
                SetWindowLongPtrW(self.main, GWL_STYLE, style | WS_OVERLAPPEDWINDOW as isize);
                SetWindowPlacement(self.main, &self.before);
                SetWindowPos(self.main, null_mut(), 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOZORDER | SWP_NOMOVE | SWP_NOSIZE);
            }
        }
        self.layout();
    }

    /// 재생하는 동안에는 화면이 꺼지지 않게 한다.
    fn keep_awake(&self) {
        let playing = self.len > 0. && !self.paused && !self.ended && !self.failed;
        unsafe { SetThreadExecutionState(if playing { ES_CONTINUOUS | ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED } else { ES_CONTINUOUS }); }
    }

    fn load(&mut self, f: &str) {
        let name = f.rsplit(['\\', '/']).next().unwrap_or(f);
        let ext = name.rsplit_once('.').map(|e| e.1.to_lowercase()).unwrap_or_default();
        if self.file.is_some() && SUBTITLES.contains(&ext.as_str()) {
            return self.run(&["sub-add", f, "select"]);
        }
        if let Some(d) = std::path::absolute(f).ok().as_deref().and_then(|p| p.parent()) {
            settings::change(|s| s.folder = d.to_string_lossy().into_owned());
        }
        self.file = Some(f.to_string());
        (self.drag, self.pos, self.len, self.busy, self.failed) = (Drag::None, 0., 0., false, false);
        self.run(&["set", "pause", "no"]);
        // 찾아보기 표가 없는 형식은 누른 곳보다 뒤로 가므로, 더 앞에서부터 읽어 찾게 한다.
        self.run(&["set", "hr-seek-demuxer-offset", if NO_INDEX.contains(&ext.as_str()) { "3" } else { "0" }]);
        self.run(&["loadfile", f]);
        self.title();
        self.redraw();
    }

    /// 새 버전은 영상을 가리지 않게 제목 표시줄로만 알린다.
    fn title(&self) {
        let name = self.file.as_deref().map_or(crate::name(), |f| f.rsplit(['\\', '/']).next().unwrap_or(f));
        let s = match &self.news { Some(r) => tf!("{name} — 새 버전 {} 있음(오른쪽 클릭 → 정보)", "{name} — version {} available (right-click → About)", r.version), None => name.to_string() };
        unsafe { SetWindowTextW(self.main, wide(&s).as_ptr()); }
    }

    fn dropped(&mut self, d: HDROP) {
        unsafe {
            let n = DragQueryFileW(d, 0, null_mut(), 0) as usize;
            let mut p = vec![0u16; n + 1];
            DragQueryFileW(d, 0, p.as_mut_ptr(), n as u32 + 1);
            DragFinish(d);
            if n == 0 { return }
            SetForegroundWindow(self.main);
            self.load(&String::from_utf16_lossy(&p[..n]));
        }
    }

    /// 끄는 동안은 앞의 이동이 끝난 뒤에만 다음 것을 보낸다. 밀린 이동이 쌓이면 손을 따라오지 못한다.
    fn follow(&mut self) {
        let Drag::Seek(t) = self.drag else { return };
        if self.busy || (t - self.asked).abs() < 0.2 { return }
        (self.asked, self.busy) = (t, true);
        self.run(&["seek", &format!("{t:.3}"), "absolute+keyframes"]);
    }

    fn step(&mut self, by: &str) {
        self.wake();
        self.run(&["seek", by, "relative"]);
    }

    fn play_pause(&mut self) {
        self.wake();
        if self.ended { self.run(&["seek", "0", "absolute"]) } else { self.run(&["cycle", "pause"]) }
    }

    /// 글쇠·바퀴로 바꾼 크기는 잠깐 글자로 보여 준다.
    fn louder(&mut self, by: i32) {
        self.wake();
        if by > 0 { self.set_mute(false); }
        self.set_volume(self.volume + by as f64);
        self.sound_note = true;
        unsafe { SetTimer(self.main, T_SOUND, 1200, None); }
        self.redraw();
    }

    /// 엔진의 답을 기다리지 않고 바로 적어 둔다. 바꾸자마자 닫아도 마지막 크기가 남는다.
    fn set_volume(&mut self, v: f64) {
        self.volume = v.clamp(0., 100.).round();
        self.run(&["set", "volume", &format!("{:.0}", self.volume)]);
    }

    fn set_mute(&mut self, on: bool) {
        self.muted = on;
        self.run(&["set", "mute", if on { "yes" } else { "no" }]);
    }

    /// 창이 여럿일 때 서로의 것을 덮지 않도록 이 창에서 바꾼 것만 적는다.
    fn keep_volume(&mut self) {
        if self.muted != self.kept_mute {
            self.kept_mute = self.muted;
            settings::change(|s| s.muted = self.muted);
        }
        if self.volume != self.kept {
            self.kept = self.volume;
            settings::change(|s| s.volume = self.volume);
        }
    }

    fn sound_at(&mut self, x: i32) {
        let v = (x - self.track().1 - speaker_w()) as f64 / slider_w() as f64 * 100.;
        self.set_mute(false);
        self.set_volume(v);
        self.redraw();
    }

    fn events(&mut self) {
        while let Some(e) = self.mpv.as_ref().and_then(|m| m.next()) {
            match e {
                Event::Position(t) => {
                    // 글자도 눈금도 그대로면 다시 그리지 않는다.
                    let moved = (self.pos - t).abs() / self.len.max(1.) * self.client().right as f64 >= 1.;
                    let changed = moved || self.pos as i64 != t as i64;
                    self.pos = t;
                    if changed { self.redraw() }
                    continue;
                }
                Event::Length(t) => self.len = t,
                Event::Volume(v) => self.volume = v,
                Event::Paused(b) => self.paused = b,
                Event::Muted(b) => self.muted = b,
                Event::Ended(b) => self.ended = b,
                Event::Failed => self.failed = true,
                Event::Moved => { self.busy = false; self.follow(); continue }
                Event::Other => continue,
            }
            self.keep_awake();
            self.redraw();
        }
    }

    fn fonts(&mut self) {
        unsafe {
            for f in [self.font, self.icons] { if !f.is_null() { DeleteObject(f); } }
            let make = |size: i32, quality: u32, name| CreateFontW(-px(size), 0, 0, 0, 400, 0, 0, 0, DEFAULT_CHARSET as u32, 0, 0, quality, 0, name);
            self.font = make(13, CLEARTYPE_QUALITY as u32, if lang::english() { w!("Segoe UI") } else { w!("맑은 고딕") });
            self.icons = make(16, ANTIALIASED_QUALITY as u32, w!("Segoe MDL2 Assets"));
        }
    }

    unsafe fn paint(&self) {
        let mut ps = std::mem::zeroed();
        let dc = BeginPaint(self.bar, &mut ps);
        let (all, h) = (self.client().right, bar_h());
        let (l, r) = self.track();
        let mem = CreateCompatibleDC(dc);
        let bmp = CreateCompatibleBitmap(dc, all, h);
        let old = SelectObject(mem, bmp);
        let fill = |l, t, r, b, c| { SetDCBrushColor(mem, c); FillRect(mem, &RECT { left: l, top: t, right: r, bottom: b }, GetStockObject(DC_BRUSH)); };
        let text = |s: &str, l, r, how| { let mut a = RECT { left: l, top: 0, right: r, bottom: h }; DrawTextW(mem, wide(s).as_ptr(), -1, &mut a, DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | how); };
        let mid = h / 2;
        SetBkMode(mem, TRANSPARENT as i32);
        SetTextColor(mem, TEXT);
        fill(0, 0, all, h, BACK);

        // 이동하는 부분
        let now = if let Drag::Seek(t) = self.drag { t } else { self.pos };
        let x = if self.len > 0. { l + ((now / self.len).clamp(0., 1.) * (r - l) as f64) as i32 } else { l };
        fill(l, 0, x, h, BLUE);
        if let Some(v) = self.hover { fill(v, 0, v + px(1), h, 0xAAAAAA); }
        if self.len > 0. { fill(x - px(2), 0, x + px(2), h, 0xFFFFFF); }
        SelectObject(mem, self.font);
        if self.file.is_some() && !self.failed {
            text(&format!("{}{}", if self.paused { t("멈춤  ", "Paused  ") } else { "" }, clock(now)), l + px(12), r, DT_LEFT);
            text(&clock(self.len), l, r - px(14), DT_RIGHT);
        }
        let note = match () {
            _ if self.sound_note => tf!("소리 {:.0}", "Volume {:.0}", self.volume),
            _ if self.failed => t("열 수 없는 파일입니다", "Cannot open this file").into(),
            _ if self.file.is_none() => t("영상을 끌어다 놓거나 왼쪽 버튼으로 여세요", "Drop a video here or click the folder").into(),
            _ => String::new(),
        };
        text(&note, l, r, DT_CENTER);
        if let Some(v) = self.hover { text(&clock(self.time_at(v)), (v + px(6)).min(r - px(130)), r, DT_LEFT); }

        // 열기 버튼 — 윈도 글꼴의 폴더는 책처럼 보여서 직접 그린다.
        fill(0, 0, l, h, BACK);
        fill(l - px(1), 0, l, h, LINE);
        let (fx, fy) = ((l - px(17)) / 2, mid - px(7));
        fill(fx, fy, fx + px(7), fy + px(3), TEXT);
        fill(fx, fy + px(2), fx + px(17), fy + px(14), TEXT);
        fill(fx + px(1), fy + px(4), fx + px(16), fy + px(5), BACK);

        // 소리
        fill(r, 0, all, h, BACK);
        fill(r, 0, r + px(1), h, LINE);
        let s = r + speaker_w();
        let on = if self.muted { 0 } else { (self.volume / 100. * slider_w() as f64) as i32 };
        fill(s, mid - px(2), s + slider_w(), mid + px(2), 0x5A5A5A);
        fill(s, mid - px(2), s + on, mid + px(2), BLUE);
        fill(s + on - px(2), mid - px(7), s + on + px(2), mid + px(7), 0xFFFFFF);
        SelectObject(mem, self.icons);
        let face = match self.volume { _ if self.muted => "\u{E74F}", v if v < 1. => "\u{E992}", v if v < 34. => "\u{E993}", v if v < 67. => "\u{E994}", _ => "\u{E995}" };
        text(face, r, s, DT_CENTER);

        BitBlt(dc, 0, 0, all, h, mem, 0, 0, SRCCOPY);
        SelectObject(mem, old);
        DeleteObject(bmp);
        DeleteDC(mem);
        EndPaint(self.bar, &ps);
    }
}

/// 열기 창과 메뉴는 떠 있는 동안에도 본 창의 일이 돌아가므로, 끝난 뒤에 app() 을 새로 부른다.
fn open_dialog(hwnd: HWND) {
    if let Some(f) = pick::pick(hwnd) { app().load(&f); }
}

unsafe fn menu(hwnd: HWND) {
    let m = CreatePopupMenu();
    let on = assoc::registered();
    let about = match settings::load().update.waiting(&KIT) { Some(v) => tf!("정보 — 새 버전 {v} 있음…", "About — version {v} available…"), None => t("정보…", "About…").into() };
    let add = |id, s: &str| { AppendMenuW(m, MF_STRING, id, wide(s).as_ptr()); };
    add(1, t("파일 열기…", "Open file…"));
    add(2, if app().full { t("전체 화면 끝내기\tEsc", "Exit full screen\tEsc") } else { t("전체 화면\tEnter", "Full screen\tEnter") });
    AppendMenuW(m, MF_SEPARATOR, 0, null());
    add(3, if on { t("영상 파일 연결 해제", "Stop opening video files with this") } else { t("영상 파일에 연결하기…", "Open video files with this…") });
    AppendMenuW(m, MF_SEPARATOR, 0, null());
    add(8, lang::other().0);
    add(9, &about);
    let mut p = std::mem::zeroed();
    GetCursorPos(&mut p);
    let n = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, p.x, p.y, 0, hwnd, null());
    DestroyMenu(m);
    let say = |s: &str| { MessageBoxW(hwnd, wide(s).as_ptr(), wide(name()).as_ptr(), MB_OK); };
    match n {
        1 => open_dialog(hwnd),
        2 => app().fullscreen(),
        3 if on => { assoc::unregister(); say(t("연결을 해제했습니다.", "Simple Player is no longer listed for video files.")) }
        3 if assoc::register() => {
            say(t("등록했습니다.\n\n곧 열리는 윈도 설정에서 심플재생기로 열 파일 형식(.mp4, .mkv 등)을 골라 주세요.", "Done.\n\nWindows Settings will open next. Choose the file types (.mp4, .mkv and so on) to open with Simple Player."));
            ShellExecuteW(hwnd, null(), w!("ms-settings:defaultapps?registeredAppUser=SimplePlayer"), null(), null(), SW_SHOWNORMAL);
        }
        3 => say(t("등록하지 못했습니다.", "Could not register Simple Player for video files.")),
        8 => switch_language(),
        9 => about_box(hwnd),
        _ => {}
    }
}

/// 한국어와 영어를 바꾸고 적어 둔다. 영상 파일에 연결해 두었으면 윈도에 적은 이름도 새 언어로 고친다.
fn switch_language() {
    let to = lang::other().1;
    lang::set(to);
    settings::change(|s| s.lang = to.into());
    let a = app();
    a.fonts();
    a.title();
    a.redraw();
    if assoc::registered() { assoc::register(); }
}

unsafe fn about_box(hwnd: HWND) {
    let r = about::show(hwnd, about::About {
        app: KIT,
        what: t("영상과 두꺼운 재생바만 있는 재생기.", "A video player with just the video and a thick seek bar."),
        license: include_str!("../LICENSE"),
        parts: t(
            "함께 든 부품\n\nlibmpv 0.42.0 — mpv\nhttps://mpv.io\nLGPL 3 이상. FFmpeg 등이 들어 있습니다. 고치지 않고 따로 된 파일(libmpv-2.dll)로 함께 넣었습니다. 전문과 소스 주소는 같은 폴더의 libmpv-LICENSE.txt에 있습니다.\n\nwindows-sys — Microsoft\nMIT 또는 Apache 2.0",
            "Included components\n\nlibmpv 0.42.0 — mpv\nhttps://mpv.io\nLGPL 3 or later. Contains FFmpeg and other libraries. Included unmodified as a separate file (libmpv-2.dll). The license texts and source addresses are in libmpv-LICENSE.txt in the same folder.\n\nwindows-sys — Microsoft\nMIT or Apache 2.0",
        ),
        saved: settings::load().update,
        found: app().news.clone(),
    });
    settings::change(|s| s.update = r.saved);
    let a = app();
    a.news = r.found;
    a.title();
    if r.replaced {
        // 보던 영상은 새 프로그램이 다시 연다.
        let file = a.file.clone().map(|f| std::path::absolute(&f).map(|p| p.to_string_lossy().into_owned()).unwrap_or(f));
        match update::restart(&file.iter().map(|s| s.as_str()).collect::<Vec<_>>()) {
            Ok(()) => { PostMessageW(hwnd, WM_CLOSE, 0, 0); }
            Err(_) => { MessageBoxW(hwnd, wide(t("새 버전으로 바꿨습니다. 프로그램을 닫았다가 다시 열어 주세요.", "Updated to the new version. Please close the program and open it again.")).as_ptr(), wide(name()).as_ptr(), MB_OK); }
        }
    }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if APP.is_null() || app().main.is_null() { return DefWindowProcW(hwnd, msg, wp, lp) }
    let a = app();
    let (x, y) = ((lp & 0xFFFF) as i16 as i32, (lp >> 16) as i16 as i32);
    let (left, right) = a.track();
    let on_bar = a.bar_visible() && y >= a.client().bottom - bar_h();
    let on_track = on_bar && a.len > 0. && x >= left && x < right;
    match msg {
        WM_MPV => a.events(),
        WM_NEWS => if let Some(r) = about::daily_found() { settings::change(|s| s.update.learn(&r)); a.news = r; a.title() },
        WM_ERASEBKGND => return 1,
        WM_SIZE if wp as u32 != SIZE_MINIMIZED => a.layout(),
        WM_GETMINMAXINFO => { let m = &mut *(lp as *mut MINMAXINFO); (m.ptMinTrackSize.x, m.ptMinTrackSize.y) = (px(420), px(240)); }
        WM_DPICHANGED => {
            a.fonts();
            let r = &*(lp as *const RECT);
            SetWindowPos(hwnd, null_mut(), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
            a.layout();
        }
        WM_DROPFILES => a.dropped(wp as HDROP),
        WM_TIMER if wp == T_SOUND => { KillTimer(hwnd, T_SOUND); a.sound_note = false; a.keep_volume(); a.redraw() }
        WM_TIMER if wp == T_HIDE => if a.drag == Drag::None && ((a.mouse >> 16) as i16 as i32) < a.client().bottom - bar_h() { KillTimer(hwnd, T_HIDE); a.shown = false; a.layout(); SetCursor(null_mut()); },
        WM_SETCURSOR if a.full && !a.shown && (lp & 0xFFFF) as u32 == HTCLIENT => { SetCursor(null_mut()); return 1 }

        // 두 번 누른 것의 둘째 누름도 재생바에서는 그냥 누름이다.
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK if on_track => { SetCapture(hwnd); a.drag = Drag::Seek(a.time_at(x)); (a.asked, a.busy) = (-1., false); a.follow(); a.redraw() }
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK if on_bar && x >= right => {
            if x < right + speaker_w() { a.set_mute(!a.muted); a.keep_volume(); a.redraw() } else { SetCapture(hwnd); a.drag = Drag::Sound; a.sound_at(x) }
        }
        WM_LBUTTONDBLCLK if !on_bar => a.fullscreen(),
        WM_MOUSEMOVE => {
            // 재생바를 숨기거나 보일 때 윈도는 가만히 있는 커서의 위치를 다시 보낸다. 그것은 움직임이 아니다.
            let mut p = std::mem::zeroed();
            GetCursorPos(&mut p);
            let still = (p.x, p.y) == a.cursor;
            a.cursor = (p.x, p.y);
            ScreenToClient(hwnd, &mut p);
            if a.mouse == lp || still && (p.x, p.y) == (x, y) { return 0 }
            a.mouse = lp;
            a.wake();
            a.hover = if on_track || matches!(a.drag, Drag::Seek(_)) { Some(x.clamp(left, right)) } else { None };
            match a.drag { Drag::Seek(_) => { a.drag = Drag::Seek(a.time_at(x)); a.follow() } Drag::Sound => a.sound_at(x), Drag::None => {} }
            let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0 };
            TrackMouseEvent(&mut t);
            a.redraw()
        }
        WM_MOUSELEAVE => { a.hover = None; a.mouse = -1; a.redraw() }
        WM_LBUTTONUP => match a.drag {
            Drag::Seek(_) => {
                let t = a.time_at(x);
                (a.drag, a.pos) = (Drag::None, t);
                ReleaseCapture();
                a.run(&["seek", &format!("{t:.3}"), "absolute+exact"]);
                a.redraw()
            }
            Drag::Sound => { a.drag = Drag::None; ReleaseCapture(); SetTimer(hwnd, T_SOUND, 300, None); }
            Drag::None => if on_bar && x < open_w() { open_dialog(hwnd) },
        },
        // 끄는 도중 다른 창이 마우스를 가져가면 끌기를 그만둔다.
        WM_CAPTURECHANGED => if lp as HWND != hwnd { a.drag = Drag::None; a.redraw() },
        WM_RBUTTONUP => menu(hwnd),
        WM_MOUSEWHEEL => a.louder(if (wp >> 16) as i16 > 0 { 5 } else { -5 }),
        WM_KEYDOWN => match wp as u16 {
            VK_SPACE => a.play_pause(),
            VK_LEFT => a.step("-5"),
            VK_RIGHT => a.step("5"),
            VK_UP => a.louder(5),
            VK_DOWN => a.louder(-5),
            VK_RETURN => a.fullscreen(),
            VK_ESCAPE => if a.full { a.fullscreen() } else { PostMessageW(hwnd, WM_CLOSE, 0, 0); },
            _ => {}
        },
        WM_CLOSE => { ShowWindow(hwnd, SW_HIDE); a.keep_volume(); a.mpv = None; DestroyWindow(hwnd); }
        WM_DESTROY => PostQuitMessage(0),
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    0
}

unsafe extern "system" fn bar_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT if !app().bar.is_null() => { app().paint(); 0 }
        WM_ERASEBKGND => 1,
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

unsafe extern "C" fn wake_main(w: *mut c_void) { PostMessageW(w as HWND, WM_MPV, 0, 0); }

/// 오른쪽 클릭 메뉴를 어두운 색으로. 윈도가 이름을 밝히지 않은 기능이라 없으면 그냥 둔다.
unsafe fn dark_menus() {
    let ux = LoadLibraryExW(w!("uxtheme.dll"), null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
    if ux.is_null() { return }
    if let Some(f) = GetProcAddress(ux, 135 as _) {
        let mode: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(f);
        mode(2);
    }
}

fn main() {
    let mut args: Vec<_> = std::env::args_os().skip(1).collect();
    update::after(&mut args);
    lang::set(&settings::load().lang);
    // 창 없이 연결만 등록·해제한다.
    match args.first().and_then(|s| s.to_str()) {
        Some("--register") => std::process::exit(!assoc::register() as i32),
        Some("--unregister") => { assoc::unregister(); return }
        _ => {}
    }
    unsafe {
        dark_menus();
        let inst = GetModuleHandleW(null());
        let mut c: WNDCLASSW = std::mem::zeroed();
        c.hInstance = inst;
        c.style = CS_DBLCLKS;
        c.lpfnWndProc = Some(proc);
        c.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        c.hIcon = LoadIconW(inst, 1 as _);
        c.lpszClassName = w!("SimplePlayer");
        RegisterClassW(&c);
        c.style = 0;
        c.lpfnWndProc = Some(bar_proc);
        c.lpszClassName = w!("SimplePlayerBar");
        RegisterClassW(&c);
        c.lpfnWndProc = Some(DefWindowProcW);
        c.hbrBackground = GetStockObject(BLACK_BRUSH);
        c.lpszClassName = w!("SimplePlayerVideo");
        RegisterClassW(&c);

        let saved = settings::load();
        let file = args.first().map(|s| s.to_string_lossy().into_owned());
        APP = Box::into_raw(Box::new(App {
            main: null_mut(), video: null_mut(), bar: null_mut(), mpv: None, file: None, failed: false,
            pos: 0., len: 0., paused: false, ended: false, volume: saved.volume, kept: saved.volume, muted: saved.muted, kept_mute: saved.muted, sound_note: false,
            drag: Drag::None, asked: -1., busy: false, hover: None, mouse: -1, cursor: (0, 0),
            full: false, shown: false, before: std::mem::zeroed(), font: null_mut(), icons: null_mut(), news: None,
        }));
        let a = app();
        let main = CreateWindowExW(0, w!("SimplePlayer"), wide(name()).as_ptr(), WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN, CW_USEDEFAULT, CW_USEDEFAULT, 800, 500, null_mut(), null_mut(), inst, null());
        let dark = 1i32;
        DwmSetWindowAttribute(main, DWMWA_USE_IMMERSIVE_DARK_MODE as u32, &dark as *const _ as _, 4);
        a.main = main;
        let child = |class| CreateWindowExW(0, class, null(), WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS | WS_DISABLED, 0, 0, 1, 1, main, null_mut(), inst, null());
        a.video = child(w!("SimplePlayerVideo"));
        a.bar = child(w!("SimplePlayerBar"));
        a.fonts();
        first_size(main);
        DragAcceptFiles(main, 1);
        a.layout();
        ShowWindow(main, SW_SHOWNORMAL);
        UpdateWindow(a.bar);
        match Mpv::open(a.video, main, wake_main, a.volume, a.muted) {
            Ok(m) => a.mpv = Some(m),
            Err(e) => { MessageBoxW(main, wide(e).as_ptr(), wide(name()).as_ptr(), MB_OK | MB_ICONERROR); return }
        }
        if let Some(f) = file { a.load(&f) }
        KIT.clean();
        if settings::load().update.due(settings::test()) { about::daily(KIT, main, WM_NEWS) }
        let mut m = std::mem::zeroed();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 { TranslateMessage(&m); DispatchMessageW(&m); }
    }
}

/// 처음 크기 — 영상 부분 960×540(배율 적용), 화면보다 크면 화면에 맞춘다.
unsafe fn first_size(main: HWND) {
    let mut r = RECT { left: 0, top: 0, right: px(960), bottom: px(540) + bar_h() };
    AdjustWindowRectExForDpi(&mut r, WS_OVERLAPPEDWINDOW, 0, 0, GetDpiForWindow(main));
    let (mut w, mut h) = (r.right - r.left, r.bottom - r.top);
    // 시험용 — 「1440x800」
    if let Some((a, b)) = std::env::var("SIMPLEPLAYER_SIZE").ok().as_deref().and_then(|s| s.split_once('x')) {
        if let (Ok(a), Ok(b)) = (a.parse(), b.parse()) { (w, h) = (a, b) }
    }
    let mut m: MONITORINFO = std::mem::zeroed();
    m.cbSize = size_of::<MONITORINFO>() as u32;
    GetMonitorInfoW(MonitorFromWindow(main, MONITOR_DEFAULTTONEAREST), &mut m);
    let (work, mut now) = (m.rcWork, std::mem::zeroed::<RECT>());
    GetWindowRect(main, &mut now);
    (w, h) = (w.min(work.right - work.left), h.min(work.bottom - work.top));
    let (x, y) = (now.left.min(work.right - w).max(work.left), now.top.min(work.bottom - h).max(work.top));
    SetWindowPos(main, null_mut(), x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
}
