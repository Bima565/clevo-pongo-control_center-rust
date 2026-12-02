use std::sync::mpsc::{self, Receiver, TryRecvError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyEvent {
    PrevEffect,
    NextEffect,
    ToggleLighting,
}

pub struct GlobalHotkeys {
    receiver: Receiver<HotkeyEvent>,
}

impl GlobalHotkeys {
    pub fn start(ctx: eframe::egui::Context) -> Self {
        let (sender, receiver) = mpsc::channel();
        #[cfg(windows)]
        spawn_hotkey_thread(sender, ctx);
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
fn spawn_hotkey_thread(sender: mpsc::Sender<HotkeyEvent>, ctx: eframe::egui::Context) {
    use std::thread;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        RegisterHotKey, UnregisterHotKey, MOD_ALT, MOD_CONTROL,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, GetMessageW, TranslateMessage, MSG, WM_HOTKEY,
    };

    const HOTKEY_PREV_ID: i32 = 1;
    const HOTKEY_NEXT_ID: i32 = 2;
    const HOTKEY_TOGGLE_ID: i32 = 3;
    const VK_LEFT: u32 = 0x25;
    const VK_RIGHT: u32 = 0x27;
    const VK_MULTIPLY: u32 = 0x6A; // Numpad *

    let _ = thread::Builder::new()
        .name("pongo-hotkeys".to_owned())
        .spawn(move || unsafe {
            let mods = MOD_CONTROL | MOD_ALT;
            let reg_prev = RegisterHotKey(None, HOTKEY_PREV_ID, mods, VK_LEFT);
            let reg_next = RegisterHotKey(None, HOTKEY_NEXT_ID, mods, VK_RIGHT);
            let reg_toggle = RegisterHotKey(None, HOTKEY_TOGGLE_ID, mods, VK_MULTIPLY);

            match (&reg_prev, &reg_next, &reg_toggle) {
                (Ok(()), Ok(()), Ok(())) => crate::logger::info(
                    "HOTKEY",
                    "RegisterHotKey OK: Ctrl+Alt+Left/Right (FX) & Ctrl+Alt+Numpad* (Toggle)",
                ),
                _ => crate::logger::error(
                    "HOTKEY",
                    &format!(
                        "RegisterHotKey partial/failed: prev={reg_prev:?}, next={reg_next:?}, toggle={reg_toggle:?}"
                    ),
                ),
            }

            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).into() {
                if msg.message == WM_HOTKEY {
                    let event = match msg.wParam.0 as i32 {
                        HOTKEY_PREV_ID => Some(HotkeyEvent::PrevEffect),
                        HOTKEY_NEXT_ID => Some(HotkeyEvent::NextEffect),
                        HOTKEY_TOGGLE_ID => Some(HotkeyEvent::ToggleLighting),
                        _ => None,
                    };
                    if let Some(ev) = event {
                        crate::logger::info("HOTKEY", &format!("WM_HOTKEY triggered {ev:?}"));
                        let _ = sender.send(ev);
                        ctx.request_repaint();
                    }
                } else {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }

            let _ = UnregisterHotKey(None, HOTKEY_PREV_ID);
            let _ = UnregisterHotKey(None, HOTKEY_NEXT_ID);
            let _ = UnregisterHotKey(None, HOTKEY_TOGGLE_ID);
        });
}
