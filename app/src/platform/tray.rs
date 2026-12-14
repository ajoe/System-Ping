//! A tray icon in the notification area.
//!
//! Windows has one ready-made home for this: the notification area of the taskbar.
//! The icon is a plain Win32 thing — `Shell_NotifyIconW` in shell32 puts it there,
//! a message-only window on its own thread answers the clicks — no tray crate needed.
//! Linux and macOS each have their own mechanism, and both also differ between desktop
//! environments in whether one is honoured at all; shipping a half-working icon would
//! be worse than not offering the switch, so on those systems this says "not possible"
//! and the settings screen shows why instead of a checkbox that quietly does nothing.
//!
//! The tray runs on its own thread: the window, its message loop and the icon all
//! belong to that thread, and the app never blocks on any of it. What the app gets
//! back is a handle whose atomics the tray thread writes into; [`crate::app`] polls
//! them every frame and turns them into window commands (show the window, close the
//! app). Teardown goes the other way: the app sets a stop flag, nudges the tray
//! window with one posted message and joins the thread.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Whether this system can host a tray icon at all. The settings screen uses this to
/// explain a "no" instead of showing a switch that cannot be satisfied.
pub fn is_supported() -> bool {
    cfg!(windows)
}

/// The handle the app holds while a tray icon is running. Every field is a shared
/// atomic: the tray thread writes into it and the app reads from it, both through
/// the same `Arc`. The thread handle is joined once, on teardown.
pub struct TrayHandle {
    /// `0` until the tray thread has created its window; then the window handle.
    hwnd: Arc<std::sync::atomic::AtomicUsize>,
    /// Set by the app at exit, before it nudges the tray window. The tray thread
    /// checks it before entering its message loop, so a window that never came up
    /// does not keep the join waiting.
    stop: Arc<AtomicBool>,
    /// Left click, or the menu's "show window" entry.
    restore: Arc<AtomicBool>,
    /// The menu's "quit" entry.
    quit: Arc<AtomicBool>,
    /// The tray thread itself; joined by [`TrayHandle::shutdown`].
    thread: std::thread::JoinHandle<()>,
}

impl TrayHandle {
    /// Poll the tray for what it asked for. Returns `(restore, quit)`; each is set
    /// by the tray thread and cleared here, so a click that the app has not seen yet
    /// is never lost and never answered twice.
    pub fn take_actions(&self) -> (bool, bool) {
        (
            self.restore.swap(false, Ordering::Acquire),
            self.quit.swap(false, Ordering::Acquire),
        )
    }

    /// Ask the tray to end and wait for it to finish. The stop flag goes first, so
    /// the tray thread's own check sees it even when the nudge below misses the
    /// window; the flag and the handle are published as one ordered pair, which is
    /// what the tray thread's two checks need to not miss each other.
    pub fn shutdown(self) {
        self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
        let hwnd = self.hwnd.load(std::sync::atomic::Ordering::SeqCst);
        if hwnd != 0 {
            // `WM_APP + 2` is the tray's own shutdown message; the thread's window
            // procedure answers it with `PostQuitMessage`, which ends the message
            // loop and lets the thread tear the icon down and exit.
            #[cfg(windows)]
            unsafe {
                windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW(
                    hwnd as windows_sys::Win32::Foundation::HWND,
                    windows_sys::Win32::UI::WindowsAndMessaging::WM_APP + 2,
                    0,
                    0,
                );
            }
        }
        let _ = self.thread.join();
    }
}

/// Start the tray icon. Returns `None` where there is no tray mechanism to write
/// into. `tip` is the text the notification area shows on hover; `menu_restore` and
/// `menu_quit` label the right-click menu's two entries. All three are copied into
/// the tray thread at launch and nothing keeps them after.
pub fn spawn(tip: &str, menu_restore: &str, menu_quit: &str) -> Option<TrayHandle> {
    #[cfg(windows)]
    {
        // The icon is the one embedded by the build script (`winresource` in
        // `app/build.rs`), loaded from this process's own module by its integer
        // resource id `1`. `LR_SHARED` shares it with the rest of the process —
        // the app never has to destroy it.
        unsafe {
            let hinst = GetModuleHandleW(std::ptr::null());
            let icon = LoadImageW(
                hinst,
                1usize as PCWSTR,
                IMAGE_ICON,
                0,
                0,
                LR_DEFAULTSIZE | LR_SHARED,
            );
            if icon.is_null() {
                return None;
            }
            Some(spawn_inner(SendIcon(icon), tip, menu_restore, menu_quit))
        }
    }

    #[cfg(not(windows))]
    {
        let _ = (tip, menu_restore, menu_quit);
        None
    }
}

#[cfg(windows)]
use windows_sys::core::PCWSTR;
#[cfg(windows)]
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
#[cfg(windows)]
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
#[cfg(windows)]
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
};
#[cfg(windows)]
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    DispatchMessageW, GetCursorPos, GetMessageW, GetWindowLongPtrW, LoadImageW, PostQuitMessage,
    RegisterClassExW, SetForegroundWindow, SetWindowLongPtrW, TrackPopupMenu, TranslateMessage,
    UnregisterClassW, GWLP_USERDATA, HICON, HWND_MESSAGE, IMAGE_ICON, LR_DEFAULTSIZE, LR_SHARED,
    MF_STRING, MSG, TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_APP, WM_LBUTTONUP, WM_RBUTTONUP,
    WNDCLASSEXW,
};

/// An icon handle on its way to the tray thread. A Win32 handle is just a number
/// naming a process-wide resource — the icon was loaded with `LR_SHARED`, so it
/// lives as long as the process does. Moving the number between threads is safe;
/// only the tray thread ever uses or destroys the icon itself.
#[cfg(windows)]
struct SendIcon(HICON);
#[cfg(windows)]
unsafe impl Send for SendIcon {}

/// Everything the tray thread owns at startup, bundled so the thread function's
/// signature stays short: the icon handle, the window class name, and the three
/// strings it shows — the tooltip and the two menu labels — already widened to
/// UTF-16. All of it is moved into the thread and lives only there.
#[cfg(windows)]
struct TraySetup {
    icon: SendIcon,
    class_name: String,
    tip: Vec<u16>,
    menu_restore: Vec<u16>,
    menu_quit: Vec<u16>,
}

/// Everything the tray thread needs that the window procedure cannot reach on its
/// own: the two atomics it writes clicks into, and the two menu labels it shows.
/// Allocated once per tray, hung on the window as user data, and the window
/// procedure reads it back on every message.
#[cfg(windows)]
struct TrayData {
    restore: Arc<AtomicBool>,
    quit: Arc<AtomicBool>,
    menu_restore: Vec<u16>,
    menu_quit: Vec<u16>,
}

/// The tray thread's whole job, from window to icon to message loop and back to
/// teardown. Runs on its own thread; the only things it shares with the app are the
/// atomics inside [`TrayHandle`].
#[cfg(windows)]
fn spawn_inner(icon: SendIcon, tip: &str, menu_restore: &str, menu_quit: &str) -> TrayHandle {
    // The class name carries the pid, so two runs of the app never collide on it —
    // the shell would refuse the second registration otherwise.
    let mut class_name = String::from("SystemPingTray_");
    class_name.push_str(&std::process::id().to_string());

    let (hwnd_slot, stop, restore, quit) = (
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        Arc::new(AtomicBool::new(false)),
        Arc::new(AtomicBool::new(false)),
        Arc::new(AtomicBool::new(false)),
    );

    let hwnd_slot_c = Arc::clone(&hwnd_slot);
    let stop_c = Arc::clone(&stop);
    let restore_c = Arc::clone(&restore);
    let quit_c = Arc::clone(&quit);

    // The tip and the menu labels outlive the `&str` loans `spawn` gave them, so
    // they are widened and handed to the thread as owned data, bundled with the
    // icon and the class name.
    let setup = TraySetup {
        icon,
        class_name,
        tip: wide(tip),
        menu_restore: wide(menu_restore),
        menu_quit: wide(menu_quit),
    };

    let thread = std::thread::spawn(move || {
        // SAFETY: every call inside `tray_thread` follows the Win32 contracts —
        // the window is created on this thread, the icon is added after the
        // window exists, and teardown happens on this same thread that owns both.
        unsafe { tray_thread(setup, hwnd_slot_c, stop_c, restore_c, quit_c) }
    });

    TrayHandle {
        hwnd: hwnd_slot,
        stop,
        restore,
        quit,
        thread,
    }
}

/// Everything the tray thread does, in order: register the class, create the
/// message-only window, add the icon, run the message loop, then tear everything
/// down again. A window that could not be created still tears down what it has.
#[cfg(windows)]
unsafe fn tray_thread(
    setup: TraySetup,
    hwnd_slot: Arc<std::sync::atomic::AtomicUsize>,
    stop: Arc<AtomicBool>,
    restore: Arc<AtomicBool>,
    quit: Arc<AtomicBool>,
) {
    let TraySetup {
        icon,
        class_name,
        tip,
        menu_restore,
        menu_quit,
    } = setup;
    // The icon wrapper only existed to satisfy the thread boundary; here the
    // handle is just a number again.
    let icon = icon.0;
    let hinst = GetModuleHandleW(std::ptr::null());
    let class16 = wide(&class_name);

    let mut wc = WNDCLASSEXW {
        lpfnWndProc: Some(wndproc),
        hInstance: hinst,
        lpszClassName: class16.as_ptr() as PCWSTR,
        ..Default::default()
    };
    wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
    let atom = RegisterClassExW(&wc);
    if atom == 0 {
        // Nothing to tear down; the icon was never added either.
        return;
    }

    // A message-only window: it exists for the shell to post clicks to, and it has
    // no place on screen. `HWND_MESSAGE` is the parent that says "message-only".
    let hwnd = CreateWindowExW(
        0,
        class16.as_ptr() as PCWSTR,
        std::ptr::null(),
        0,
        0,
        0,
        0,
        0,
        HWND_MESSAGE,
        std::ptr::null_mut(), // hmenu: a message-only window has none
        hinst,
        std::ptr::null(),
    );
    if hwnd.is_null() {
        UnregisterClassW(class16.as_ptr() as PCWSTR, hinst);
        return;
    }

    // Hang the atomics and the menu labels on the window, so the window procedure
    // can reach them. The data outlives the window: teardown frees it only after
    // the message loop has ended.
    let data = Box::new(TrayData {
        restore,
        quit,
        menu_restore,
        menu_quit,
    });
    SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(data) as isize);

    // The app needs the handle to nudge this window at exit; publish it before the
    // stop flag is ever read, so the pair of checks cannot miss each other.
    hwnd_slot.store(hwnd as usize, std::sync::atomic::Ordering::SeqCst);

    let mut nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        uCallbackMessage: WM_APP + 1,
        hIcon: icon,
        ..Default::default()
    };
    // The tip is copied in, truncated to what the field can hold. The struct came
    // zeroed, so the slot after the copied text is the terminator.
    let n = tip.len().min(nid.szTip.len() - 1);
    nid.szTip[..n].copy_from_slice(&tip[..n]);

    let added = Shell_NotifyIconW(NIM_ADD, &nid);
    if added == 0 {
        // The icon did not take; the window is still there, and the loop below
        // would never see a click. Tear down and say nothing.
        drop(Box::from_raw(
            GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut TrayData
        ));
        DestroyWindow(hwnd);
        UnregisterClassW(class16.as_ptr() as PCWSTR, hinst);
        return;
    }

    // The message loop. Every tray click arrives as the callback message with the
    // mouse event in the low word of `lParam`; the shutdown message ends the loop
    // through `PostQuitMessage`, and the loop breaks on the `WM_QUIT` it returns.
    let mut msg = MSG::default();
    loop {
        if stop.load(std::sync::atomic::Ordering::SeqCst) {
            break;
        }
        let ret = GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0);
        if ret <= 0 {
            break;
        }
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }

    // Teardown: the icon leaves the notification area, then the window, its data
    // and the class. `DestroyWindow` on a message-only window posts the destroy to
    // the thread that owns it — which is this one — so it returns here.
    Shell_NotifyIconW(NIM_DELETE, &nid);
    drop(Box::from_raw(
        GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut TrayData
    ));
    DestroyWindow(hwnd);
    UnregisterClassW(class16.as_ptr() as PCWSTR, hinst);
}

/// The window procedure of the tray window. All the app sees of it are the clicks
/// it turns into atomics; everything else goes to the default handler. The atomics
/// and menu labels are reached through the `TrayData` hung on the window as user
/// data, because a window procedure is a plain function pointer with no `self`.
#[cfg(windows)]
unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // The tray icon's clicks arrive under the callback message id; the low word of
    // `lParam` says which mouse event it was.
    if msg == WM_APP + 1 {
        let data = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const TrayData;
        if !data.is_null() {
            let event = lparam as u32 & 0xFFFF;
            if event == WM_LBUTTONUP {
                // A left click shows the window: the app turns this into a viewport
                // command that restores it.
                (*data).restore.store(true, Ordering::SeqCst);
            } else if event == WM_RBUTTONUP {
                // A right click opens the menu. `TrackPopupMenu` with `TPM_RETURNCMD`
                // returns the chosen item instead of posting a command message, so
                // the answer is here, not in a handler.
                show_menu(
                    hwnd,
                    &(*data).menu_restore,
                    &(*data).menu_quit,
                    &(*data).restore,
                    &(*data).quit,
                );
            }
        }
    } else if msg == WM_APP + 2 {
        // The shutdown nudge from [`TrayHandle::shutdown`]: end the message loop.
        PostQuitMessage(0);
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

/// The right-click menu: "show window" and "quit". `TrackPopupMenu` blocks until
/// the menu is dismissed and returns the chosen item's id; the ids match the
/// `AppendMenuW` calls below. The menu is built from the labels the app handed over
/// at launch, copied into wide strings for the call.
#[cfg(windows)]
unsafe fn show_menu(
    hwnd: HWND,
    menu_restore: &[u16],
    menu_quit: &[u16],
    restore: &AtomicBool,
    quit: &AtomicBool,
) {
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return;
    }
    AppendMenuW(
        menu,
        MF_STRING,
        MENU_RESTORE,
        menu_restore.as_ptr() as PCWSTR,
    );
    AppendMenuW(menu, MF_STRING, MENU_QUIT, menu_quit.as_ptr() as PCWSTR);
    // The menu must appear over the tray, not somewhere else; bringing the tray
    // window to the foreground first is what Windows asks for before showing one.
    SetForegroundWindow(hwnd);
    let mut pos = POINT::default();
    let _ = GetCursorPos(&mut pos);
    let chosen = TrackPopupMenu(
        menu,
        TPM_RETURNCMD | TPM_RIGHTBUTTON,
        pos.x,
        pos.y,
        0,
        hwnd,
        std::ptr::null(),
    );
    if chosen as usize == MENU_RESTORE {
        restore.store(true, Ordering::SeqCst);
    } else if chosen as usize == MENU_QUIT {
        quit.store(true, Ordering::SeqCst);
    }
    DestroyMenu(menu);
}

/// Menu item ids for the tray's right-click menu.
#[cfg(windows)]
const MENU_RESTORE: usize = 1;
#[cfg(windows)]
const MENU_QUIT: usize = 2;

/// A UTF-16 copy of `s`, null-terminated — the shape every Win32 wide string wants.
/// The copy is returned so the caller decides how long it lives; `AppendMenuW` and
/// friends copy the string themselves, so a temporary is enough for a call.
#[cfg(windows)]
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}
