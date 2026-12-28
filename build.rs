//! 아이콘·설명·매니페스트를 실행 파일에 넣는다. 윈도 SDK 의 rc.exe 를 찾아 쓴다.
use std::path::PathBuf;
use std::process::Command;

fn rc() -> PathBuf {
    let kits = PathBuf::from(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let mut found: Vec<PathBuf> = std::fs::read_dir(&kits)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path().join(r"x64\rc.exe"))
        .filter(|p| p.is_file())
        .collect();
    found.sort();
    found.pop().unwrap_or_else(|| "rc.exe".into())
}

fn main() {
    println!("cargo:rerun-if-changed=res");
    let v = std::env::var("CARGO_PKG_VERSION").unwrap();
    let n = v.replace('.', ",");
    let text = format!(
        r#"#pragma code_page(65001)
1 ICON "app.ico"

1 24 "app.manifest"
1 VERSIONINFO
FILEVERSION {n},0
PRODUCTVERSION {n},0
BEGIN
  BLOCK "StringFileInfo" BEGIN BLOCK "041204b0" BEGIN
    VALUE "FileDescription", "심플재생기"
    VALUE "ProductName", "심플재생기"
    VALUE "FileVersion", "{v}"
    VALUE "ProductVersion", "{v}"
    VALUE "OriginalFilename", "SimplePlayer.exe"
  END END
  BLOCK "VarFileInfo" BEGIN VALUE "Translation", 0x412, 1200 END
END
"#
    );
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let (script, res) = (out.join("app.rc"), out.join("app.res"));
    std::fs::write(&script, text).unwrap();
    let st = Command::new(rc())
        .args(["/nologo", "/I", "res", "/fo"])
        .arg(&res)
        .arg(&script)
        .status()
        .expect("rc.exe 를 실행하지 못했습니다(윈도 SDK 필요)");
    assert!(st.success(), "rc.exe 실패");
    println!("cargo:rustc-link-arg-bins={}", res.display());
}
