use std::path::Path;

use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};

const ZIP_VERB: &str = r"Software\Classes\SystemFileAssociations\.zip\shell\Doleun_Zip.Extract";
const SEVENZ_VERB: &str = r"Software\Classes\SystemFileAssociations\.7z\shell\Doleun_Zip.Extract";
const ZIP_FOLDER_VERB: &str =
    r"Software\Classes\SystemFileAssociations\.zip\shell\Doleun_Zip.ExtractFolder";
const SEVENZ_FOLDER_VERB: &str =
    r"Software\Classes\SystemFileAssociations\.7z\shell\Doleun_Zip.ExtractFolder";
const ZIP_EACH_VERB: &str =
    r"Software\Classes\SystemFileAssociations\.zip\shell\Doleun_Zip.ExtractEach";
const SEVENZ_EACH_VERB: &str =
    r"Software\Classes\SystemFileAssociations\.7z\shell\Doleun_Zip.ExtractEach";
const COMPRESS_VERB: &str = r"Software\Classes\AllFileSystemObjects\shell\Doleun_Zip.Compress";
const COMPRESS_NOW_VERB: &str =
    r"Software\Classes\AllFileSystemObjects\shell\Doleun_Zip.CompressNow";
const COMPRESS_NOW_LEGACY: &str =
    r"Software\Classes\Directory\shell\Doleun_Zip.CompressNow";
const ZIP_PROGID: &str = "Doleun_Zip.zip";
const ZIP_APP: &str = r"Software\Classes\Applications\doleun_zip.exe";
const COMPRESS_APPLIES_TO: &str = "NOT (.zip OR .7z OR .rar OR .tar OR .gz OR .tgz OR .bz2 OR .xz OR .cab OR .iso OR .zipx OR .alz OR .egg OR .lzh)";
const REGISTERED_APP: &str = "Doleun_Zip";
const CAPABILITIES_KEY: &str = r"Software\Doleun_Zip\Capabilities";

#[derive(Clone, Copy)]
pub struct AssociationTarget {
    pub ext: &'static str,
    pub label: &'static str,
    pub progid: &'static str,
}

pub const ASSOCIATION_TARGETS: &[AssociationTarget] = &[AssociationTarget {
    ext: ".zip",
    label: "ZIP",
    progid: ZIP_PROGID,
}];

impl AssociationTarget {
    pub fn is_default(self) -> bool {
        effective_progid(self.ext)
            .is_some_and(|progid| progid.eq_ignore_ascii_case(self.progid))
    }
}

pub fn register_all(exe: &Path) -> Result<(), String> {
    let _ = unregister_key(COMPRESS_NOW_LEGACY);
    register_extract(ZIP_VERB, exe, "여기에 풀기")?;
    register_extract(SEVENZ_VERB, exe, "여기에 풀기")?;
    register_extract(ZIP_FOLDER_VERB, exe, "폴더명으로 풀기")?;
    register_extract(SEVENZ_FOLDER_VERB, exe, "폴더명으로 풀기")?;
    register_extract(ZIP_EACH_VERB, exe, "각자 폴더에 풀기")?;
    register_extract(SEVENZ_EACH_VERB, exe, "각자 폴더에 풀기")?;
    register_compress(exe)?;
    register_compress_now(exe)?;
    notify_shell_changed();
    Ok(())
}

pub fn unregister_all() -> Result<(), String> {
    unregister_key(ZIP_VERB)?;
    unregister_key(SEVENZ_VERB)?;
    unregister_key(ZIP_FOLDER_VERB)?;
    unregister_key(SEVENZ_FOLDER_VERB)?;
    unregister_key(ZIP_EACH_VERB)?;
    unregister_key(SEVENZ_EACH_VERB)?;
    unregister_key(COMPRESS_VERB)?;
    unregister_key(COMPRESS_NOW_VERB)?;
    unregister_key(COMPRESS_NOW_LEGACY)?;
    notify_shell_reset();
    Ok(())
}

pub fn register_zip_association(exe: &Path) -> Result<(), String> {
    let Some(target) = ASSOCIATION_TARGETS.first() else {
        return Ok(());
    };
    register_association(*target, exe)
}

pub fn register_association(target: AssociationTarget, exe: &Path) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);

    let extension_path = format!(r"Software\Classes\{}", target.ext);
    let class_path = format!(r"Software\Classes\{}", target.progid);
    let open_with_path = format!(r"Software\Classes\{}\OpenWithProgids", target.ext);

    let (extension, _) = hkcu.create_subkey(&extension_path).map_err(|error| {
        format!("{} 연결 키를 만들지 못했습니다: {error}", target.ext)
    })?;
    extension
        .set_value("", &target.progid)
        .map_err(|error| format!("{} 연결 값을 쓰지 못했습니다: {error}", target.ext))?;

    let (class, _) = hkcu.create_subkey(&class_path).map_err(|error| {
        format!("{} 연결 클래스를 만들지 못했습니다: {error}", target.ext)
    })?;
    class
        .set_value("", &format!("{} 압축 파일", target.label))
        .map_err(|error| format!("{} 연결 이름을 쓰지 못했습니다: {error}", target.ext))?;

    let (icon, _) = class
        .create_subkey("DefaultIcon")
        .map_err(|error| format!("{} 아이콘 키를 만들지 못했습니다: {error}", target.ext))?;
    icon.set_value("", &format!("\"{}\",0", exe.display()))
        .map_err(|error| format!("{} 아이콘을 쓰지 못했습니다: {error}", target.ext))?;

    let (command, _) = class
        .create_subkey(r"shell\open\command")
        .map_err(|error| format!("{} 실행 명령 키를 만들지 못했습니다: {error}", target.ext))?;
    command
        .set_value("", &format!("\"{}\" \"%1\"", exe.display()))
        .map_err(|error| format!("{} 실행 명령을 쓰지 못했습니다: {error}", target.ext))?;

    let (open_with, _) = hkcu.create_subkey(&open_with_path).map_err(|error| {
        format!("{} 연결 후보 키를 만들지 못했습니다: {error}", target.ext)
    })?;
    open_with
        .set_value(target.progid, &"")
        .map_err(|error| format!("{} 연결 후보를 쓰지 못했습니다: {error}", target.ext))?;

    let (application, _) =
        hkcu.create_subkey(ZIP_APP)
            .map_err(|error| format!("앱 연결 키를 만들지 못했습니다: {error}"))?;
    application
        .set_value("FriendlyAppName", &"Doleun_Zip")
        .map_err(|error| format!("앱 표시 이름을 쓰지 못했습니다: {error}"))?;
    let (app_icon, _) = application
        .create_subkey("DefaultIcon")
        .map_err(|error| format!("앱 아이콘 키를 만들지 못했습니다: {error}"))?;
    app_icon
        .set_value("", &format!("\"{}\",0", exe.display()))
        .map_err(|error| format!("앱 아이콘을 쓰지 못했습니다: {error}"))?;
    let (app_command, _) = application
        .create_subkey(r"shell\open\command")
        .map_err(|error| format!("앱 실행 명령 키를 만들지 못했습니다: {error}"))?;
    app_command
        .set_value("", &format!("\"{}\" \"%1\"", exe.display()))
        .map_err(|error| format!("앱 실행 명령을 쓰지 못했습니다: {error}"))?;
    let (supported, _) = application
        .create_subkey("SupportedTypes")
        .map_err(|error| format!("앱 지원 형식 키를 만들지 못했습니다: {error}"))?;
    supported
        .set_value(target.ext, &"")
        .map_err(|error| format!("앱 지원 형식을 쓰지 못했습니다: {error}"))?;

    let (capabilities, _) = hkcu
        .create_subkey(CAPABILITIES_KEY)
        .map_err(|error| format!("기본 앱 정보 키를 만들지 못했습니다: {error}"))?;
    capabilities
        .set_value("ApplicationName", &REGISTERED_APP)
        .map_err(|error| format!("기본 앱 이름을 쓰지 못했습니다: {error}"))?;
    capabilities
        .set_value("ApplicationDescription", &"Doleun_Zip 압축 관리")
        .map_err(|error| format!("기본 앱 설명을 쓰지 못했습니다: {error}"))?;
    let (file_associations, _) = capabilities
        .create_subkey("FileAssociations")
        .map_err(|error| format!("기본 앱 확장자 키를 만들지 못했습니다: {error}"))?;
    file_associations
        .set_value(target.ext, &target.progid)
        .map_err(|error| format!("기본 앱 확장자 값을 쓰지 못했습니다: {error}"))?;
    let (registered, _) = hkcu
        .create_subkey(r"Software\RegisteredApplications")
        .map_err(|error| format!("기본 앱 목록 키를 만들지 못했습니다: {error}"))?;
    registered
        .set_value(REGISTERED_APP, &CAPABILITIES_KEY)
        .map_err(|error| format!("기본 앱 목록에 등록하지 못했습니다: {error}"))?;

    notify_shell_changed();
    Ok(())
}

pub fn unregister_zip_association() -> Result<(), String> {
    let Some(target) = ASSOCIATION_TARGETS.first() else {
        return Ok(());
    };
    unregister_association(*target)
}

pub fn unregister_association(target: AssociationTarget) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);

    let extension_path = format!(r"Software\Classes\{}", target.ext);
    let class_path = format!(r"Software\Classes\{}", target.progid);
    let open_with_path = format!(r"Software\Classes\{}\OpenWithProgids", target.ext);

    if let Ok(extension) = hkcu.open_subkey_with_flags(&extension_path, KEY_READ | KEY_WRITE) {
        let current: String = extension.get_value("").unwrap_or_default();
        if current.eq_ignore_ascii_case(target.progid) {
            if target.ext == ".zip" {
                extension
                    .set_value("", &"CompressedFolder")
                    .map_err(|error| {
                        format!("{} 기본 연결을 되돌리지 못했습니다: {error}", target.ext)
                    })?;
            } else {
                let _ = extension.delete_value("");
            }
        }
    }
    if let Ok(open_with) = hkcu.open_subkey_with_flags(&open_with_path, KEY_READ | KEY_WRITE) {
        let _ = open_with.delete_value(target.progid);
        if open_with.enum_values().next().is_none() {
            drop(open_with);
            let _ = hkcu.delete_subkey(&open_with_path);
        }
    }

    // Windows가 보호하는 키라 삭제가 막히면 무시한다.
    for suffix in ["UserChoice", "UserChoiceLatest"] {
        let path = format!(
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\{}\{}",
            target.ext, suffix
        );
        if let Ok(key) = hkcu.open_subkey(&path) {
            let progid: String = key
                .get_value("ProgId")
                .or_else(|_| {
                    key.open_subkey("ProgId")
                        .and_then(|sub| sub.get_value("ProgId"))
                })
                .unwrap_or_default();
            drop(key);
            if progid.eq_ignore_ascii_case(target.progid) {
                let _ = hkcu.delete_subkey_all(&path);
            }
        }
    }

    if let Err(error) = hkcu.delete_subkey_all(&class_path) {
        if error.kind() != std::io::ErrorKind::NotFound {
            return Err(format!("{} 연결을 지우지 못했습니다: {error}", target.ext));
        }
    }

    let supported_path = format!(r"{ZIP_APP}\SupportedTypes");
    if let Ok(supported) = hkcu.open_subkey_with_flags(&supported_path, KEY_READ | KEY_WRITE) {
        let _ = supported.delete_value(target.ext);
        if supported.enum_values().next().is_none() {
            drop(supported);
            let _ = hkcu.delete_subkey_all(ZIP_APP);
        }
    } else {
        let _ = hkcu.delete_subkey_all(ZIP_APP);
    }

    if let Ok(file_associations) =
        hkcu.open_subkey_with_flags(r"Software\Doleun_Zip\Capabilities\FileAssociations", KEY_READ | KEY_WRITE)
    {
        let _ = file_associations.delete_value(target.ext);
        if file_associations.enum_values().next().is_none() {
            drop(file_associations);
            let _ = hkcu.delete_subkey_all(r"Software\Doleun_Zip");
            if let Ok(registered) =
                hkcu.open_subkey_with_flags(r"Software\RegisteredApplications", KEY_READ | KEY_WRITE)
            {
                let _ = registered.delete_value(REGISTERED_APP);
            }
        }
    }
    notify_shell_reset();
    Ok(())
}

pub fn is_zip_associated() -> bool {
    is_association_registered(ASSOCIATION_TARGETS[0])
}

pub fn is_association_registered(target: AssociationTarget) -> bool {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    hkcu.open_subkey(format!(r"{ZIP_APP}\SupportedTypes"))
        .and_then(|key| key.get_value::<String, _>(target.ext))
        .is_ok()
}

pub fn effective_progid(ext: &str) -> Option<String> {
    #[link(name = "shlwapi")]
    unsafe extern "system" {
        fn AssocQueryStringW(
            flags: u32,
            str: i32,
            assoc: *const u16,
            extra: *const u16,
            out: *mut u16,
            out_len: *mut u32,
        ) -> i32;
    }

    const ASSOCF_NONE: u32 = 0;
    const ASSOCSTR_PROGID: i32 = 20;
    let assoc: Vec<u16> = format!("{ext}\0").encode_utf16().collect();
    let mut len: u32 = 512;
    let mut buffer = vec![0u16; len as usize];
    let result = unsafe {
        AssocQueryStringW(
            ASSOCF_NONE,
            ASSOCSTR_PROGID,
            assoc.as_ptr(),
            std::ptr::null(),
            buffer.as_mut_ptr(),
            &mut len,
        )
    };
    if result != 0 {
        return None;
    }
    let end = buffer.iter().position(|&value| value == 0).unwrap_or(buffer.len());
    String::from_utf16(&buffer[..end]).ok()
}

pub fn open_default_app_picker(ext: &str) -> Result<(), String> {
    #[repr(C)]
    struct OpenAsInfo {
        file: *const u16,
        class: *const u16,
        flags: u32,
    }

    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SHOpenWithDialog(hwnd_parent: isize, info: *const OpenAsInfo) -> i32;
    }

    let temp = std::env::temp_dir().join(format!(
        "Doleun_Zip-assoc-{}{}",
        std::process::id(),
        ext
    ));
    let _ = std::fs::write(&temp, []);
    let file: Vec<u16> = temp
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let info = OpenAsInfo {
        file: file.as_ptr(),
        class: std::ptr::null(),
        flags: 0x0000_0001 | 0x0000_0002,
    };
    let result = unsafe { SHOpenWithDialog(0, &info) };
    let _ = std::fs::remove_file(&temp);
    if result >= 0 {
        Ok(())
    } else {
        open_uri("ms-settings:defaultapps")
    }
}

fn open_uri(uri: &str) -> Result<(), String> {
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn ShellExecuteW(
            hwnd: isize,
            operation: *const u16,
            file: *const u16,
            parameters: *const u16,
            directory: *const u16,
            show: i32,
        ) -> isize;
    }

    let operation: Vec<u16> = "open\0".encode_utf16().collect();
    let file: Vec<u16> = format!("{uri}\0").encode_utf16().collect();
    let result = unsafe {
        ShellExecuteW(
            0,
            operation.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1,
        )
    };
    if result > 32 {
        Ok(())
    } else {
        Err("Windows 기본 앱 설정을 열지 못했습니다.".to_string())
    }
}

fn notify_shell_changed() {
    const SHCNE_ASSOCCHANGED: i32 = 0x0800_0000;
    const SHCNF_IDLIST: u32 = 0x0000;
    const SHCNF_FLUSH: u32 = 0x1000;

    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SHChangeNotify(
            event: i32,
            flags: u32,
            item1: *const core::ffi::c_void,
            item2: *const core::ffi::c_void,
        );
    }

    unsafe {
        SHChangeNotify(
            SHCNE_ASSOCCHANGED,
            SHCNF_IDLIST | SHCNF_FLUSH,
            std::ptr::null(),
            std::ptr::null(),
        );
    }
}

fn notify_shell_reset() {
    notify_shell_changed();

    #[link(name = "user32")]
    unsafe extern "system" {
        fn SendMessageTimeoutW(
            hwnd: isize,
            msg: u32,
            wparam: usize,
            lparam: *const u16,
            flags: u32,
            timeout: u32,
            result: *mut usize,
        ) -> isize;
    }

    unsafe {
        let associations: Vec<u16> = "Associations\0".encode_utf16().collect();
        let mut result: usize = 0;
        SendMessageTimeoutW(
            0xffff,
            0x001a,
            0,
            associations.as_ptr(),
            0x0002,
            1000,
            &mut result,
        );
    }
}

fn register_extract(key_path: &str, exe: &Path, label: &str) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu
        .create_subkey(key_path)
        .map_err(|error| format!("우클릭 메뉴 키를 만들지 못했습니다: {error}"))?;

    key.set_value("MUIVerb", &label)
        .map_err(|error| format!("우클릭 메뉴 이름을 쓰지 못했습니다: {error}"))?;
    key.set_value("Icon", &exe.to_string_lossy().to_string())
        .map_err(|error| format!("우클릭 메뉴 아이콘을 쓰지 못했습니다: {error}"))?;
    key.set_value("MultiSelectModel", &"Player")
        .map_err(|error| format!("다중 선택 설정을 쓰지 못했습니다: {error}"))?;

    let (command_key, _) = key
        .create_subkey("command")
        .map_err(|error| format!("우클릭 명령 키를 만들지 못했습니다: {error}"))?;
    let command = format!("\"{}\" --extract \"%1\" %*", exe.display());
    command_key
        .set_value("", &command)
        .map_err(|error| format!("우클릭 명령을 쓰지 못했습니다: {error}"))?;

    Ok(())
}

pub fn register_compress(exe: &Path) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu
        .create_subkey(COMPRESS_VERB)
        .map_err(|error| format!("압축 메뉴 키를 만들지 못했습니다: {error}"))?;

    key.set_value("MUIVerb", &"Doleun_Zip으로 압축")
        .map_err(|error| format!("압축 메뉴 이름을 쓰지 못했습니다: {error}"))?;
    key.set_value("Icon", &exe.to_string_lossy().to_string())
        .map_err(|error| format!("압축 메뉴 아이콘을 쓰지 못했습니다: {error}"))?;
    key.set_value("MultiSelectModel", &"Player")
        .map_err(|error| format!("다중 선택 설정을 쓰지 못했습니다: {error}"))?;
    key.set_value("AppliesTo", &COMPRESS_APPLIES_TO)
        .map_err(|error| format!("압축 메뉴 표시 조건을 쓰지 못했습니다: {error}"))?;

    let (command_key, _) = key
        .create_subkey("command")
        .map_err(|error| format!("압축 명령 키를 만들지 못했습니다: {error}"))?;
    let command = format!("\"{}\" --compress \"%1\" %*", exe.display());
    command_key
        .set_value("", &command)
        .map_err(|error| format!("압축 명령을 쓰지 못했습니다: {error}"))?;

    Ok(())
}

pub fn register_compress_now(exe: &Path) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu
        .create_subkey(COMPRESS_NOW_VERB)
        .map_err(|error| format!("폴더명 압축 메뉴 키를 만들지 못했습니다: {error}"))?;

    key.set_value("MUIVerb", &"폴더명으로 압축")
        .map_err(|error| format!("폴더명 압축 메뉴 이름을 쓰지 못했습니다: {error}"))?;
    key.set_value("Icon", &exe.to_string_lossy().to_string())
        .map_err(|error| format!("폴더명 압축 메뉴 아이콘을 쓰지 못했습니다: {error}"))?;
    key.set_value("MultiSelectModel", &"Player")
        .map_err(|error| format!("다중 선택 설정을 쓰지 못했습니다: {error}"))?;
    key.set_value("AppliesTo", &COMPRESS_APPLIES_TO)
        .map_err(|error| format!("압축 메뉴 표시 조건을 쓰지 못했습니다: {error}"))?;

    let (command_key, _) = key
        .create_subkey("command")
        .map_err(|error| format!("폴더명 압축 명령 키를 만들지 못했습니다: {error}"))?;
    let command = format!("\"{}\" --compress-now \"%1\" %*", exe.display());
    command_key
        .set_value("", &command)
        .map_err(|error| format!("폴더명 압축 명령을 쓰지 못했습니다: {error}"))?;

    Ok(())
}

fn unregister_key(key: &str) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    match hkcu.delete_subkey_all(key) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("우클릭 메뉴를 지우지 못했습니다: {error}")),
    }
}

pub fn is_registered() -> bool {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    hkcu.open_subkey(ZIP_VERB).is_ok()
        && hkcu.open_subkey(SEVENZ_VERB).is_ok()
        && hkcu.open_subkey(ZIP_EACH_VERB).is_ok()
        && hkcu.open_subkey(SEVENZ_EACH_VERB).is_ok()
        && hkcu.open_subkey(COMPRESS_VERB).is_ok()
        && hkcu.open_subkey(COMPRESS_NOW_VERB).is_ok()
}
