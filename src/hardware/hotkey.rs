use std::sync::mpsc::{self, Receiver, TryRecvError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyEvent {
    PrevEffect,
    NextEffect,
}

pub struct GlobalHotkeys {
    receiver: Receiver<HotkeyEvent>,
}

impl GlobalHotkeys {
    pub fn start(ctx: eframe::egui::Context) -> Self {
        let (sender, receiver) = mpsc::channel();
        #[cfg(windows)]
        spawn_hook_thread(sender, ctx);
        #[cfg(not(windows))]
        let _ = (sender, ctx);
        Self { receiver }
    }

    pub fn drain(&self) -> Vec<HotkeyEvent> {
        let mut events = Vec::new();
        loop {
            match self.receiver.try_recv() {
                Ok(ev) => events.push(ev),
                Err(TryRecvError::Empty | TryRecvError::Disconnected) => return events,
            }
        }
    }
}

#[cfg(windows)]
fn spawn_hook_thread(sender: mpsc::Sender<HotkeyEvent>, ctx: eframe::egui::Context) {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Mutex;
    use std::thread;
    use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
    use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, DispatchMessageW, GetMessageW, SetWindowsHookExW, TranslateMessage,
        UnhookWindowsHookEx, KBDLLHOOKSTRUCT, MSG, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP,
        WM_SYSKEYDOWN, WM_SYSKEYUP,
    };

    static SENDER: Mutex<Option<(mpsc::Sender<HotkeyEvent>, eframe::egui::Context)>> =
        Mutex::new(None);
    static FN_HELD: AtomicBool = AtomicBool::new(false);

    if let Ok(mut guard) = SENDER.lock() {
        *guard = Some((sender, ctx));
    }

    unsafe extern "system" fn hook_proc(
        n_code: i32,
        w_param: WPARAM,
        l_param: LPARAM,
    ) -> LRESULT {
        if n_code >= 0 {
            let msg = w_param.0 as u32;
            let kbd = &*(l_param.0 as *const KBDLLHOOKSTRUCT);
            let vk = kbd.vkCode;
            let scan = kbd.scanCode;

            // Track Clevo/Insyde Fn key when exposed to Windows (vk 0xFF or scan 0x63 / 0x73)
            let is_fn_key = vk == 0xFF || scan == 0x63 || scan == 0x73;
            if is_fn_key {
                if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
                    FN_HELD.store(true, Ordering::Relaxed);
                } else if msg == WM_KEYUP || msg == WM_SYSKEYUP {
                    FN_HELD.store(false, Ordering::Relaxed);
                }
            }

            if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
                const VK_LEFT: u32 = 0x25;
                const VK_RIGHT: u32 = 0x27;
                const VK_CONTROL: i32 = 0x11;
                const VK_MENU: i32 = 0x12; // Alt

                let fn_down = FN_HELD.load(Ordering::Relaxed);
                let ctrl_alt_down = (GetAsyncKeyState(VK_CONTROL) as u16 & 0x8000) != 0
                    && (GetAsyncKeyState(VK_MENU) as u16 & 0x8000) != 0;

                if fn_down || ctrl_alt_down {
                    let ev = match vk {
                        VK_LEFT => Some(HotkeyEvent::PrevEffect),
                        VK_RIGHT => Some(HotkeyEvent::NextEffect),
                        _ => None,
                    };
                    if let Some(event) = ev {
                        if let Ok(guard) = SENDER.lock() {
                            if let Some((tx, egui_ctx)) = guard.as_ref() {
                                let _ = tx.send(event);
                                egui_ctx.request_repaint();
                            }
                        }
                        // Swallow the hotkey so it doesn't scroll/jump text while cycling RGB FX
                        return LRESULT(1);
                    }
                }
            }
        }

        CallNextHookEx(None, n_code, w_param, l_param)
    }

    let _ = thread::Builder::new()
        .name("pongo-hotkeys".to_owned())
        .spawn(move || unsafe {
            if let Ok(hook) = SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), None, 0) {
                let mut msg = MSG::default();
                while GetMessageW(&mut msg, None, 0, 0).into() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                let _ = UnhookWindowsHookEx(hook);
            }
        });
}
