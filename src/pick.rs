//! 윈도의 파일 열기 창. 마지막 폴더에서 시작하고, 윈도의 「최근 파일」에는 남기지 않는다.

use crate::lang::t;
use crate::{assoc, name, settings, tf, wide};
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use windows_sys::core::{w, GUID, PCWSTR};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::Com::*;
use windows_sys::Win32::UI::Shell::{Common::COMDLG_FILTERSPEC, *};
use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_OK};

type P = *mut c_void;
type Get = unsafe extern "system" fn(P, *mut P) -> i32;
type Set = unsafe extern "system" fn(P, P) -> i32;
type SetNumber = unsafe extern "system" fn(P, u32) -> i32;
type SetTypes = unsafe extern "system" fn(P, u32, *const COMDLG_FILTERSPEC) -> i32;
type Show = unsafe extern "system" fn(P, HWND) -> i32;
type Name = unsafe extern "system" fn(P, i32, *mut *mut u16) -> i32;
type Release = unsafe extern "system" fn(P) -> u32;

const SHELL_ITEM: GUID = GUID::from_u128(0x43826d1e_e718_42ee_bc55_a1e261c37bfe);
const FILE_OPEN_DIALOG: GUID = GUID::from_u128(0xd57c7288_d4ad_4768_be02_9d969532d960);
const CANCELLED: u32 = 0x800704C7;

/// COM 물건의 n 번째 함수.
unsafe fn method<T: Copy>(o: P, n: usize) -> T {
    std::mem::transmute_copy(&*(*(o as *const *const usize)).add(n))
}
unsafe fn free(o: P) {
    method::<Release>(o, 2)(o);
}

fn failed(owner: HWND, hr: i32) {
    if hr as u32 != CANCELLED {
        let text = wide(&tf!("파일 열기 창을 띄우지 못했습니다 ({:08X})", "Could not show the open window ({:08X})", hr as u32));
        unsafe { MessageBoxW(owner, text.as_ptr(), wide(name()).as_ptr(), MB_OK) };
    }
}

pub fn pick(owner: HWND) -> Option<String> {
    unsafe {
        CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);
        let mut dialog: P = null_mut();
        let hr = CoCreateInstance(&FileOpenDialog, null_mut(), CLSCTX_INPROC_SERVER, &FILE_OPEN_DIALOG, &mut dialog);
        if hr < 0 {
            failed(owner, hr);
            return None;
        }
        let videos = wide(&assoc::VIDEO.map(|e| format!("*.{e}")).join(";"));
        let spec = |name: PCWSTR, spec: PCWSTR| COMDLG_FILTERSPEC { pszName: name, pszSpec: spec };
        let (video, all) = (wide(t("영상", "Videos")), wide(t("모든 파일", "All files")));
        let types = [spec(video.as_ptr(), videos.as_ptr()), spec(all.as_ptr(), w!("*.*"))];
        method::<SetTypes>(dialog, 4)(dialog, 2, types.as_ptr());
        method::<SetNumber>(dialog, 9)(dialog, (FOS_FORCEFILESYSTEM | FOS_FILEMUSTEXIST | FOS_PATHMUSTEXIST | FOS_DONTADDTORECENT) as u32);
        let folder = settings::load().folder;
        let mut item: P = null_mut();
        if !folder.is_empty() && SHCreateItemFromParsingName(wide(&folder).as_ptr(), null_mut(), &SHELL_ITEM, &mut item) >= 0 {
            method::<Set>(dialog, 12)(dialog, item);
            free(item);
        }
        let mut chosen = None;
        let mut result: P = null_mut();
        let hr = method::<Show>(dialog, 3)(dialog, owner);
        if hr < 0 {
            failed(owner, hr);
        } else if method::<Get>(dialog, 20)(dialog, &mut result) >= 0 {
            let mut s: *mut u16 = null_mut();
            if method::<Name>(result, 5)(result, SIGDN_FILESYSPATH, &mut s) >= 0 {
                let n = (0..).take_while(|&n| *s.add(n) != 0).count();
                chosen = Some(String::from_utf16_lossy(std::slice::from_raw_parts(s, n)));
                CoTaskMemFree(s as _);
            }
            free(result);
        }
        free(dialog);
        chosen
    }
}
