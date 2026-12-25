//! Pure Win32 Light Theme GUI for GTA6-RO Setup, Updater & Diagnostics.
#![allow(non_camel_case_types, non_snake_case)]

use std::cell::RefCell;
use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::path::PathBuf;
use std::ptr;

use crate::payload;
use crate::ports::{
    CheckLevel, InstallReport, PortTarget, TSV_CATEGORIES, diagnose_port,
    install_to_port_selective, resolve_user_selection, scan_common_ports, scan_for_ports,
    uninstall_from_port,
};

type HWND = *mut c_void;
type HINSTANCE = *mut c_void;
type HBRUSH = *mut c_void;
type HFONT = *mut c_void;
type HDC = *mut c_void;
type HPEN = *mut c_void;
type HGDIOBJ = *mut c_void;
type LRESULT = isize;
type WPARAM = usize;
type LPARAM = isize;

const WS_OVERLAPPED: u32 = 0x0000_0000;
const WS_CAPTION: u32 = 0x00C0_0000;
const WS_SYSMENU: u32 = 0x0008_0000;
const WS_MINIMIZEBOX: u32 = 0x0002_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_CHILD: u32 = 0x4000_0000;
const WS_TABSTOP: u32 = 0x0001_0000;
const WS_BORDER: u32 = 0x0080_0000;
const WS_VSCROLL: u32 = 0x0020_0000;

const LBS_NOTIFY: u32 = 0x0001;
const LBS_NOINTEGRALHEIGHT: u32 = 0x0100;
const ES_MULTILINE: u32 = 0x0004;
const ES_READONLY: u32 = 0x0800;
const ES_AUTOVSCROLL: u32 = 0x0040;
const BS_PUSHBUTTON: u32 = 0x0000;
const BS_AUTOCHECKBOX: u32 = 0x0003;
const BS_OWNERDRAW: u32 = 0x000B;
const SS_NOPREFIX: u32 = 0x0080;
const BM_GETCHECK: u32 = 0x00F0;
const BM_SETCHECK: u32 = 0x00F1;
const BST_UNCHECKED: usize = 0;
const BST_CHECKED: usize = 1;

const WM_CREATE: u32 = 0x0001;
const WM_DESTROY: u32 = 0x0002;
const WM_CLOSE: u32 = 0x0010;
const WM_PAINT: u32 = 0x000F;
const WM_SETFONT: u32 = 0x0030;
const WM_COMMAND: u32 = 0x0111;
const WM_CTLCOLOREDIT: u32 = 0x0133;
const WM_CTLCOLORLISTBOX: u32 = 0x0134;
const WM_CTLCOLORBTN: u32 = 0x0135;
const WM_CTLCOLORSTATIC: u32 = 0x0138;
const WM_DRAWITEM: u32 = 0x002B;
const WM_APP: u32 = 0x8000;
const WM_INSTALL_PROGRESS: u32 = WM_APP + 1;
const WM_INSTALL_DONE: u32 = WM_APP + 2;
const WM_INSTALL_ALL_DONE: u32 = WM_APP + 3;

const PBM_SETRANGE: u32 = 0x0401;
const PBM_SETPOS: u32 = 0x0402;

const LB_ADDSTRING: u32 = 0x0180;
const LB_RESETCONTENT: u32 = 0x0184;
const LB_GETCURSEL: u32 = 0x0188;
const LB_SETCURSEL: u32 = 0x0186;
const LBN_SELCHANGE: u16 = 1;
const BN_CLICKED: u16 = 0;

const SW_SHOW: i32 = 5;
const TRANSPARENT: i32 = 1;
const PS_SOLID: i32 = 0;
const DT_CENTER: u32 = 0x0001;
const DT_VCENTER: u32 = 0x0004;
const DT_SINGLELINE: u32 = 0x0020;

const MB_OK: u32 = 0x0000_0000;
const MB_YESNO: u32 = 0x0000_0004;
const MB_ICONINFORMATION: u32 = 0x0000_0040;
const MB_ICONWARNING: u32 = 0x0000_0030;
const MB_ICONERROR: u32 = 0x0000_0010;
const MB_SETFOREGROUND: u32 = 0x0001_0000;
const MB_TOPMOST: u32 = 0x0004_0000;
const IDYES: i32 = 6;

const OFN_FILEMUSTEXIST: u32 = 0x0000_1000;
const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
const OFN_NOCHANGEDIR: u32 = 0x0000_0008;

const IDC_ARROW: usize = 32512;
const CS_HREDRAW: u32 = 0x0002;
const CS_VREDRAW: u32 = 0x0001;

const ID_LIST_PORTS: isize = 101;
const ID_BTN_RESCAN: isize = 102;
const ID_BTN_BROWSE: isize = 103;
const ID_BTN_INSTALL: isize = 104;
const ID_BTN_DIAG: isize = 105;
const ID_BTN_UNINSTALL: isize = 106;
const ID_EDIT_LOG: isize = 107;
const ID_BTN_TIKTOK: isize = 108;
const ID_BTN_GITHUB: isize = 109;
const ID_LBL_TITLE: isize = 110;
const ID_LBL_SUB: isize = 111;
const ID_LBL_SEC1: isize = 112;
const ID_LBL_SEC2: isize = 113;
const ID_LBL_STATUS: isize = 114;
const ID_PROG_INSTALL: isize = 115;
const ID_LBL_SEC_CATS: isize = 116;
const ID_BTN_SEL_ALL: isize = 117;
const ID_BTN_SEL_SUB: isize = 118;
const ID_BTN_DONATE: isize = 119;
const ID_BTN_INSTALL_ALL: isize = 120;
const ID_CHK_CAT_BASE: isize = 200;

const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

// Light Theme Enterprise Palette (strictly light mode)
const COL_BG_WINDOW: u32 = rgb(248, 250, 252); // #f8fafc Slate-50
const COL_BG_CARD: u32 = rgb(255, 255, 255); // #ffffff
const COL_BORDER: u32 = rgb(203, 213, 225); // #cbd5e1
const COL_TEXT_PRIMARY: u32 = rgb(15, 23, 42); // #0f172a
const COL_TEXT_MUTED: u32 = rgb(71, 85, 105); // #475569
const COL_ACCENT: u32 = rgb(37, 99, 235); // #2563eb
const COL_ACCENT_DARK: u32 = rgb(29, 78, 216); // #1d4ed8
const COL_OK: u32 = rgb(4, 120, 87); // #047857
const COL_WARN: u32 = rgb(180, 83, 9); // #b45309
const COL_ERR: u32 = rgb(185, 28, 28); // #b91c1c

#[repr(C)]
struct WNDCLASSEXW {
    cbSize: u32,
    style: u32,
    lpfnWndProc: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT,
    cbClsExtra: i32,
    cbWndExtra: i32,
    hInstance: HINSTANCE,
    hIcon: *mut c_void,
    hCursor: *mut c_void,
    hbrBackground: HBRUSH,
    lpszMenuName: *const u16,
    lpszClassName: *const u16,
    hIconSm: *mut c_void,
}

#[repr(C)]
struct POINT {
    x: i32,
    y: i32,
}

#[repr(C)]
struct MSG {
    hwnd: HWND,
    message: u32,
    wParam: WPARAM,
    lParam: LPARAM,
    time: u32,
    pt: POINT,
}

#[repr(C)]
struct RECT {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct PAINTSTRUCT {
    hdc: HDC,
    fErase: i32,
    rcPaint: RECT,
    fRestore: i32,
    fIncUpdate: i32,
    rgbReserved: [u8; 32],
}

#[repr(C)]
struct DRAWITEMSTRUCT {
    CtlType: u32,
    CtlID: u32,
    itemID: u32,
    itemAction: u32,
    itemState: u32,
    hwndItem: HWND,
    hDC: HDC,
    rcItem: RECT,
    itemData: usize,
}

#[repr(C)]
struct OPENFILENAMEW {
    lStructSize: u32,
    hwndOwner: HWND,
    hInstance: HINSTANCE,
    lpstrFilter: *const u16,
    lpstrCustomFilter: *mut u16,
    nMaxCustFilter: u32,
    nFilterIndex: u32,
    lpstrFile: *mut u16,
    nMaxFile: u32,
    lpstrFileTitle: *mut u16,
    nMaxFileTitle: u32,
    lpstrInitialDir: *const u16,
    lpstrTitle: *const u16,
    Flags: u32,
    nFileOffset: u16,
    nFileExtension: u16,
    lpstrDefExt: *const u16,
    lCustData: isize,
    lpfnHook: *const c_void,
    lpTemplateName: *const u16,
    pvReserved: *mut c_void,
    dwReserved: u32,
    FlagsEx: u32,
}

const _: () = assert!(size_of::<OPENFILENAMEW>() == 152);

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(lpModuleName: *const u16) -> HINSTANCE;
    fn MulDiv(nNumber: i32, nNumerator: i32, nDenominator: i32) -> i32;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassExW(lpwcx: *const WNDCLASSEXW) -> u16;
    fn CreateWindowExW(
        dwExStyle: u32,
        lpClassName: *const u16,
        lpWindowName: *const u16,
        dwStyle: u32,
        X: i32,
        Y: i32,
        nWidth: i32,
        nHeight: i32,
        hWndParent: HWND,
        hMenu: *mut c_void,
        hInstance: HINSTANCE,
        lpParam: *mut c_void,
    ) -> HWND;
    fn ShowWindow(hWnd: HWND, nCmdShow: i32) -> i32;
    fn UpdateWindow(hWnd: HWND) -> i32;
    fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, wMsgFilterMin: u32, wMsgFilterMax: u32) -> i32;
    fn TranslateMessage(lpMsg: *const MSG) -> i32;
    fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    fn PostQuitMessage(nExitCode: i32);
    fn DefWindowProcW(hWnd: HWND, Msg: u32, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    fn SendMessageW(hWnd: HWND, Msg: u32, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    fn PostMessageW(hWnd: HWND, Msg: u32, wParam: WPARAM, lParam: LPARAM) -> i32;
    fn SetWindowTextW(hWnd: HWND, lpString: *const u16) -> i32;
    fn GetDlgItem(hDlg: HWND, nIDDlgItem: i32) -> HWND;
    fn LoadCursorW(hInstance: HINSTANCE, lpCursorName: *const u16) -> *mut c_void;
    fn GetSystemMetrics(nIndex: i32) -> i32;
    fn BeginPaint(hWnd: HWND, lpPaint: *mut PAINTSTRUCT) -> HDC;
    fn EndPaint(hWnd: HWND, lpPaint: *const PAINTSTRUCT) -> i32;
    fn FillRect(hDC: HDC, lprc: *const RECT, hbr: HBRUSH) -> i32;
    fn DrawTextW(hdc: HDC, lpchText: *const u16, cchText: i32, lprc: *mut RECT, format: u32) -> i32;
    fn MessageBoxW(hWnd: HWND, lpText: *const u16, lpCaption: *const u16, uType: u32) -> i32;
    fn EnableWindow(hWnd: HWND, bEnable: i32) -> i32;
    fn InvalidateRect(hWnd: HWND, lpRect: *const RECT, bErase: i32) -> i32;
    fn GetDpiForSystem() -> u32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateSolidBrush(color: u32) -> HBRUSH;
    fn CreatePen(iStyle: i32, cWidth: i32, color: u32) -> HPEN;
    fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
    fn DeleteObject(ho: HGDIOBJ) -> i32;
    fn RoundRect(hdc: HDC, left: i32, top: i32, right: i32, bottom: i32, width: i32, height: i32) -> i32;
    fn SetTextColor(hdc: HDC, color: u32) -> u32;
    fn SetBkColor(hdc: HDC, color: u32) -> u32;
    fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    fn CreateFontW(
        cHeight: i32,
        cWidth: i32,
        cEscapement: i32,
        cOrientation: i32,
        cWeight: i32,
        bItalic: u32,
        bUnderline: u32,
        bStrikeOut: u32,
        iCharSet: u32,
        iOutPrecision: u32,
        iClipPrecision: u32,
        iQuality: u32,
        iPitchAndFamily: u32,
        pszFaceName: *const u16,
    ) -> HFONT;
}

#[link(name = "comctl32")]
unsafe extern "system" {
    fn InitCommonControlsEx(picce: *const u64) -> i32;
}

#[link(name = "comdlg32")]
unsafe extern "system" {
    fn GetOpenFileNameW(lpofn: *mut OPENFILENAMEW) -> i32;
}

#[link(name = "shell32")]
unsafe extern "system" {
    fn ShellExecuteW(
        hwnd: HWND,
        lpOperation: *const u16,
        lpFile: *const u16,
        lpParameters: *const u16,
        lpDirectory: *const u16,
        nShowCmd: i32,
    ) -> isize;
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

struct AppState {
    dpi: i32,
    ports: Vec<PortTarget>,
    selected_idx: Option<usize>,
    is_installing: bool,
    status_color: u32,
    br_bg: HBRUSH,
    br_card: HBRUSH,
    br_accent: HBRUSH,
    br_accent_dark: HBRUSH,
    pen_border: HPEN,
    font_title: HFONT,
    font_bold: HFONT,
    font_body: HFONT,
    font_mono: HFONT,
}

thread_local! {
    static STATE: RefCell<Option<AppState>> = const { RefCell::new(None) };
}

fn px(v: i32, dpi: i32) -> i32 {
    unsafe { MulDiv(v, dpi, 96) }
}

fn make_font(dpi: i32, pt: i32, weight: i32, face: &str) -> HFONT {
    let height = -px(pt, dpi);
    let f = wide(face);
    unsafe {
        CreateFontW(
            height,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            1, // DEFAULT_CHARSET
            0,
            0,
            5, // CLEARTYPE_QUALITY
            0,
            f.as_ptr(),
        )
    }
}

fn create_ctrl(
    parent: HWND,
    class: &str,
    text: &str,
    style: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    id: isize,
    font: HFONT,
    dpi: i32,
) -> HWND {
    let cls = wide(class);
    let txt = wide(text);
    unsafe {
        let h = CreateWindowExW(
            0,
            cls.as_ptr(),
            txt.as_ptr(),
            WS_CHILD | WS_VISIBLE | style,
            px(x, dpi),
            px(y, dpi),
            px(w, dpi),
            px(h, dpi),
            parent,
            id as *mut c_void,
            GetModuleHandleW(ptr::null()),
            ptr::null_mut(),
        );
        if !h.is_null() && !font.is_null() {
            SendMessageW(h, WM_SETFONT, font as usize, 1);
        }
        h
    }
}

fn msgbox(hwnd: HWND, title: &str, body: &str, flags: u32) -> i32 {
    let t = wide(title);
    let b = wide(body);
    unsafe { MessageBoxW(hwnd, b.as_ptr(), t.as_ptr(), flags) }
}

fn set_log_text(hwnd: HWND, text: &str) {
    let w = wide(text);
    unsafe {
        let h = GetDlgItem(hwnd, ID_EDIT_LOG as i32);
        SetWindowTextW(h, w.as_ptr());
    }
}

fn refresh_ui_selection(hwnd: HWND) {
    let ui_data: Option<(String, bool, bool)> = STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let st = guard.as_mut()?;

        if let Some(idx) = st.selected_idx.and_then(|i| st.ports.get(i)) {
            let dll_ok = idx.dll_path().is_file();
            let tsv_n = idx.tsv_count();
            let (status_txt, col) = if dll_ok && tsv_n == 7 {
                (
                    format!(
                        "Port: {}  |  Status: INSTALAT ({}/7 fisiere RO + {})",
                        idx.variant.display_name(),
                        tsv_n,
                        idx.dll_name
                    ),
                    COL_OK,
                )
            } else if dll_ok && tsv_n > 0 {
                (
                    format!(
                        "Port: {}  |  Status: INSTALAT SELECTIV ({}/7 categorii RO + {})",
                        idx.variant.display_name(),
                        tsv_n,
                        idx.dll_name
                    ),
                    COL_OK,
                )
            } else if dll_ok || tsv_n > 0 {
                (
                    format!(
                        "Port: {}  |  Status: INCOMPLET ({}/7 fisiere RO, DLL {})",
                        idx.variant.display_name(),
                        tsv_n,
                        if dll_ok { "OK" } else { "LIPSESTE" }
                    ),
                    if !dll_ok { COL_ERR } else { COL_WARN },
                )
            } else {
                (
                    format!(
                        "Port: {}  |  Status: NEINSTALAT (gata de instalare)",
                        idx.variant.display_name()
                    ),
                    COL_ACCENT,
                )
            };
            st.status_color = col;
            Some((status_txt, true, dll_ok || tsv_n > 0))
        } else {
            st.status_color = COL_WARN;
            Some((
                "Nu a fost detectat automat niciun port. Apasa 'Alege manual (.exe)...'.".to_string(),
                false,
                false,
            ))
        }
    });

    let Some((status_txt, has_sel, can_uninstall)) = ui_data else {
        return;
    };

    unsafe {
        let status_hwnd = GetDlgItem(hwnd, ID_LBL_STATUS as i32);
        let install_hwnd = GetDlgItem(hwnd, ID_BTN_INSTALL as i32);
        let diag_hwnd = GetDlgItem(hwnd, ID_BTN_DIAG as i32);
        let uninst_hwnd = GetDlgItem(hwnd, ID_BTN_UNINSTALL as i32);
        let sw = wide(&status_txt);
        SetWindowTextW(status_hwnd, sw.as_ptr());
        EnableWindow(install_hwnd, if has_sel { 1 } else { 0 });
        EnableWindow(diag_hwnd, if has_sel { 1 } else { 0 });
        EnableWindow(uninst_hwnd, if can_uninstall { 1 } else { 0 });
        InvalidateRect(status_hwnd, ptr::null(), 1);
    }
}

fn populate_ports_list(hwnd: HWND, new_ports: Vec<PortTarget>, select_root: Option<&PathBuf>) {
    let list_info: Option<(Vec<String>, Option<usize>, usize)> = STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let st = guard.as_mut()?;
        st.ports = new_ports;

        let mut labels = Vec::with_capacity(st.ports.len());
        let mut pick_idx = None;
        for (i, p) in st.ports.iter().enumerate() {
            let tag = if p.is_installed() {
                "[INSTALAT RO]"
            } else {
                "[Neinstalat]"
            };
            let mode = if p.dll_name == "gta6_ro.dll" {
                "mods\\gta6_ro.dll"
            } else {
                "winmm.dll"
            };
            labels.push(format!(
                "{}  {} ({}) — {}",
                tag,
                p.variant.display_name(),
                mode,
                p.root_dir.display()
            ));
            if select_root.is_some_and(|r| r == &p.root_dir) {
                pick_idx = Some(i);
            }
        }
        if pick_idx.is_none() && !st.ports.is_empty() {
            pick_idx = Some(0);
        }
        st.selected_idx = pick_idx;
        Some((labels, pick_idx, st.ports.len()))
    });

    if let Some((labels, pick_idx, total)) = list_info {
        let list_hwnd = unsafe { GetDlgItem(hwnd, ID_LIST_PORTS as i32) };
        unsafe { SendMessageW(list_hwnd, LB_RESETCONTENT, 0, 0) };
        for label in labels {
            let lw = wide(&label);
            unsafe { SendMessageW(list_hwnd, LB_ADDSTRING, 0, lw.as_ptr() as LPARAM) };
        }
        if let Some(i) = pick_idx {
            unsafe { SendMessageW(list_hwnd, LB_SETCURSEL, i, 0) };
        }
        let all_btn = unsafe { GetDlgItem(hwnd, ID_BTN_INSTALL_ALL as i32) };
        let all_lbl = wide(&if total >= 2 {
            format!("Instaleaza / Actualizeaza in TOATE ({total})")
        } else {
            "Instaleaza in TOATE (multi-port)".to_string()
        });
        unsafe {
            SetWindowTextW(all_btn, all_lbl.as_ptr());
            EnableWindow(all_btn, if total >= 2 { 1 } else { 0 });
        }
    }

    refresh_ui_selection(hwnd);
}

fn run_scan(hwnd: HWND, initial: bool) {
    let ports = if initial {
        scan_common_ports()
    } else {
        scan_for_ports()
    };
    let count = ports.len();
    populate_ports_list(hwnd, ports, None);
    let scope_note = if initial {
        "Cautare rapida: config-uri VODKA / VIctory-Bogdy, scurtaturi Desktop & Start Menu si foldere Games."
    } else {
        "Scanare extinsa finalizata pe partitiile locale fixe."
    };
    let msg = if count == 0 {
        format!(
            "{scope_note}\r\nNu am gasit automat niciun port in aceste locatii.\r\n\
             Apasa 'Alege manual (.exe)...' si selecteaza victory-amd.exe, larp-launcher.exe, vodka.exe, vodka-continued.exe, larp.exe, clancy.exe sau MiniXS.exe (sau apasa 'Scaneaza discuri')."
        )
    } else {
        format!(
            "{scope_note}\r\nAm gasit {count} port(uri) GTA VI.\r\n\
             Selecteaza portul din lista de mai sus si apasa butonul albastru INSTALEAZA / ACTUALIZEAZA."
        )
    };
    set_log_text(hwnd, &msg);
}

fn browse_for_port(hwnd: HWND) {
    let mut file_buf = vec![0u16; 1024];
    let filter = wide(
        "Port GTA VI (*.exe;*.cmd)\0victory-amd.exe;victory.exe;VIctory-Bogdy-Launcher.exe;vodka.exe;vodka-znver5.exe;vodka-launcher.exe;vodka-continued.exe;vodka-continued-launcher.exe;GTA6-VODKA-PC.exe;GTA6-VODKA-RDNA-PC.exe;GTA6-VictoryBogdy-PC.exe;Aura Launcher.exe;aura.exe;aura.cmd;PLAY.cmd;JUGAR.cmd;larp-launcher.exe;*.exe;*.cmd\0Toate fisierele (*.*)\0*.*\0\0",
    );
    let title = wide("Selecteaza executabilul portului (ex: victory-amd.exe, vodka.exe, vodka-continued.exe, Aura Launcher.exe, PLAY.cmd)");

    let mut ofn: OPENFILENAMEW = unsafe { zeroed() };
    ofn.lStructSize = size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = hwnd;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.nFilterIndex = 1;
    ofn.lpstrFile = file_buf.as_mut_ptr();
    ofn.nMaxFile = file_buf.len() as u32;
    ofn.lpstrTitle = title.as_ptr();
    ofn.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;

    let ok = unsafe { GetOpenFileNameW(&mut ofn) };
    if ok == 0 {
        return;
    }

    let end = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
    let path_str = String::from_utf16_lossy(&file_buf[..end]);
    let picked = PathBuf::from(path_str);

    match resolve_user_selection(&picked) {
        Ok(target) => {
            let root = target.root_dir.clone();
            STATE.with(|cell| {
                let mut guard = cell.borrow_mut();
                if let Some(st) = guard.as_mut() {
                    if !st.ports.iter().any(|p| p.root_dir == root) {
                        st.ports.push(target);
                    }
                    let updated = st.ports.clone();
                    drop(guard);
                    populate_ports_list(hwnd, updated, Some(&root));
                }
            });
            set_log_text(
                hwnd,
                &format!(
                    "Port adaugat din selectia manuala: {}\r\nApasa INSTALEAZA / ACTUALIZEAZA pentru a instala traducerea.",
                    root.display()
                ),
            );
        }
        Err(err) => {
            let msg = err.to_ro_message();
            set_log_text(hwnd, &msg);
            msgbox(hwnd, "Folder incorect selectat", &msg, MB_OK | MB_ICONWARNING);
        }
    }
}

fn set_controls_busy(hwnd: HWND, busy: bool) {
    let en = if busy { 0 } else { 1 };
    let has_multi = STATE.with(|cell| cell.borrow().as_ref().is_some_and(|s| s.ports.len() >= 2));
    unsafe {
        for id in [
            ID_LIST_PORTS,
            ID_BTN_RESCAN,
            ID_BTN_BROWSE,
            ID_BTN_SEL_ALL,
            ID_BTN_SEL_SUB,
            ID_BTN_INSTALL,
            ID_BTN_DIAG,
            ID_BTN_UNINSTALL,
        ] {
            EnableWindow(GetDlgItem(hwnd, id as i32), en);
        }
        EnableWindow(
            GetDlgItem(hwnd, ID_BTN_INSTALL_ALL as i32),
            if !busy && has_multi { 1 } else { 0 },
        );
        for i in 0..TSV_CATEGORIES.len() {
            EnableWindow(GetDlgItem(hwnd, (ID_CHK_CAT_BASE + i as isize) as i32), en);
        }
        InvalidateRect(GetDlgItem(hwnd, ID_BTN_INSTALL as i32), ptr::null(), 1);
    }
}

fn apply_category_preset(hwnd: HWND, story_only: bool) {
    for (i, cat) in TSV_CATEGORIES.iter().enumerate() {
        let checked = if story_only {
            matches!(
                cat.filename,
                "06_story_subtitles.tsv" | "04_missions_gameplay.tsv"
            )
        } else {
            true
        };
        let state = if checked { BST_CHECKED } else { BST_UNCHECKED };
        unsafe {
            let cb = GetDlgItem(hwnd, (ID_CHK_CAT_BASE + i as isize) as i32);
            SendMessageW(cb, BM_SETCHECK, state, 0);
        }
    }
}

fn read_selected_categories(hwnd: HWND) -> Vec<&'static str> {
    let mut selected = Vec::new();
    for (i, cat) in TSV_CATEGORIES.iter().enumerate() {
        unsafe {
            let cb = GetDlgItem(hwnd, (ID_CHK_CAT_BASE + i as isize) as i32);
            if SendMessageW(cb, BM_GETCHECK, 0, 0) as usize == BST_CHECKED {
                selected.push(cat.filename);
            }
        }
    }
    selected
}

fn set_progress(hwnd: HWND, pct: u8) {
    unsafe {
        let p = GetDlgItem(hwnd, ID_PROG_INSTALL as i32);
        SendMessageW(p, PBM_SETPOS, pct as WPARAM, 0);
    }
}

fn do_install(hwnd: HWND) {
    let selected_files = read_selected_categories(hwnd);
    if selected_files.is_empty() {
        msgbox(
            hwnd,
            "Nicio categorie selectata",
            "Bifeaza cel putin una dintre cele 7 categorii de traducere inainte de instalare.\r\n\
             Daca vrei sa scoti complet traducerea, apasa butonul 'Dezinstaleaza'.",
            MB_OK | MB_ICONWARNING,
        );
        return;
    }

    let target = STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let st = guard.as_mut()?;
        if st.is_installing {
            return None;
        }
        let target = st.selected_idx.and_then(|i| st.ports.get(i)).cloned()?;
        st.is_installing = true;
        st.status_color = COL_ACCENT;
        Some(target)
    });
    let Some(target) = target else {
        return;
    };

    set_controls_busy(hwnd, true);
    set_progress(hwnd, 8);
    let sw = wide("Se instaleaza modul GTA6-RO... Te rugam sa astepti (2-3 secunde).");
    unsafe {
        let status_hwnd = GetDlgItem(hwnd, ID_LBL_STATUS as i32);
        SetWindowTextW(status_hwnd, sw.as_ptr());
        InvalidateRect(status_hwnd, ptr::null(), 1);
    }
    set_log_text(
        hwnd,
        &format!(
            "Se dezarhiveaza pachetul intern ({} categorii selectate)...",
            selected_files.len()
        ),
    );

    let hwnd_raw = hwnd as usize;
    std::thread::spawn(move || {
        let post_prog = |pct: u8, msg: &str| {
            let boxed = Box::into_raw(Box::new(msg.to_string())) as LPARAM;
            unsafe {
                PostMessageW(hwnd_raw as HWND, WM_INSTALL_PROGRESS, pct as WPARAM, boxed);
            }
        };

        post_prog(12, "Se dezarhiveaza pachetul intern (29 MB)...");
        let result: Result<InstallReport, String> = match payload::get_payload() {
            Ok(entries) => install_to_port_selective(&target, entries, &selected_files, |pct, msg| {
                post_prog(pct, msg);
            }),
            Err(e) => Err(e),
        };

        std::thread::sleep(std::time::Duration::from_millis(150));

        let payload_done = Box::into_raw(Box::new((target, result))) as LPARAM;
        unsafe {
            PostMessageW(hwnd_raw as HWND, WM_INSTALL_DONE, 0, payload_done);
        }
    });
}

fn do_install_all(hwnd: HWND) {
    let selected_files = read_selected_categories(hwnd);
    if selected_files.is_empty() {
        msgbox(
            hwnd,
            "Nicio categorie selectata",
            "Bifeaza cel putin una dintre cele 7 categorii de traducere inainte de instalare.",
            MB_OK | MB_ICONWARNING,
        );
        return;
    }

    let targets = STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let st = guard.as_mut()?;
        if st.is_installing || st.ports.len() < 2 {
            return None;
        }
        st.is_installing = true;
        st.status_color = COL_ACCENT;
        Some(st.ports.clone())
    });
    let Some(targets) = targets else {
        return;
    };

    set_controls_busy(hwnd, true);
    set_progress(hwnd, 5);
    let sw = wide("Se instaleaza in toate porturile detectate...");
    unsafe {
        let status_hwnd = GetDlgItem(hwnd, ID_LBL_STATUS as i32);
        SetWindowTextW(status_hwnd, sw.as_ptr());
        InvalidateRect(status_hwnd, ptr::null(), 1);
    }

    let hwnd_raw = hwnd as usize;
    std::thread::spawn(move || {
        let post_prog = |pct: u8, msg: &str| {
            let boxed = Box::into_raw(Box::new(msg.to_string())) as LPARAM;
            unsafe {
                PostMessageW(hwnd_raw as HWND, WM_INSTALL_PROGRESS, pct as WPARAM, boxed);
            }
        };

        post_prog(8, "Se dezarhiveaza pachetul intern (29 MB)...");
        let results: Result<Vec<(PortTarget, Result<InstallReport, String>)>, String> =
            match payload::get_payload() {
                Ok(entries) => {
                    let total = targets.len();
                    let mut out = Vec::with_capacity(total);
                    for (idx, t) in targets.into_iter().enumerate() {
                        let base_pct = (15 + (idx * 80) / total) as u8;
                        post_prog(
                            base_pct,
                            &format!(
                                "[{}/{}] Se instaleaza in {} ({})...",
                                idx + 1,
                                total,
                                t.variant.display_name(),
                                t.root_dir.display()
                            ),
                        );
                        let res = install_to_port_selective(&t, entries, &selected_files, |p, msg| {
                            let step = base_pct.saturating_add(((p as usize * 75) / (total * 100)) as u8);
                            post_prog(
                                step.min(95),
                                &format!(
                                    "[{}/{}] {} — {msg}",
                                    idx + 1,
                                    total,
                                    t.variant.display_name()
                                ),
                            );
                        });
                        out.push((t, res));
                    }
                    Ok(out)
                }
                Err(e) => Err(e),
            };

        let boxed = Box::into_raw(Box::new(results)) as LPARAM;
        unsafe {
            PostMessageW(hwnd_raw as HWND, WM_INSTALL_ALL_DONE, 0, boxed);
        }
    });
}

fn do_diagnose(hwnd: HWND) {
    let target = STATE.with(|cell| {
        let guard = cell.borrow();
        guard
            .as_ref()
            .and_then(|st| st.selected_idx.and_then(|i| st.ports.get(i)).cloned())
    });
    let Some(target) = target else {
        return;
    };

    let rep = diagnose_port(&target, payload::expected_dll_sha256());
    let text = format!("{}\r\n\r\n{}", rep.summary, rep.details);
    set_log_text(hwnd, &text);
    let icon = match rep.overall {
        CheckLevel::Ok => MB_ICONINFORMATION,
        CheckLevel::Warn => MB_ICONWARNING,
        CheckLevel::Error => MB_ICONERROR,
    };
    msgbox(hwnd, "Raport Diagnoza GTA6-RO", &text, MB_OK | icon);
}

fn do_uninstall(hwnd: HWND) {
    let target = STATE.with(|cell| {
        let guard = cell.borrow();
        guard
            .as_ref()
            .and_then(|st| st.selected_idx.and_then(|i| st.ports.get(i)).cloned())
    });
    let Some(target) = target else {
        return;
    };

    let q = format!(
        "Sigur vrei sa dezinstalezi traducerea GTA6-RO din:\r\n{}\r\n\r\n(Salvarile si fisierele jocului NU vor fi sterse.)",
        target.root_dir.display()
    );
    if msgbox(hwnd, "Confirmare dezinstalare", &q, MB_YESNO | MB_ICONWARNING) != IDYES {
        return;
    }

    match uninstall_from_port(&target) {
        Ok(info) => {
            let updated_ports = STATE.with(|cell| cell.borrow().as_ref().map(|s| s.ports.clone()).unwrap_or_default());
            populate_ports_list(hwnd, updated_ports, Some(&target.root_dir));
            set_log_text(hwnd, &format!("Dezinstalare completa:\r\n{info}"));
        }
        Err(err) => {
            set_log_text(hwnd, &err);
            msgbox(hwnd, "Eroare la dezinstalare", &err, MB_OK | MB_ICONERROR);
        }
    }
}

fn open_url(hwnd: HWND, url: &str) {
    let op = wide("open");
    let u = wide(url);
    unsafe {
        ShellExecuteW(hwnd, op.as_ptr(), u.as_ptr(), ptr::null(), ptr::null(), SW_SHOW);
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_CREATE => {
            let dpi = unsafe { GetDpiForSystem() as i32 }.max(96);
            let br_bg = unsafe { CreateSolidBrush(COL_BG_WINDOW) };
            let br_card = unsafe { CreateSolidBrush(COL_BG_CARD) };
            let br_accent = unsafe { CreateSolidBrush(COL_ACCENT) };
            let br_accent_dark = unsafe { CreateSolidBrush(COL_ACCENT_DARK) };
            let pen_border = unsafe { CreatePen(PS_SOLID, 1, COL_BORDER) };
            let font_title = make_font(dpi, 18, 700, "Segoe UI");
            let font_bold = make_font(dpi, 13, 600, "Segoe UI");
            let font_body = make_font(dpi, 12, 400, "Segoe UI");
            let font_mono = make_font(dpi, 12, 400, "Consolas");

            // Header labels
            create_ctrl(
                hwnd,
                "STATIC",
                "GTA VI in Limba Romana (v1.36)",
                SS_NOPREFIX,
                24,
                16,
                520,
                24,
                ID_LBL_TITLE,
                font_title,
                dpi,
            );
            create_ctrl(
                hwnd,
                "STATIC",
                "Instalator automat, update si diagnoza  •  572.131 texte offline  •  100% Gratuit (paypal.me/5imy)",
                0,
                24,
                42,
                660,
                18,
                ID_LBL_SUB,
                font_body,
                dpi,
            );

            // Section 1: Port list card area
            create_ctrl(
                hwnd,
                "STATIC",
                "1. Selecteaza portul GTA VI detectat pe PC:",
                0,
                24,
                84,
                420,
                20,
                ID_LBL_SEC1,
                font_bold,
                dpi,
            );
            create_ctrl(
                hwnd,
                "LISTBOX",
                "",
                WS_BORDER | WS_VSCROLL | WS_TABSTOP | LBS_NOTIFY | LBS_NOINTEGRALHEIGHT,
                24,
                108,
                668,
                96,
                ID_LIST_PORTS,
                font_body,
                dpi,
            );
            create_ctrl(
                hwnd,
                "BUTTON",
                "Scaneaza discuri",
                WS_TABSTOP | BS_PUSHBUTTON,
                24,
                210,
                150,
                30,
                ID_BTN_RESCAN,
                font_body,
                dpi,
            );
            create_ctrl(
                hwnd,
                "BUTTON",
                "Alege manual (.exe)...",
                WS_TABSTOP | BS_PUSHBUTTON,
                184,
                210,
                185,
                30,
                ID_BTN_BROWSE,
                font_body,
                dpi,
            );
            create_ctrl(
                hwnd,
                "BUTTON",
                "Instaleaza in TOATE (multi-port)",
                WS_TABSTOP | BS_PUSHBUTTON,
                380,
                210,
                312,
                30,
                ID_BTN_INSTALL_ALL,
                font_body,
                dpi,
            );

            // Section 2: Selective 7 TSV categories
            create_ctrl(
                hwnd,
                "STATIC",
                "2. Alege ce sa fie tradus in romana (debifeaza ce vrei in engleza):",
                SS_NOPREFIX,
                24,
                252,
                450,
                20,
                ID_LBL_SEC_CATS,
                font_bold,
                dpi,
            );
            create_ctrl(
                hwnd,
                "BUTTON",
                "Toate (7/7)",
                WS_TABSTOP | BS_PUSHBUTTON,
                482,
                248,
                92,
                24,
                ID_BTN_SEL_ALL,
                font_body,
                dpi,
            );
            create_ctrl(
                hwnd,
                "BUTTON",
                "Doar Poveste",
                WS_TABSTOP | BS_PUSHBUTTON,
                580,
                248,
                112,
                24,
                ID_BTN_SEL_SUB,
                font_body,
                dpi,
            );
            for (i, cat) in TSV_CATEGORIES.iter().enumerate() {
                let col_x = if i < 4 { 28 } else { 368 };
                let row_y = 276 + ((i % 4) as i32) * 23;
                let cb = create_ctrl(
                    hwnd,
                    "BUTTON",
                    cat.label,
                    WS_TABSTOP | BS_AUTOCHECKBOX,
                    col_x,
                    row_y,
                    328,
                    20,
                    ID_CHK_CAT_BASE + i as isize,
                    font_body,
                    dpi,
                );
                unsafe { SendMessageW(cb, BM_SETCHECK, BST_CHECKED, 0) };
            }

            // Section 3: Status & Action buttons
            create_ctrl(
                hwnd,
                "STATIC",
                "Se cauta porturile...",
                0,
                24,
                376,
                668,
                20,
                ID_LBL_STATUS,
                font_bold,
                dpi,
            );
            create_ctrl(
                hwnd,
                "BUTTON",
                "INSTALEAZA / ACTUALIZEAZA",
                WS_TABSTOP | BS_OWNERDRAW,
                24,
                402,
                260,
                40,
                ID_BTN_INSTALL,
                font_bold,
                dpi,
            );
            create_ctrl(
                hwnd,
                "BUTTON",
                "Diagnoza (De ce nu merge?)",
                WS_TABSTOP | BS_PUSHBUTTON,
                296,
                402,
                215,
                40,
                ID_BTN_DIAG,
                font_body,
                dpi,
            );
            create_ctrl(
                hwnd,
                "BUTTON",
                "Dezinstaleaza",
                WS_TABSTOP | BS_PUSHBUTTON,
                523,
                402,
                169,
                40,
                ID_BTN_UNINSTALL,
                font_body,
                dpi,
            );

            // Progress bar + Section 4: Detailed log / report
            let prog = create_ctrl(
                hwnd,
                "msctls_progress32",
                "",
                0,
                24,
                448,
                668,
                14,
                ID_PROG_INSTALL,
                ptr::null_mut(),
                dpi,
            );
            unsafe {
                SendMessageW(prog, PBM_SETRANGE, 0, (100isize) << 16);
                SendMessageW(prog, PBM_SETPOS, 0, 0);
            }
            create_ctrl(
                hwnd,
                "STATIC",
                "3. Jurnal & Detalii Diagnoza:",
                SS_NOPREFIX,
                24,
                470,
                320,
                20,
                ID_LBL_SEC2,
                font_bold,
                dpi,
            );
            create_ctrl(
                hwnd,
                "EDIT",
                "",
                WS_BORDER | WS_VSCROLL | ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL,
                24,
                494,
                668,
                114,
                ID_EDIT_LOG,
                font_mono,
                dpi,
            );

            // Footer buttons
            create_ctrl(
                hwnd,
                "BUTTON",
                "TikTok @cipriansimi (Suport)",
                WS_TABSTOP | BS_PUSHBUTTON,
                24,
                628,
                216,
                30,
                ID_BTN_TIKTOK,
                font_body,
                dpi,
            );
            create_ctrl(
                hwnd,
                "BUTTON",
                "GitHub Releases (Versiuni noi)",
                WS_TABSTOP | BS_PUSHBUTTON,
                248,
                628,
                214,
                30,
                ID_BTN_GITHUB,
                font_body,
                dpi,
            );
            create_ctrl(
                hwnd,
                "BUTTON",
                "Sustine Proiectul (PayPal)",
                WS_TABSTOP | BS_PUSHBUTTON,
                470,
                628,
                222,
                30,
                ID_BTN_DONATE,
                font_body,
                dpi,
            );

            STATE.with(|cell| {
                *cell.borrow_mut() = Some(AppState {
                    dpi,
                    ports: Vec::new(),
                    selected_idx: None,
                    is_installing: false,
                    status_color: COL_TEXT_PRIMARY,
                    br_bg,
                    br_card,
                    br_accent,
                    br_accent_dark,
                    pen_border,
                    font_title,
                    font_bold,
                    font_body,
                    font_mono,
                });
            });

            run_scan(hwnd, true);
            0
        }
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = unsafe { zeroed() };
            let hdc = unsafe { BeginPaint(hwnd, &mut ps) };
            STATE.with(|cell| {
                if let Some(st) = cell.borrow().as_ref() {
                    let dpi = st.dpi;
                    // Top white header strip
                    let header_rc = RECT {
                        left: 0,
                        top: 0,
                        right: px(720, dpi),
                        bottom: px(72, dpi),
                    };
                    unsafe { FillRect(hdc, &header_rc, st.br_card) };

                    // Subtle border below header + card behind buttons
                    let old_pen = unsafe { SelectObject(hdc, st.pen_border) };
                    let old_br = unsafe { SelectObject(hdc, st.br_card) };
                    unsafe {
                        RoundRect(
                            hdc,
                            px(14, dpi),
                            px(78, dpi),
                            px(702, dpi),
                            px(618, dpi),
                            px(8, dpi),
                            px(8, dpi),
                        );
                        SelectObject(hdc, old_br);
                        SelectObject(hdc, old_pen);
                    }
                }
            });
            unsafe { EndPaint(hwnd, &ps) };
            0
        }
        WM_DRAWITEM => {
            let dis = unsafe { &*(lparam as *const DRAWITEMSTRUCT) };
            if dis.CtlID == ID_BTN_INSTALL as u32 {
                STATE.with(|cell| {
                    if let Some(st) = cell.borrow().as_ref() {
                        let pressed = (dis.itemState & 0x0001) != 0;
                        let disabled = (dis.itemState & 0x0004) != 0;
                        let fill_br = if disabled {
                            unsafe { CreateSolidBrush(rgb(148, 163, 184)) }
                        } else if pressed {
                            st.br_accent_dark
                        } else {
                            st.br_accent
                        };
                        let mut rc = RECT {
                            left: dis.rcItem.left,
                            top: dis.rcItem.top,
                            right: dis.rcItem.right,
                            bottom: dis.rcItem.bottom,
                        };
                        let pen = unsafe { CreatePen(PS_SOLID, 1, COL_ACCENT_DARK) };
                        let old_pen = unsafe { SelectObject(dis.hDC, pen) };
                        let old_br = unsafe { SelectObject(dis.hDC, fill_br) };
                        unsafe {
                            RoundRect(dis.hDC, rc.left, rc.top, rc.right, rc.bottom, 8, 8);
                            SetBkMode(dis.hDC, TRANSPARENT);
                            SetTextColor(dis.hDC, rgb(255, 255, 255));
                            let old_f = SelectObject(dis.hDC, st.font_bold);
                            let is_busy = st.is_installing;
                            let txt = wide(if is_busy {
                                "SE INSTALEAZA..."
                            } else {
                                "INSTALEAZA / ACTUALIZEAZA"
                            });
                            DrawTextW(
                                dis.hDC,
                                txt.as_ptr(),
                                -1,
                                &mut rc,
                                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                            );
                            SelectObject(dis.hDC, old_f);
                            SelectObject(dis.hDC, old_br);
                            SelectObject(dis.hDC, old_pen);
                            DeleteObject(pen);
                            if disabled {
                                DeleteObject(fill_br);
                            }
                        }
                    }
                });
                return 1;
            }
            0
        }
        WM_CTLCOLORSTATIC => {
            let hdc = wparam as HDC;
            let ctrl = lparam as HWND;
            let mut result: LRESULT = 0;
            STATE.with(|cell| {
                if let Some(st) = cell.borrow().as_ref() {
                    let is_header = unsafe {
                        ctrl == GetDlgItem(hwnd, ID_LBL_TITLE as i32)
                            || ctrl == GetDlgItem(hwnd, ID_LBL_SUB as i32)
                    };
                    let is_status = unsafe { ctrl == GetDlgItem(hwnd, ID_LBL_STATUS as i32) };
                    let is_sub = unsafe { ctrl == GetDlgItem(hwnd, ID_LBL_SUB as i32) };
                    let col = if is_status {
                        st.status_color
                    } else if is_sub {
                        COL_TEXT_MUTED
                    } else {
                        COL_TEXT_PRIMARY
                    };
                    unsafe {
                        SetTextColor(hdc, col);
                        SetBkColor(hdc, COL_BG_CARD);
                    }
                    let _ = is_header;
                    result = st.br_card as LRESULT;
                }
            });
            result
        }
        WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX | WM_CTLCOLORBTN => {
            let hdc = wparam as HDC;
            let mut result: LRESULT = 0;
            STATE.with(|cell| {
                if let Some(st) = cell.borrow().as_ref() {
                    unsafe {
                        SetTextColor(hdc, COL_TEXT_PRIMARY);
                        SetBkColor(hdc, COL_BG_CARD);
                    }
                    result = st.br_card as LRESULT;
                }
            });
            result
        }
        WM_COMMAND => {
            let id = (wparam & 0xFFFF) as isize;
            let code = ((wparam >> 16) & 0xFFFF) as u16;
            match (id, code) {
                (ID_LIST_PORTS, LBN_SELCHANGE) => {
                    let list_hwnd = unsafe { GetDlgItem(hwnd, ID_LIST_PORTS as i32) };
                    let sel = unsafe { SendMessageW(list_hwnd, LB_GETCURSEL, 0, 0) };
                    STATE.with(|cell| {
                        if let Some(st) = cell.borrow_mut().as_mut() {
                            st.selected_idx = if sel >= 0 { Some(sel as usize) } else { None };
                        }
                    });
                    refresh_ui_selection(hwnd);
                }
                (ID_BTN_RESCAN, BN_CLICKED) => run_scan(hwnd, false),
                (ID_BTN_BROWSE, BN_CLICKED) => browse_for_port(hwnd),
                (ID_BTN_SEL_ALL, BN_CLICKED) => apply_category_preset(hwnd, false),
                (ID_BTN_SEL_SUB, BN_CLICKED) => apply_category_preset(hwnd, true),
                (ID_BTN_INSTALL, BN_CLICKED) => do_install(hwnd),
                (ID_BTN_INSTALL_ALL, BN_CLICKED) => do_install_all(hwnd),
                (ID_BTN_DIAG, BN_CLICKED) => do_diagnose(hwnd),
                (ID_BTN_UNINSTALL, BN_CLICKED) => do_uninstall(hwnd),
                (ID_BTN_TIKTOK, BN_CLICKED) => open_url(hwnd, "https://www.tiktok.com/@cipriansimi"),
                (ID_BTN_GITHUB, BN_CLICKED) => {
                    open_url(hwnd, "https://github.com/cipriansimion2584-cmyk/gta6-ro/releases/latest")
                }
                (ID_BTN_DONATE, BN_CLICKED) => open_url(hwnd, "https://paypal.me/5imy"),
                _ => {}
            }
            0
        }
        WM_INSTALL_PROGRESS => {
            let pct = (wparam & 0xFF) as u8;
            let msg = unsafe { Box::from_raw(lparam as *mut String) };
            set_progress(hwnd, pct);
            set_log_text(hwnd, &msg);
            0
        }
        WM_INSTALL_DONE => {
            let boxed = unsafe { Box::from_raw(lparam as *mut (PortTarget, Result<InstallReport, String>)) };
            let (target, result) = *boxed;

            STATE.with(|cell| {
                if let Some(st) = cell.borrow_mut().as_mut() {
                    st.is_installing = false;
                }
            });
            set_controls_busy(hwnd, false);

            match result {
                Ok(rep) => {
                    set_progress(hwnd, 100);
                    let updated_ports = STATE.with(|cell| {
                        cell.borrow().as_ref().map(|s| s.ports.clone()).unwrap_or_default()
                    });
                    populate_ports_list(hwnd, updated_ports, Some(&target.root_dir));

                    if rep.defender_blocked {
                        STATE.with(|cell| {
                            if let Some(st) = cell.borrow_mut().as_mut() {
                                st.status_color = COL_ERR;
                            }
                        });
                        let sw = wide("ATENTIE: Antivirusul a blocat DLL-ul! Vezi instructiunile.");
                        unsafe {
                            let st_h = GetDlgItem(hwnd, ID_LBL_STATUS as i32);
                            SetWindowTextW(st_h, sw.as_ptr());
                            InvalidateRect(st_h, ptr::null(), 1);
                        }
                        let alert = format!(
                            "ATENTIE — FISIER DLL BLOCAT DE SECURITATE!\r\n\r\n\
                             Fisierul {} nu a mai putut fi verificat dupa copiere (posibil blocat de antivirus).\r\n\
                             Au fost copiate {}/7 fisiere TSV, dar fara DLL jocul va ramane in engleza.\r\n\r\n\
                             Ce sa faci in siguranta:\r\n\
                             1. Deschide Windows Security -> Protection history si noteaza numele exact al detectiei.\r\n\
                             2. Verifica hash-ul SHA-256 al release-ului pe GitHub (cipriansimion2584-cmyk/gta6-ro).\r\n\
                             3. Daca hash-ul corespunde si este un fals pozitiv, raporteaza fisierul la microsoft.com/wdsi/filesubmission\r\n\
                                (NU dezactiva antivirusul si NU adauga excluderi generale). Vezi SECURITY_AND_ANTIVIRUS_REMEDIATION.md.",
                            rep.dll_path.display(),
                            rep.tsv_written
                        );
                        set_log_text(hwnd, &alert);
                        msgbox(
                            hwnd,
                            "Actiune necesara: Antivirus",
                            &alert,
                            MB_OK | MB_ICONWARNING | MB_SETFOREGROUND | MB_TOPMOST,
                        );
                    } else {
                        STATE.with(|cell| {
                            if let Some(st) = cell.borrow_mut().as_mut() {
                                st.status_color = COL_OK;
                            }
                        });
                        let sw = wide(&format!(
                            "GATA! INSTALARE REUSITA pentru {} — Poti porni jocul!",
                            rep.variant.display_name()
                        ));
                        unsafe {
                            let st_h = GetDlgItem(hwnd, ID_LBL_STATUS as i32);
                            SetWindowTextW(st_h, sw.as_ptr());
                            InvalidateRect(st_h, ptr::null(), 1);
                        }
                        let ini_note = if rep.ini_preserved {
                            "Configuratia tr_yama.ini existenta a fost pastrata."
                        } else {
                            "Configuratia implicita tr_yama.ini a fost instalata."
                        };
                        let mig_note = if rep.migrated_legacy {
                            "\r\n• Migrare curata: vechiul winmm.dll / tr_yama din radacina a fost curatat -> activ pe mods\\."
                        } else {
                            ""
                        };
                        let ok_msg = format!(
                            "INSTALARE REUSITA! (100%)\r\n\r\n\
                             • Port: {}\r\n\
                             • DLL verificat (SHA-256): {}\r\n\
                             • Traduceri active ({}/7 categorii): {}\r\n\
                             • Folder traduceri: {}\r\n\
                             • {}{}\r\n\
                             • Salvarile jocului nu au fost atinse.\r\n\r\n\
                             PAS URMATOR:\r\n{}",
                            rep.variant.display_name(),
                            rep.dll_path.display(),
                            rep.tsv_written,
                            rep.active_labels.join(", "),
                            rep.tr_dir.display(),
                            ini_note,
                            mig_note,
                            rep.note
                        );
                        set_log_text(hwnd, &ok_msg);
                        msgbox(
                            hwnd,
                            "GATA — GTA VI in Limba Romana",
                            &ok_msg,
                            MB_OK | MB_ICONINFORMATION | MB_SETFOREGROUND | MB_TOPMOST,
                        );
                    }
                }
                Err(err) => {
                    set_progress(hwnd, 0);
                    refresh_ui_selection(hwnd);
                    set_log_text(hwnd, &err);
                    msgbox(
                        hwnd,
                        "Eroare la instalare",
                        &err,
                        MB_OK | MB_ICONERROR | MB_SETFOREGROUND | MB_TOPMOST,
                    );
                }
            }
            0
        }
        WM_INSTALL_ALL_DONE => {
            let boxed = unsafe {
                Box::from_raw(
                    lparam as *mut Result<Vec<(PortTarget, Result<InstallReport, String>)>, String>,
                )
            };
            STATE.with(|cell| {
                if let Some(st) = cell.borrow_mut().as_mut() {
                    st.is_installing = false;
                }
            });
            set_controls_busy(hwnd, false);

            match *boxed {
                Ok(items) => {
                    set_progress(hwnd, 100);
                    let updated_ports = STATE.with(|cell| {
                        cell.borrow().as_ref().map(|s| s.ports.clone()).unwrap_or_default()
                    });
                    populate_ports_list(hwnd, updated_ports, None);

                    let mut ok_cnt = 0usize;
                    let mut err_cnt = 0usize;
                    let mut lines = Vec::new();
                    for (t, r) in items {
                        match r {
                            Ok(rep) => {
                                if rep.defender_blocked {
                                    err_cnt += 1;
                                    lines.push(format!(
                                        "[AV BLOCAT] {} — {} (verifica Windows Security -> Protection history)",
                                        t.variant.display_name(),
                                        rep.dll_path.display()
                                    ));
                                } else {
                                    ok_cnt += 1;
                                    let mig = if rep.migrated_legacy { " + migrat curat la mods\\" } else { "" };
                                    lines.push(format!(
                                        "[OK] {} — {} ({}/7){mig}",
                                        t.variant.display_name(),
                                        rep.dll_path.display(),
                                        rep.tsv_written
                                    ));
                                }
                            }
                            Err(e) => {
                                err_cnt += 1;
                                lines.push(format!(
                                    "[EROARE] {} — {}",
                                    t.variant.display_name(),
                                    e.replace("\r\n", " ")
                                ));
                            }
                        }
                    }

                    STATE.with(|cell| {
                        if let Some(st) = cell.borrow_mut().as_mut() {
                            st.status_color = if err_cnt == 0 { COL_OK } else { COL_WARN };
                        }
                    });
                    let sw = wide(&format!(
                        "Actualizare multi-port finalizata: {ok_cnt} reusite, {err_cnt} erori."
                    ));
                    unsafe {
                        let st_h = GetDlgItem(hwnd, ID_LBL_STATUS as i32);
                        SetWindowTextW(st_h, sw.as_ptr());
                        InvalidateRect(st_h, ptr::null(), 1);
                    }
                    let summary = format!(
                        "ACTUALIZARE TOATE PORTURILE: {ok_cnt} OK, {err_cnt} erori\r\n\r\n{}\r\n\r\n\
                         (Salvarile jocului nu au fost atinse. Multumim pentru sustinere: paypal.me/5imy)",
                        lines.join("\r\n")
                    );
                    set_log_text(hwnd, &summary);
                    msgbox(
                        hwnd,
                        "Rezultat Instalare Multi-Port",
                        &summary,
                        MB_OK
                            | if err_cnt == 0 {
                                MB_ICONINFORMATION
                            } else {
                                MB_ICONWARNING
                            }
                            | MB_SETFOREGROUND
                            | MB_TOPMOST,
                    );
                }
                Err(err) => {
                    set_progress(hwnd, 0);
                    refresh_ui_selection(hwnd);
                    set_log_text(hwnd, &err);
                    msgbox(
                        hwnd,
                        "Eroare la instalare multi-port",
                        &err,
                        MB_OK | MB_ICONERROR | MB_SETFOREGROUND | MB_TOPMOST,
                    );
                }
            }
            0
        }
        WM_CLOSE => {
            let busy = STATE.with(|cell| cell.borrow().as_ref().is_some_and(|s| s.is_installing));
            if busy {
                msgbox(
                    hwnd,
                    "Instalare in curs",
                    "Instalarea este aproape gata (mai dureaza 1-2 secunde).\r\nTe rugam sa astepti mesajul de confirmare!",
                    MB_OK | MB_ICONINFORMATION | MB_SETFOREGROUND,
                );
                return 0;
            }
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        WM_DESTROY => {
            STATE.with(|cell| {
                if let Some(st) = cell.borrow_mut().take() {
                    unsafe {
                        DeleteObject(st.br_bg);
                        DeleteObject(st.br_card);
                        DeleteObject(st.br_accent);
                        DeleteObject(st.br_accent_dark);
                        DeleteObject(st.pen_border);
                        DeleteObject(st.font_title);
                        DeleteObject(st.font_bold);
                        DeleteObject(st.font_body);
                        DeleteObject(st.font_mono);
                    }
                }
            });
            unsafe { PostQuitMessage(0) };
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

pub fn run_gui() {
    unsafe {
        // INITCOMMONCONTROLSEX { dwSize: 8, dwICC: ICC_STANDARD_CLASSES (0x4000) | ICC_WIN95_CLASSES (0xFF) }
        let icc: u64 = 8u64 | (0x40FFu64 << 32);
        InitCommonControlsEx(&icc);

        let hinst = GetModuleHandleW(ptr::null());
        let cls_name = wide("GTA6ROSetupLightWnd");
        let br_bg = CreateSolidBrush(COL_BG_WINDOW);

        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: wnd_proc,
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: ptr::null_mut(),
            hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW as *const u16),
            hbrBackground: br_bg,
            lpszMenuName: ptr::null(),
            lpszClassName: cls_name.as_ptr(),
            hIconSm: ptr::null_mut(),
        };
        RegisterClassExW(&wc);

        let dpi = (GetDpiForSystem() as i32).max(96);
        let w = px(732, dpi);
        let h = px(708, dpi);
        let sw = GetSystemMetrics(0);
        let sh = GetSystemMetrics(1);
        let x = ((sw - w) / 2).max(0);
        let y = ((sh - h) / 2).max(0);

        let title = wide("GTA VI in Limba Romana (GTA6-RO) — Instalator v1.36");
        let hwnd = CreateWindowExW(
            0,
            cls_name.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
            x,
            y,
            w,
            h,
            ptr::null_mut(),
            ptr::null_mut(),
            hinst,
            ptr::null_mut(),
        );
        if hwnd.is_null() {
            return;
        }
        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
