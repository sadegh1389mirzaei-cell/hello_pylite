#![windows_subsystem = "windows"]

use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::process::Command;

use windows::{
    core::*,
    Win32::Foundation::*,
    Win32::Graphics::Gdi::*,
    Win32::System::LibraryLoader::*,
    Win32::UI::Controls::Dialogs::*,
    Win32::UI::Input::KeyboardAndMouse::*,
    Win32::UI::WindowsAndMessaging::*,
};

// ============================================================
// وضعیت برنامه (مسیر فایل فعلی)
// ============================================================
static CURRENT_FILE: OnceLock<Mutex<Option<PathBuf>>> = OnceLock::new();
fn current_file() -> &'static Mutex<Option<PathBuf>> {
    CURRENT_FILE.get_or_init(|| Mutex::new(None))
}

// ============================================================
// Scintilla Messages
// ============================================================
const SCI_STYLECLEARALL: u32 = 2050;
const SCI_STYLESETFORE: u32 = 2051;
const SCI_STYLESETBACK: u32 = 2052;
const SCI_STYLESETBOLD: u32 = 2053;
const SCI_STYLESETSIZE: u32 = 2055;
const SCI_STYLESETFONT: u32 = 2056;
const SCI_SETSELFORE: u32 = 2067;
const SCI_SETSELBACK: u32 = 2068;
const SCI_SETCARETFORE: u32 = 2069;
const SCI_SETTABWIDTH: u32 = 2036;
const SCI_SETUSETABS: u32 = 2124;
const SCI_SETINDENT: u32 = 2122;
const SCI_SETLEXERLANGUAGE: u32 = 4006;
const SCI_SETKEYWORDS: u32 = 4005;
const SCI_COLOURISE: u32 = 4003;
const SCI_SETMARGINTYPEN: u32 = 2240;
const SCI_SETMARGINWIDTHN: u32 = 2242;
const SCI_SETCARETLINEVISIBLE: u32 = 2096;
const SCI_SETCARETLINEBACK: u32 = 2098;
const SCI_SETWRAPMODE: u32 = 2268;
const SCI_GETLENGTH: u32 = 2006;
const SCI_GETTEXT: u32 = 2182;
const SCI_SETTEXT: u32 = 2181;

// ============================================================
// Scintilla Styles
// ============================================================
const STYLE_DEFAULT: usize = 32;
const STYLE_LINENUMBER: usize = 33;
const SC_MARGIN_NUMBER: isize = 1;

const SCE_P_COMMENTLINE: usize = 1;
const SCE_P_NUMBER: usize = 2;
const SCE_P_STRING: usize = 3;
const SCE_P_CHARACTER: usize = 4;
const SCE_P_WORD: usize = 5;
const SCE_P_TRIPLE: usize = 6;
const SCE_P_TRIPLEDOUBLE: usize = 7;
const SCE_P_CLASSNAME: usize = 8;
const SCE_P_DEFNAME: usize = 9;
const SCE_P_OPERATOR: usize = 10;
const SCE_P_IDENTIFIER: usize = 11;
const SCE_P_COMMENTBLOCK: usize = 12;
const SCE_P_STRINGEOL: usize = 13;
const SCE_P_WORD2: usize = 14;
const SCE_P_DECORATOR: usize = 15;

// ============================================================
// Application Constants
// ============================================================
const WINDOW_CLASS: PCWSTR = w!("PyLiteWindowClass");
const WINDOW_TITLE: PCWSTR = w!("PyLite - Python Editor");
const EDITOR_USERDATA: WINDOW_LONG_PTR_INDEX = GWLP_USERDATA;

const MENU_EXIT_ID: usize = 1001;
const MENU_OPEN_ID: usize = 1002;
const MENU_SAVE_ID: usize = 1003;
const MENU_SAVE_AS_ID: usize = 1004;
const MENU_RUN_ID: usize = 1005;

fn rgb(r: u8, g: u8, b: u8) -> isize {
    (r as isize) | ((g as isize) << 8) | ((b as isize) << 16)
}

fn set_style_fore(hwnd: HWND, style: usize, r: u8, g: u8, b: u8) {
    unsafe { SendMessageW(hwnd, SCI_STYLESETFORE, WPARAM(style), LPARAM(rgb(r, g, b))); }
}
fn set_style_back(hwnd: HWND, style: usize, r: u8, g: u8, b: u8) {
    unsafe { SendMessageW(hwnd, SCI_STYLESETBACK, WPARAM(style), LPARAM(rgb(r, g, b))); }
}

unsafe fn configure_editor(hwnd: HWND) {
    SendMessageW(hwnd, SCI_STYLESETFONT, WPARAM(STYLE_DEFAULT), LPARAM(w!("Consolas").as_ptr() as isize));
    SendMessageW(hwnd, SCI_STYLESETSIZE, WPARAM(STYLE_DEFAULT), LPARAM(12));
    SendMessageW(hwnd, SCI_STYLESETFORE, WPARAM(STYLE_DEFAULT), LPARAM(rgb(212, 212, 212)));
    SendMessageW(hwnd, SCI_STYLESETBACK, WPARAM(STYLE_DEFAULT), LPARAM(rgb(30, 30, 30)));
    SendMessageW(hwnd, SCI_STYLECLEARALL, WPARAM(0), LPARAM(0));

    let language = b"python\0";
    SendMessageW(hwnd, SCI_SETLEXERLANGUAGE, WPARAM(0), LPARAM(language.as_ptr() as isize));

    let keywords = concat!(
        "False None True ",
        "and as assert async await break class continue ",
        "def del elif else except finally for from global ",
        "if import in is lambda nonlocal not or pass ",
        "raise return try while with yield"
    );
    let mut keyword_bytes = keywords.as_bytes().to_vec();
    keyword_bytes.push(0);
    SendMessageW(hwnd, SCI_SETKEYWORDS, WPARAM(0), LPARAM(keyword_bytes.as_ptr() as isize));

    set_style_fore(hwnd, SCE_P_COMMENTLINE, 106, 153, 106);
    set_style_fore(hwnd, SCE_P_COMMENTBLOCK, 106, 153, 106);
    set_style_fore(hwnd, SCE_P_NUMBER, 181, 206, 168);
    set_style_fore(hwnd, SCE_P_STRING, 206, 145, 120);
    set_style_fore(hwnd, SCE_P_CHARACTER, 206, 145, 120);
    set_style_fore(hwnd, SCE_P_TRIPLE, 206, 145, 120);
    set_style_fore(hwnd, SCE_P_TRIPLEDOUBLE, 206, 145, 120);
    set_style_fore(hwnd, SCE_P_STRINGEOL, 255, 100, 100);
    set_style_fore(hwnd, SCE_P_WORD, 86, 156, 214);
    SendMessageW(hwnd, SCI_STYLESETBOLD, WPARAM(SCE_P_WORD), LPARAM(1));
    set_style_fore(hwnd, SCE_P_WORD2, 197, 134, 192);
    set_style_fore(hwnd, SCE_P_CLASSNAME, 220, 220, 170);
    SendMessageW(hwnd, SCI_STYLESETBOLD, WPARAM(SCE_P_CLASSNAME), LPARAM(1));
    set_style_fore(hwnd, SCE_P_DEFNAME, 220, 220, 170);
    SendMessageW(hwnd, SCI_STYLESETBOLD, WPARAM(SCE_P_DEFNAME), LPARAM(1));
    set_style_fore(hwnd, SCE_P_OPERATOR, 212, 212, 212);
    set_style_fore(hwnd, SCE_P_DECORATOR, 197, 134, 192);
    set_style_fore(hwnd, SCE_P_IDENTIFIER, 212, 212, 212);

    SendMessageW(hwnd, SCI_SETMARGINTYPEN, WPARAM(0), LPARAM(SC_MARGIN_NUMBER));
    SendMessageW(hwnd, SCI_SETMARGINWIDTHN, WPARAM(0), LPARAM(42));
    set_style_fore(hwnd, STYLE_LINENUMBER, 133, 133, 133);
    set_style_back(hwnd, STYLE_LINENUMBER, 37, 37, 38);

    SendMessageW(hwnd, SCI_SETSELFORE, WPARAM(1), LPARAM(rgb(255, 255, 255)));
    SendMessageW(hwnd, SCI_SETSELBACK, WPARAM(1), LPARAM(rgb(38, 79, 120)));
    SendMessageW(hwnd, SCI_SETCARETFORE, WPARAM(rgb(255, 255, 255) as usize), LPARAM(0));
    SendMessageW(hwnd, SCI_SETCARETLINEVISIBLE, WPARAM(1), LPARAM(0));
    SendMessageW(hwnd, SCI_SETCARETLINEBACK, WPARAM(rgb(40, 40, 40) as usize), LPARAM(0));

    SendMessageW(hwnd, SCI_SETTABWIDTH, WPARAM(4), LPARAM(0));
    SendMessageW(hwnd, SCI_SETINDENT, WPARAM(4), LPARAM(0));
    SendMessageW(hwnd, SCI_SETUSETABS, WPARAM(0), LPARAM(0));
    SendMessageW(hwnd, SCI_SETWRAPMODE, WPARAM(0), LPARAM(0));
    SendMessageW(hwnd, SCI_COLOURISE, WPARAM(0), LPARAM(-1));
}

unsafe fn create_editor(parent: HWND) -> Result<HWND> {
    let instance = GetModuleHandleW(None)?;
    let editor = CreateWindowExW(
        WINDOW_EX_STYLE::default(), w!("Scintilla"), w!(""),
        WS_CHILD | WS_VISIBLE | WS_VSCROLL | WS_HSCROLL | WS_TABSTOP,
        0, 0, 800, 600, parent, None, instance, None,
    )?;
    configure_editor(editor);
    Ok(editor)
}

unsafe fn create_main_menu(hwnd: HWND) -> Result<()> {
    let menu = CreateMenu()?;
    let file_menu = CreatePopupMenu()?;
    let run_menu = CreatePopupMenu()?;
    
    AppendMenuW(file_menu, MF_STRING, MENU_OPEN_ID, w!("&Open"))?;
    AppendMenuW(file_menu, MF_STRING, MENU_SAVE_ID, w!("&Save"))?;
    AppendMenuW(file_menu, MF_STRING, MENU_SAVE_AS_ID, w!("Save &As"))?;
    AppendMenuW(file_menu, MF_SEPARATOR, 0, w!(""))?;
    AppendMenuW(file_menu, MF_STRING, MENU_EXIT_ID, w!("E&xit"))?;
    
    AppendMenuW(run_menu, MF_STRING, MENU_RUN_ID, w!("&Run"))?;
    
    AppendMenuW(menu, MF_POPUP, file_menu.0 as usize, w!("&File"))?;
    AppendMenuW(menu, MF_POPUP, run_menu.0 as usize, w!("&Run"))?;
    SetMenu(hwnd, menu)?;
    Ok(())
}

// ============================================================
// File Operations
// ============================================================
unsafe fn open_file(hwnd: HWND, editor: HWND) {
    let mut file_buffer = [0u16; 1024];
    let mut filter: Vec<u16> = "Python Files (*.py)\0*.py\0All Files (*.*)\0*.*\0\0".encode_utf16().collect();
    
    let mut ofn = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: hwnd,
        lpstrFile: windows::core::PWSTR(file_buffer.as_mut_ptr()),
        nMaxFile: file_buffer.len() as u32,
        lpstrFilter: windows::core::PCWSTR(filter.as_mut_ptr()),
        Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST,
        ..Default::default()
    };

    if GetOpenFileNameW(&mut ofn).as_bool() {
        let path_str = String::from_utf16_lossy(&file_buffer);
        let clean_path = path_str.trim_end_matches('\0');
        let path = PathBuf::from(clean_path);
        
        if let Ok(content) = std::fs::read_to_string(&path) {
            let content_u8 = content.as_bytes();
            SendMessageW(editor, SCI_SETTEXT, WPARAM(0), LPARAM(content_u8.as_ptr() as isize));
            *current_file().lock().unwrap() = Some(path);
        }
    }
}

unsafe fn save_file(hwnd: HWND, editor: HWND, save_as: bool) {
    let mut path_opt = current_file().lock().unwrap().clone();
    
    if path_opt.is_none() || save_as {
        let mut file_buffer = [0u16; 1024];
        let mut filter: Vec<u16> = "Python Files (*.py)\0*.py\0All Files (*.*)\0*.*\0\0".encode_utf16().collect();
        
        let mut ofn = OPENFILENAMEW {
            lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
            hwndOwner: hwnd,
            lpstrFile: windows::core::PWSTR(file_buffer.as_mut_ptr()),
            nMaxFile: file_buffer.len() as u32,
            lpstrFilter: windows::core::PCWSTR(filter.as_mut_ptr()),
            lpstrDefExt: w!("py"),
            Flags: OFN_OVERWRITEPROMPT,
            ..Default::default()
        };

        if GetSaveFileNameW(&mut ofn).as_bool() {
            let path_str = String::from_utf16_lossy(&file_buffer);
            let clean_path = path_str.trim_end_matches('\0');
            let path = PathBuf::from(clean_path);
            path_opt = Some(path.clone());
            *current_file().lock().unwrap() = Some(path);
        } else {
            return;
        }
    }

    if let Some(path) = path_opt {
        let len = SendMessageW(editor, SCI_GETLENGTH, WPARAM(0), LPARAM(0)).0 as usize;
        let mut buffer = vec![0u8; len + 1];
        SendMessageW(editor, SCI_GETTEXT, WPARAM(len + 1), LPARAM(buffer.as_mut_ptr() as isize));
        let text = String::from_utf8_lossy(&buffer[..len]);
        let _ = std::fs::write(path, text.as_bytes());
    }
}

// ============================================================
// Run Script
// ============================================================
unsafe fn run_script(hwnd: HWND, editor: HWND) {
    let mut path_opt = current_file().lock().unwrap().clone();
    
    // اگر فایل ذخیره نشده، از کاربر می‌خواهیم ذخیره کند
    if path_opt.is_none() {
        save_file(hwnd, editor, true);
        path_opt = current_file().lock().unwrap().clone();
        if path_opt.is_none() { return; }
    }

    if let Some(path) = path_opt {
        // ذخیره آخرین تغییرات قبل از اجرا
        let len = SendMessageW(editor, SCI_GETLENGTH, WPARAM(0), LPARAM(0)).0 as usize;
        let mut buffer = vec![0u8; len + 1];
        SendMessageW(editor, SCI_GETTEXT, WPARAM(len + 1), LPARAM(buffer.as_mut_ptr() as isize));
        let text = String::from_utf8_lossy(&buffer[..len]);
        let _ = std::fs::write(&path, text.as_bytes());

        // اجرای پایتون
        let output = Command::new("python")
            .arg(&path)
            .output();

        match output {
            Ok(out) => {
                let stdout = String::from_utf8_lossy(&out.stdout).to_string();
                let stderr = String::from_utf8_lossy(&out.stderr).to_string();
                
                let msg = format!("--- STDOUT ---\n{}\n\n--- STDERR ---\n{}", stdout, stderr);
                let msg_h = HSTRING::from(msg);
                MessageBoxW(hwnd, &msg_h, w!("Run Output"), MB_OK | MB_ICONINFORMATION);
            }
            Err(e) => {
                let msg_h = HSTRING::from(format!("Failed to run Python: {}", e));
                MessageBoxW(hwnd, &msg_h, w!("Error"), MB_OK | MB_ICONERROR);
            }
        }
    }
}

// ============================================================
// Window Procedure
// ============================================================
extern "system" fn window_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_CREATE => {
                if create_main_menu(hwnd).is_err() { return LRESULT(-1); }
                match create_editor(hwnd) {
                    Ok(editor) => {
                        SetWindowLongPtrW(hwnd, EDITOR_USERDATA, editor.0 as isize);
                        LRESULT(0)
                    }
                    Err(_) => LRESULT(-1),
                }
            }
            WM_SIZE => {
                let raw = GetWindowLongPtrW(hwnd, EDITOR_USERDATA);
                if raw != 0 {
                    let editor = HWND(raw as *mut c_void);
                    let width = (lparam.0 as u32 & 0xFFFF) as i32;
                    let height = ((lparam.0 as u32 >> 16) & 0xFFFF) as i32;
                    let _ = SetWindowPos(editor, None, 0, 0, width, height, SWP_NOZORDER | SWP_NOACTIVATE);
                }
                LRESULT(0)
            }
            WM_SETFOCUS => {
                let raw = GetWindowLongPtrW(hwnd, EDITOR_USERDATA);
                if raw != 0 {
                    let editor = HWND(raw as *mut c_void);
                    let _ = SetFocus(editor);
                }
                LRESULT(0)
            }
            WM_COMMAND => {
                let command_id = wparam.0 & 0xFFFF;
                let raw = GetWindowLongPtrW(hwnd, EDITOR_USERDATA);
                let editor = HWND(raw as *mut c_void);

                match command_id {
                    MENU_OPEN_ID => open_file(hwnd, editor),
                    MENU_SAVE_ID => save_file(hwnd, editor, false),
                    MENU_SAVE_AS_ID => save_file(hwnd, editor, true),
                    MENU_RUN_ID => run_script(hwnd, editor),
                    MENU_EXIT_ID => { let _ = DestroyWindow(hwnd); }
                    _ => {}
                }
                LRESULT(0)
            }
            WM_CLOSE => {
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_DESTROY => {
                SetWindowLongPtrW(hwnd, EDITOR_USERDATA, 0);
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

// ============================================================
// Main
// ============================================================
fn main() -> Result<()> {
    unsafe {
        let _scintilla_module = LoadLibraryW(w!("SciLexer.dll"))?;
        let instance = GetModuleHandleW(None)?;

        let wc = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: instance.into(),
            lpszClassName: WINDOW_CLASS,
            hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0),
            ..Default::default()
        };

        if RegisterClassW(&wc) == 0 { return Err(Error::from_win32()); }

        let _main_window = CreateWindowExW(
            WINDOW_EX_STYLE::default(), WINDOW_CLASS, WINDOW_TITLE,
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            CW_USEDEFAULT, CW_USEDEFAULT, 1000, 700,
            None, None, instance, None,
        )?;

        let mut message = MSG::default();
        loop {
            let result = GetMessageW(&mut message, None, 0, 0);
            if result.0 == 0 { break; }
            if result.0 == -1 { return Err(Error::from_win32()); }
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    Ok(())
}