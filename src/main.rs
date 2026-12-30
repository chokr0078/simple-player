//! 심플재생기(Simple Player) — 영상과 두꺼운 재생바만 있는 재생기.
//!
//! 재생은 libmpv 가 하고, 창과 재생바는 윈도 창에 직접 그린다. 본 창 안에 영상 창과 재생바 창이 있고,
//! 둘 다 마우스를 받지 않게 해 두어 마우스와 글쇠는 모두 본 창으로 온다.
#![windows_subsystem = "windows"]

mod about;
mod assoc;
mod lang;
mod mpv;
mod next;
mod pick;
mod scene;
mod settings;
mod update;

use lang::t;
use mpv::{Event, Mpv, Track};
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use windows_sys::core::w;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::{Dwm::*, Gdi::*};
use windows_sys::Win32::System::LibraryLoader::*;
use windows_sys::Win32::System::Power::*;
use windows_sys::Win32::UI::Controls::WM_MOUSELEAVE;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::{Ime::ImmAssociateContext, KeyboardAndMouse::*};
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const WM_MPV: u32 = WM_APP + 1;
/// 하루 한 번 하는 새 버전 확인이 끝났다.
const WM_NEWS: u32 = WM_APP + 2;
const KIT: update::App = update::App { text: include_str!("../release/app.txt"), key: include_str!("../release/key.pub"), version: env!("CARGO_PKG_VERSION") };
/// 잠깐 나온 안내를 지우고 소리 크기를 적어 두는 때.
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

/// 재생바 가운데에 잠깐 나오는 안내.
#[derive(Clone, Copy, PartialEq)]
enum Note { None, Sound, Subtitle, Speed, Delay, Voice, Saved(bool) }

/// 메뉴에서 고르는 재생 속도.
const SPEEDS: [f64; 6] = [0.5, 0.8, 1., 1.2, 1.5, 2.];

struct App {
    main: HWND, video: HWND, bar: HWND,
    mpv: Option<Mpv>,
    file: Option<String>, failed: bool,
    pos: f64, len: f64, paused: bool, ended: bool,
    /// `kept` 는 설정에 적힌 크기. 이 창에서 바꾸지 않았으면 다른 창이 적은 것을 덮지 않는다.
    volume: f64, kept: f64, muted: bool, kept_mute: bool, note: Note,
    /// 고른 자막의 번호(없으면 0) / 고를 수 있는 자막 / 자막을 켜 두었는가 / 자막을 늦춘 시간(빠르게 했으면 음수, 0.5초 단위).
    sub: i64, subs: Vec<Track>, sub_on: bool, delay: f64,
    /// 고른 음성의 번호 / 고를 수 있는 음성.
    voice: i64, voices: Vec<Track>,
    /// 직접 고른 음성과 자막. 다음 영상으로 넘어갈 때 같은 것이 있으면 다시 고른다.
    want_voice: Option<Track>, want_sub: Option<Track>,
    /// 재생 속도. 다음 영상에서도 그대로고, 프로그램을 다시 켜면 1 이다.
    speed: f64,
    /// 연속 재생을 켜 두었는가 / 폴더째 놓아 그 안의 영상을 차례로 보는가 / 다음 영상과 이전 영상이 있는가 / 뒤로 가는 중인가.
    series: bool, whole: bool, more: bool, prior: bool, back: bool,
    /// 바퀴 신호를 모은 것. 한 단계(120)를 잘게 나누어 보내는 장치가 있다.
    wheel: i32,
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

// 재생바 — [열기 버튼 | 다음 버튼(다음 영상이 있을 때만) | 이동하는 부분 | 자막 버튼(자막이 있을 때만) | 스피커, 소리 막대]
fn bar_h() -> i32 { px(29) }
fn open_w() -> i32 { px(40) }
fn next_w() -> i32 { px(34) }
fn sub_w() -> i32 { px(42) }
fn speaker_w() -> i32 { px(34) }
fn slider_w() -> i32 { px(80) }
fn sound_w() -> i32 { speaker_w() + slider_w() + px(14) }

impl App {
    fn run(&self, words: &[&str]) { if let Some(m) = &self.mpv { m.run(words) } }
    fn client(&self) -> RECT { unsafe { let mut r = std::mem::zeroed(); GetClientRect(self.main, &mut r); r } }
    /// 이동하는 부분의 왼쪽 끝과 오른쪽 끝.
    fn track(&self) -> (i32, i32) { let l = open_w() + if self.more { next_w() } else { 0 }; (l, (self.sound_left() - if self.sub > 0 { sub_w() } else { 0 }).max(l + 1)) }
    /// 스피커의 왼쪽 끝.
    fn sound_left(&self) -> i32 { self.client().right - sound_w() }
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
        // 폴더면 안의 영상을 이름순으로 차례로 본다.
        if std::path::Path::new(f).is_dir() {
            if let Some(n) = next::first(f) { (self.whole, self.back) = (true, false); (self.want_voice, self.want_sub) = (None, None); self.open(&n) }
            return;
        }
        // 자막 파일은 보고 있는 영상에만 더한다.
        if SUBTITLES.contains(&ext.as_str()) {
            if self.file.is_none() || self.failed { return }
            self.set_subtitles(true);
            return self.run(&["sub-add", f, "select"]);
        }
        (self.whole, self.back) = (false, false);
        (self.want_voice, self.want_sub) = (None, None);
        self.open(f);
    }

    fn open(&mut self, f: &str) {
        let ext = f.rsplit_once('.').map(|e| e.1.to_lowercase()).unwrap_or_default();
        if let Some(d) = std::path::absolute(f).ok().as_deref().and_then(|p| p.parent()) {
            settings::change(|s| s.folder = d.to_string_lossy().into_owned());
        }
        self.file = Some(f.to_string());
        (self.drag, self.pos, self.len, self.busy, self.failed) = (Drag::None, 0., 0., false, false);
        self.delay = 0.;
        self.run(&["set", "pause", "no"]);
        // 찾아보기 표가 없는 형식은 누른 곳보다 뒤로 가므로, 더 앞에서부터 읽어 찾게 한다.
        self.run(&["set", "hr-seek-demuxer-offset", if NO_INDEX.contains(&ext.as_str()) { "3" } else { "0" }]);
        self.run(&["loadfile", f]);
        self.look_around();
        self.title();
        self.redraw();
    }

    /// 다음이나 이전 영상. 폴더째 놓았으면 이름순, 연속 재생을 켰으면 번호만 하나 다른 것.
    fn near(&self, back: bool) -> Option<String> {
        let f = self.file.as_deref()?;
        if self.whole { next::in_folder(f, back) } else if self.series { next::by_number(f, back) } else { None }
    }
    fn look_around(&mut self) { (self.more, self.prior) = (self.near(false).is_some(), self.near(true).is_some()); }

    /// 다음이나 이전 영상을 연다. 그사이 없어졌으면 버튼만 거둔다.
    fn go(&mut self, back: bool) {
        self.back = back;
        match self.near(back) { Some(f) => self.open(&f), None => { self.look_around(); self.redraw() } }
    }

    fn set_series(&mut self, on: bool) {
        self.series = on;
        settings::change(|s| s.series = on);
        self.look_around();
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
        self.say(Note::Sound);
    }

    fn say(&mut self, n: Note) {
        self.note = n;
        unsafe { SetTimer(self.main, T_SOUND, 1200, None); }
        self.redraw();
    }

    /// 음높이는 엔진이 그대로 지킨다.
    fn set_speed(&mut self, v: f64) {
        self.wake();
        self.speed = (v * 10.).round().clamp(5., 20.) / 10.;
        self.run(&["set", "speed", &format!("{:.1}", self.speed)]);
        self.say(Note::Speed);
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

    fn set_subtitles(&mut self, on: bool) {
        if on == self.sub_on { return }
        self.sub_on = on;
        self.run(&["set", "sub-visibility", if on { "yes" } else { "no" }]);
        settings::change(|s| s.subtitles = on);
        self.redraw();
    }

    /// 영상에 자막이 여럿이면 다음 것으로. 말이 없는 장면이면 바뀐 줄 모르므로 번호를 잠깐 보인다.
    fn next_subtitle(&mut self) {
        if self.subs.len() < 2 { return }
        self.wake();
        self.sub = self.sub % self.subs.len() as i64 + 1;
        self.want_sub = self.subs.iter().find(|t| t.id == self.sub).cloned();
        self.run(&["set", "sid", &self.sub.to_string()]);
        self.set_subtitles(true);
        self.say(Note::Subtitle);
    }

    /// 자막이 말보다 늦으면 빠르게, 빠르면 늦게.
    fn set_delay(&mut self, v: f64) {
        if self.sub == 0 { return }
        self.wake();
        self.delay = v;
        self.run(&["set", "sub-delay", &format!("{v:.1}")]);
        self.set_subtitles(true);
        self.say(Note::Delay);
    }

    fn set_voice(&mut self, id: i64) {
        self.wake();
        self.voice = id;
        self.want_voice = self.voices.iter().find(|t| t.id == id).cloned();
        self.run(&["set", "aid", &id.to_string()]);
        self.say(Note::Voice);
    }
    fn next_voice(&mut self) { if self.voices.len() > 1 { self.set_voice(self.voice % self.voices.len() as i64 + 1) } }

    /// 넘어온 영상에도 고른 것과 같은 음성·자막이 있으면 그것으로 바꾼다.
    fn keep_choice(&mut self, t: &mpv::Tracks) {
        for (want, all, key) in [(&self.want_voice, &t.audio, "aid"), (&self.want_sub, &t.sub, "sid")] {
            if let Some(w) = want.as_ref().filter(|w| all.contains(w)) { self.run(&["set", key, &w.id.to_string()]) }
        }
    }

    fn save_scene(&mut self) {
        let Some(f) = self.file.as_deref().filter(|_| self.len > 0. && !self.failed) else { return };
        match (scene::path(f, self.pos), &self.mpv) { (Some(p), Some(m)) => m.save(&p), _ => self.say(Note::Saved(false)) }
        self.wake();
    }

    fn wheel(&mut self, by: i32) {
        if self.wheel.signum() != by.signum() { self.wheel = 0; }
        self.wheel += by;
        let steps = self.wheel / 120;
        self.wheel %= 120;
        if steps != 0 { self.louder(steps * 5) }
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
        let v = (x - self.sound_left() - speaker_w()) as f64 / slider_w() as f64 * 100.;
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
                // 끝까지 끌어다 놓는 중이거나 멈춰 둔 것이면 넘어가지 않는다.
                Event::Ended(b) => { self.ended = b; if b && !self.paused && self.drag == Drag::None { self.go(false) } }
                Event::Subtitle(n) => self.sub = n,
                Event::Audio(n) => self.voice = n,
                Event::Tracks(t) => (self.voices, self.subs) = (t.audio, t.sub),
                Event::Loaded(t) => { self.keep_choice(&t); (self.voices, self.subs) = (t.audio, t.sub) }
                Event::Saved(ok) => { self.say(Note::Saved(ok)); continue }
                // 폴더를 차례로 볼 때 열 수 없는 파일은 건너뛴다.
                Event::Failed => { self.failed = true; if self.whole { self.go(self.back) } }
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
        let width = |s: &str| { let mut a: RECT = std::mem::zeroed(); DrawTextW(mem, wide(s).as_ptr(), -1, &mut a, DT_SINGLELINE | DT_NOPREFIX | DT_CALCRECT); a.right };
        let note = match () {
            _ if self.note == Note::Sound => tf!("소리 {:.0}", "Volume {:.0}", self.volume),
            _ if self.note == Note::Subtitle => tf!("자막 {}/{}", "Subtitles {}/{}", self.sub, self.subs.len()),
            _ if self.note == Note::Delay => delay_name(self.delay),
            _ if self.note == Note::Voice => tf!("음성 {}", "Audio {}", self.voices.iter().find(|t| t.id == self.voice).map(track_name).unwrap_or_default()),
            _ if self.note == Note::Saved(true) => t("사진 폴더에 저장했습니다", "Saved to the Pictures folder").into(),
            _ if self.note == Note::Saved(false) => t("저장하지 못했습니다", "Could not save").into(),
            _ if self.note == Note::Speed => tf!("{}배", "{}×", self.speed),
            _ if self.failed => t("열 수 없는 파일입니다", "Cannot open this file").into(),
            _ if self.file.is_none() => t("영상을 끌어다 놓거나 왼쪽 버튼으로 여세요", "Drop a video here or click the folder").into(),
            _ => String::new(),
        };
        let playing = self.file.is_some() && !self.failed;
        let left = if playing { format!("{}{}", if self.paused { t("멈춤  ", "Paused  ") } else { "" }, clock(now)) } else { String::new() };
        // 좁은 창에서 겹치면 잠깐 나온 안내만 보인다. 커서가 가리키는 시간은 지금 시간의 오른쪽에서 시작한다.
        let end = l + px(12) + width(&left) + px(8);
        let clear = note.is_empty() || end <= (l + r - width(&note)) / 2;
        let words = || {
            if playing && clear { text(&left, l + px(12), r, DT_LEFT); }
            if playing { text(&clock(self.len), l, r - px(14), DT_RIGHT); }
            text(&note, l, r, DT_CENTER);
            if let (Some(v), true) = (self.hover, note.is_empty()) { text(&clock(self.time_at(v)), (v + px(6)).min(r - px(130)).max(end), r, DT_LEFT); }
        };
        words();
        // 흰 손잡이와 겹치는 부분은 어두운 글자로 다시 쓴다.
        if self.len > 0. {
            IntersectClipRect(mem, x - px(2), 0, x + px(2), h);
            SetTextColor(mem, BACK);
            words();
            SetTextColor(mem, TEXT);
            SelectClipRgn(mem, null_mut());
        }

        // 다음 버튼
        if self.more {
            fill(open_w(), 0, l, h, BACK);
            fill(l - px(1), 0, l, h, LINE);
            SelectObject(mem, self.icons);
            text("\u{E893}", open_w(), l, DT_CENTER);
            SelectObject(mem, self.font);
        }

        // 열기 버튼 — 윈도 글꼴의 폴더는 책처럼 보여서 직접 그린다.
        let l = open_w();
        fill(0, 0, l, h, BACK);
        fill(l - px(1), 0, l, h, LINE);
        let (fx, fy) = ((l - px(17)) / 2, mid - px(7));
        fill(fx, fy, fx + px(7), fy + px(3), TEXT);
        fill(fx, fy + px(2), fx + px(17), fy + px(14), TEXT);
        fill(fx + px(1), fy + px(4), fx + px(16), fy + px(5), BACK);

        // 자막 — 끄면 흐리게 하고 줄을 긋는다.
        fill(r, 0, all, h, BACK);
        if self.sub > 0 {
            fill(r, 0, r + px(1), h, LINE);
            if !self.sub_on { SetTextColor(mem, 0x8A8A8A); }
            let s = t("자막", "CC");
            text(s, r, r + sub_w(), DT_CENTER);
            let w = width(s);
            let l = r + (sub_w() - w) / 2;
            if !self.sub_on { fill(l - px(3), mid, l + w + px(3), mid + px(1), TEXT); }
            SetTextColor(mem, TEXT);
        }

        // 소리
        let r = self.sound_left();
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

fn delay_name(v: f64) -> String {
    match v { _ if v < 0. => tf!("자막 {:.1}초 빠르게", "Subtitles {:.1} s earlier", -v), _ if v > 0. => tf!("자막 {:.1}초 늦게", "Subtitles {:.1} s later", v), _ => t("자막 원래대로", "Subtitles as in the file").into() }
}

/// 「2. 한국어 — 더빙」. 언어도 제목도 적혀 있지 않으면 번호만.
fn track_name(k: &Track) -> String {
    let code = k.lang.split(['-', '_']).next().unwrap_or("").to_lowercase();
    let lang = match code.as_str() {
        "ko" | "kor" => t("한국어", "Korean"), "en" | "eng" => t("영어", "English"), "ja" | "jpn" => t("일본어", "Japanese"),
        "zh" | "zho" | "chi" => t("중국어", "Chinese"), "fr" | "fra" | "fre" => t("프랑스어", "French"), "de" | "deu" | "ger" => t("독일어", "German"),
        "es" | "spa" => t("스페인어", "Spanish"), "ru" | "rus" => t("러시아어", "Russian"), "it" | "ita" => t("이탈리아어", "Italian"),
        "und" => "", _ => &k.lang,
    };
    let title: String = k.title.chars().take(40).collect();
    let what = [lang, title.trim()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" — ");
    if what.is_empty() { k.id.to_string() } else { format!("{}. {what}", k.id) }
}

fn ctrl() -> bool { unsafe { GetKeyState(VK_CONTROL as i32) < 0 } }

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
    if app().more { add(10, t("다음 영상\tPgDn", "Next video\tPgDn")); }
    if app().prior { add(11, t("이전 영상\tPgUp", "Previous video\tPgUp")); }
    let speed = CreatePopupMenu();
    let put = |id, s: &str| { AppendMenuW(speed, MF_STRING, id, wide(s).as_ptr()); };
    put(12, t("빠르게\t]", "Faster\t]"));
    put(13, t("느리게\t[", "Slower\t["));
    AppendMenuW(speed, MF_SEPARATOR, 0, null());
    for (i, v) in SPEEDS.iter().enumerate() {
        put(20 + i, &if *v == 1. { t("보통 속도\tBackspace", "Normal\tBackspace").into() } else { tf!("{}배", "{}×", v) });
        if app().speed == *v { CheckMenuRadioItem(speed, 20 + i as u32, 20 + i as u32, 20 + i as u32, MF_BYCOMMAND); }
    }
    AppendMenuW(m, MF_POPUP, speed as usize, wide(t("재생 속도", "Playback speed")).as_ptr());
    if app().len > 0. && !app().failed { add(14, t("장면 저장\tS", "Save this frame\tS")); }
    if app().sub > 0 { add(4, if app().sub_on { t("자막 끄기", "Hide subtitles") } else { t("자막 켜기", "Show subtitles") }); }
    if app().subs.len() > 1 { add(5, &tf!("다음 자막(지금 {}/{})", "Next subtitles (now {}/{})", app().sub, app().subs.len())); }
    if app().sub > 0 {
        let sync = CreatePopupMenu();
        let put = |id, s: &str| { AppendMenuW(sync, MF_STRING, id, wide(s).as_ptr()); };
        put(15, t("0.5초 빠르게\t,", "0.5 s earlier\t,"));
        put(16, t("0.5초 늦게\t.", "0.5 s later\t."));
        put(17, t("원래대로\t/", "As in the file\t/"));
        AppendMenuW(m, MF_POPUP, sync as usize, wide(&if app().delay == 0. { t("자막 싱크", "Subtitle timing").to_string() } else { tf!("자막 싱크(지금 {:+.1}초)", "Subtitle timing (now {:+.1} s)", app().delay) }).as_ptr());
    }
    if app().voices.len() > 1 {
        let list = CreatePopupMenu();
        let put = |id, s: &str| { AppendMenuW(list, MF_STRING, id, wide(s).as_ptr()); };
        put(18, t("다음 음성\tA", "Next audio\tA"));
        AppendMenuW(list, MF_SEPARATOR, 0, null());
        for k in &app().voices {
            let id = 100 + k.id as usize;
            // 메뉴에서 & 는 밑줄, 탭은 글쇠 표시라 제목의 것은 바꿔 적는다.
            put(id, &track_name(k).replace('&', "&&").replace('\t', " "));
            if app().voice == k.id { CheckMenuRadioItem(list, id as u32, id as u32, id as u32, MF_BYCOMMAND); }
        }
        AppendMenuW(m, MF_POPUP, list as usize, wide(t("음성", "Audio")).as_ptr());
    }
    AppendMenuW(m, MF_STRING | if app().series { MF_CHECKED } else { 0 }, 6, wide(t("연속 재생(a1 다음에 a2)", "Autoplay next (a1, then a2)")).as_ptr());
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
        4 => { let a = app(); a.set_subtitles(!a.sub_on) }
        5 => app().next_subtitle(),
        6 => { let a = app(); a.set_series(!a.series) }
        10 => app().go(false),
        11 => app().go(true),
        12 => { let a = app(); a.set_speed(a.speed + 0.1) }
        13 => { let a = app(); a.set_speed(a.speed - 0.1) }
        14 => app().save_scene(),
        15 => { let a = app(); a.set_delay(a.delay - 0.5) }
        16 => { let a = app(); a.set_delay(a.delay + 0.5) }
        17 => app().set_delay(0.),
        18 => app().next_voice(),
        n @ 101.. => app().set_voice(n as i64 - 100),
        n @ 20..=25 => app().set_speed(SPEEDS[n as usize - 20]),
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
        WM_TIMER if wp == T_SOUND => { KillTimer(hwnd, T_SOUND); a.note = Note::None; a.keep_volume(); a.redraw() }
        WM_TIMER if wp == T_HIDE => if a.drag == Drag::None && ((a.mouse >> 16) as i16 as i32) < a.client().bottom - bar_h() { KillTimer(hwnd, T_HIDE); a.shown = false; a.layout(); SetCursor(null_mut()); },
        WM_SETCURSOR if a.full && !a.shown && (lp & 0xFFFF) as u32 == HTCLIENT => { SetCursor(null_mut()); return 1 }

        // 두 번 누른 것의 둘째 누름도 재생바에서는 그냥 누름이다.
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK if on_track => { SetCapture(hwnd); a.drag = Drag::Seek(a.time_at(x)); (a.asked, a.busy) = (-1., false); a.follow(); a.redraw() }
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK if on_bar && x >= open_w() && x < left => a.go(false),
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK if on_bar && x >= right && x < a.sound_left() => a.set_subtitles(!a.sub_on),
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK if on_bar && x >= right => {
            if x < a.sound_left() + speaker_w() { a.set_mute(!a.muted); a.keep_volume(); a.redraw() } else { SetCapture(hwnd); a.drag = Drag::Sound; a.sound_at(x) }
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
        WM_MOUSEWHEEL => a.wheel((wp >> 16) as i16 as i32),
        WM_KEYDOWN => match wp as u16 {
            VK_SPACE => a.play_pause(),
            VK_LEFT => a.step(if ctrl() { "-30" } else { "-5" }),
            VK_RIGHT => a.step(if ctrl() { "30" } else { "5" }),
            VK_UP => a.louder(5),
            VK_DOWN => a.louder(-5),
            VK_NEXT => { a.wake(); a.go(false) }
            VK_PRIOR => { a.wake(); a.go(true) }
            VK_OEM_6 => a.set_speed(a.speed + 0.1),
            VK_OEM_4 => a.set_speed(a.speed - 0.1),
            VK_BACK => a.set_speed(1.),
            VK_OEM_COMMA => a.set_delay(a.delay - 0.5),
            VK_OEM_PERIOD => a.set_delay(a.delay + 0.5),
            VK_OEM_2 => a.set_delay(0.),
            0x41 => a.next_voice(),
            0x53 => a.save_scene(),
            VK_RETURN => a.fullscreen(),
            VK_ESCAPE => if a.full { a.fullscreen() },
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
            pos: 0., len: 0., paused: false, ended: false, volume: saved.volume, kept: saved.volume, muted: saved.muted, kept_mute: saved.muted, note: Note::None, sub: 0, subs: Vec::new(), sub_on: saved.subtitles, delay: 0., voice: 0, voices: Vec::new(), want_voice: None, want_sub: None, speed: 1., series: saved.series, whole: false, more: false, prior: false, back: false, wheel: 0,
            drag: Drag::None, asked: -1., busy: false, hover: None, mouse: -1, cursor: (0, 0),
            full: false, shown: false, before: std::mem::zeroed(), font: null_mut(), icons: null_mut(), news: None,
        }));
        let a = app();
        let main = CreateWindowExW(0, w!("SimplePlayer"), wide(name()).as_ptr(), WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN, CW_USEDEFAULT, CW_USEDEFAULT, 800, 500, null_mut(), null_mut(), inst, null());
        let dark = 1i32;
        DwmSetWindowAttribute(main, DWMWA_USE_IMMERSIVE_DARK_MODE as u32, &dark as *const _ as _, 4);
        a.main = main;
        // 한글 입력 상태에서 누른 글쇠를 입력기가 가져가지 않게 한다.
        ImmAssociateContext(main, null_mut());
        let child = |class| CreateWindowExW(0, class, null(), WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS | WS_DISABLED, 0, 0, 1, 1, main, null_mut(), inst, null());
        a.video = child(w!("SimplePlayerVideo"));
        a.bar = child(w!("SimplePlayerBar"));
        a.fonts();
        first_size(main);
        DragAcceptFiles(main, 1);
        a.layout();
        ShowWindow(main, SW_SHOWNORMAL);
        UpdateWindow(a.bar);
        match Mpv::open(a.video, main, wake_main, a.volume, a.muted, a.sub_on) {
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
