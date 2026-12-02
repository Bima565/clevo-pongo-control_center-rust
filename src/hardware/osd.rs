#[cfg(windows)]
use std::sync::mpsc::{self, Sender};
#[cfg(windows)]
use std::sync::{Arc, Mutex};
#[cfg(windows)]
use std::thread;
#[cfg(windows)]
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct OsdMessage {
    pub subtitle: String,
    pub title: String,
    pub accent_rgb: [u8; 3],
    pub index: usize,
    pub total: usize,
}

pub struct OsdOverlay {
    #[cfg(windows)]
    sender: Option<Sender<OsdMessage>>,
}

impl OsdOverlay {
    pub fn start() -> Self {
        #[cfg(windows)]
        {
            let (sender, receiver) = mpsc::channel::<OsdMessage>();
            let _ = thread::Builder::new()
                .name("pongo-osd".to_owned())
                .spawn(move || win32_osd_thread(receiver));
            Self {
                sender: Some(sender),
            }
        }
        #[cfg(not(windows))]
        {
            Self {}
        }
    }

    pub fn show(&self, msg: OsdMessage) {
        #[cfg(windows)]
        if let Some(ref tx) = self.sender {
            let _ = tx.send(msg);
        }
        #[cfg(not(windows))]
        let _ = msg;
    }
}

#[cfg(windows)]
struct OsdSharedState {
    msg: OsdMessage,
    shown_at: Instant,
    visible: bool,
}

#[cfg(windows)]
fn rgb_to_colorref(r: u8, g: u8, b: u8) -> windows::Win32::Foundation::COLORREF {
    windows::Win32::Foundation::COLORREF((r as u32) | ((g as u32) << 8) | ((b as u32) << 16))
}

#[cfg(windows)]
fn win32_osd_thread(receiver: mpsc::Receiver<OsdMessage>) {
    use std::ffi::c_void;
    use windows::core::w;
    use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows::Win32::Graphics::Gdi::{
        BeginPaint, CreateFontW, CreatePen, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint,
        FillRect, InvalidateRect, LineTo, MoveToEx, RoundRect, SelectObject, SetBkMode,
        SetTextColor, UpdateWindow, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET,
        DT_CENTER, DT_SINGLELINE, DT_VCENTER, OUT_DEFAULT_PRECIS, PAINTSTRUCT, PS_SOLID,
        TRANSPARENT,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DispatchMessageW, GetClientRect, GetSystemMetrics,
        PeekMessageW, RegisterClassW, SetLayeredWindowAttributes, SetWindowLongPtrW,
        GetWindowLongPtrW, ShowWindow, TranslateMessage, CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA,
        LWA_ALPHA, MSG, PM_REMOVE, SM_CXSCREEN, SM_CYSCREEN, SW_HIDE, SW_SHOWNOACTIVATE,
        WM_PAINT, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
        WS_EX_TRANSPARENT, WS_POPUP,
    };

    const OSD_W: i32 = 280;
    const OSD_H: i32 = 196;
    const HOLD_MS: u128 = 1400;
    const FADE_MS: u128 = 350;

    unsafe extern "system" fn wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if msg == WM_PAINT {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const Mutex<OsdSharedState>;
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);

            let mut rc = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc);

            let snapshot = if !ptr.is_null() {
                (&*ptr).lock().ok().map(|s| s.msg.clone())
            } else {
                None
            };

            let bg_brush = CreateSolidBrush(rgb_to_colorref(14, 16, 22));
            let _ = FillRect(hdc, &rc, bg_brush);
            let _ = DeleteObject(bg_brush.into());

            if let Some(data) = snapshot {
                let [ar, ag, ab] = data.accent_rgb;
                let accent_cr = rgb_to_colorref(ar, ag, ab);

                // Rounded outer frame with accent border
                let frame_pen = CreatePen(PS_SOLID, 2, accent_cr);
                let frame_brush = CreateSolidBrush(rgb_to_colorref(14, 16, 22));
                let old_pen = SelectObject(hdc, frame_pen.into());
                let old_brush = SelectObject(hdc, frame_brush.into());
                let _ = RoundRect(hdc, 2, 2, rc.right - 2, rc.bottom - 2, 16, 16);
                let _ = SelectObject(hdc, old_pen);
                let _ = SelectObject(hdc, old_brush);
                let _ = DeleteObject(frame_pen.into());
                let _ = DeleteObject(frame_brush.into());

                // Draw crisp vector keyboard backlight icon (matches user's reference OSD)
                let cx = rc.right / 2;
                let base_y = 104;
                let icon_pen = CreatePen(PS_SOLID, 4, accent_cr);
                let old_ip = SelectObject(hdc, icon_pen.into());

                // Bottom keyboard base bar (3 segments)
                let _ = MoveToEx(hdc, cx - 34, base_y, None);
                let _ = LineTo(hdc, cx - 18, base_y);
                let _ = MoveToEx(hdc, cx - 10, base_y, None);
                let _ = LineTo(hdc, cx + 10, base_y);
                let _ = MoveToEx(hdc, cx + 18, base_y, None);
                let _ = LineTo(hdc, cx + 34, base_y);

                // 3 radiating light rays above base
                let _ = MoveToEx(hdc, cx, base_y - 16, None);
                let _ = LineTo(hdc, cx, base_y - 38);
                let _ = MoveToEx(hdc, cx - 16, base_y - 13, None);
                let _ = LineTo(hdc, cx - 32, base_y - 30);
                let _ = MoveToEx(hdc, cx + 16, base_y - 13, None);
                let _ = LineTo(hdc, cx + 32, base_y - 30);

                let _ = SelectObject(hdc, old_ip);
                let _ = DeleteObject(icon_pen.into());

                SetBkMode(hdc, TRANSPARENT);

                // Subtitle (top)
                if !data.subtitle.is_empty() {
                    let sub_font = CreateFontW(
                        15,
                        0,
                        0,
                        0,
                        600,
                        0,
                        0,
                        0,
                        DEFAULT_CHARSET,
                        OUT_DEFAULT_PRECIS,
                        CLIP_DEFAULT_PRECIS,
                        CLEARTYPE_QUALITY,
                        0,
                        w!("Consolas"),
                    );
                    let old_f = SelectObject(hdc, sub_font.into());
                    SetTextColor(hdc, accent_cr);
                    let mut sub_rc = RECT {
                        left: 10,
                        top: 16,
                        right: rc.right - 10,
                        bottom: 36,
                    };
                    let mut sub_w: Vec<u16> = data
                        .subtitle
                        .encode_utf16()
                        .chain(std::iter::once(0))
                        .collect();
                    let sub_len = sub_w.len() - 1;
                    let _ = DrawTextW(
                        hdc,
                        &mut sub_w[..sub_len],
                        &mut sub_rc,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                    );
                    let _ = SelectObject(hdc, old_f);
                    let _ = DeleteObject(sub_font.into());
                }

                // Main effect title (bottom)
                if !data.title.is_empty() {
                    let title_font = CreateFontW(
                        22,
                        0,
                        0,
                        0,
                        700,
                        0,
                        0,
                        0,
                        DEFAULT_CHARSET,
                        OUT_DEFAULT_PRECIS,
                        CLIP_DEFAULT_PRECIS,
                        CLEARTYPE_QUALITY,
                        0,
                        w!("Segoe UI"),
                    );
                    let old_tf = SelectObject(hdc, title_font.into());
                    SetTextColor(hdc, rgb_to_colorref(244, 246, 251));
                    let mut title_rc = RECT {
                        left: 12,
                        top: 126,
                        right: rc.right - 12,
                        bottom: 158,
                    };
                    let mut title_w: Vec<u16> = data
                        .title
                        .encode_utf16()
                        .chain(std::iter::once(0))
                        .collect();
                    let title_len = title_w.len() - 1;
                    let _ = DrawTextW(
                        hdc,
                        &mut title_w[..title_len],
                        &mut title_rc,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                    );
                    let _ = SelectObject(hdc, old_tf);
                    let _ = DeleteObject(title_font.into());
                }

                // Bottom dot indicator strip (shows active effect index)
                if data.total > 1 {
                    let dot_w = 10;
                    let gap = 6;
                    let total_w = (data.total as i32) * dot_w + ((data.total as i32) - 1) * gap;
                    let start_x = cx - total_w / 2;
                    let y0 = 168;
                    for i in 0..data.total {
                        let x0 = start_x + (i as i32) * (dot_w + gap);
                        let col = if i == data.index {
                            accent_cr
                        } else {
                            rgb_to_colorref(48, 54, 68)
                        };
                        let b = CreateSolidBrush(col);
                        let dr = RECT {
                            left: x0,
                            top: y0,
                            right: x0 + dot_w,
                            bottom: y0 + 4,
                        };
                        let _ = FillRect(hdc, &dr, b);
                        let _ = DeleteObject(b.into());
                    }
                }
            }

            let _ = EndPaint(hwnd, &ps);
            return LRESULT(0);
        }
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }

    let shared = Arc::new(Mutex::new(OsdSharedState {
        msg: OsdMessage {
            subtitle: String::new(),
            title: String::new(),
            accent_rgb: [86, 206, 196],
            index: 0,
            total: 9,
        },
        shown_at: Instant::now(),
        visible: false,
    }));

    unsafe {
        let class_name = w!("PongoControlCenterOSD");
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wnd_proc),
            hInstance: HINSTANCE::default(),
            lpszClassName: class_name,
            ..Default::default()
        };
        let _ = RegisterClassW(&wc);

        let screen_w = GetSystemMetrics(SM_CXSCREEN);
        let screen_h = GetSystemMetrics(SM_CYSCREEN);
        let pos_x = (screen_w - OSD_W) / 2;
        let pos_y = (screen_h * 58 / 100) - (OSD_H / 2);

        let ex_style = WS_EX_TOPMOST
            | WS_EX_TOOLWINDOW
            | WS_EX_NOACTIVATE
            | WS_EX_LAYERED
            | WS_EX_TRANSPARENT;

        let Ok(hwnd) = CreateWindowExW(
            ex_style,
            class_name,
            w!("Pongo OSD"),
            WS_POPUP,
            pos_x,
            pos_y,
            OSD_W,
            OSD_H,
            None,
            None,
            None,
            None,
        ) else {
            return;
        };

        let raw_ptr = Arc::as_ptr(&shared) as *const c_void as isize;
        let _ = SetWindowLongPtrW(hwnd, GWLP_USERDATA, raw_ptr);
        let _ = SetLayeredWindowAttributes(hwnd, rgb_to_colorref(0, 0, 0), 232, LWA_ALPHA);

        let mut win_msg = MSG::default();
        loop {
            // Drain incoming OSD notifications
            while let Ok(new_msg) = receiver.try_recv() {
                if let Ok(mut st) = shared.lock() {
                    st.msg = new_msg;
                    st.shown_at = Instant::now();
                    st.visible = true;
                }
                let _ = SetLayeredWindowAttributes(hwnd, rgb_to_colorref(0, 0, 0), 232, LWA_ALPHA);
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                let _ = InvalidateRect(Some(hwnd), None, true);
                let _ = UpdateWindow(hwnd);
            }

            // Pump Win32 paint messages
            while PeekMessageW(&mut win_msg, Some(hwnd), 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&win_msg);
                DispatchMessageW(&win_msg);
            }

            // Handle auto-hide fade-out
            let fade_action = shared.lock().ok().and_then(|mut st| {
                if !st.visible {
                    return None;
                }
                let elapsed = st.shown_at.elapsed().as_millis();
                if elapsed >= HOLD_MS + FADE_MS {
                    st.visible = false;
                    Some(0u8)
                } else if elapsed > HOLD_MS {
                    let rem = (HOLD_MS + FADE_MS - elapsed) as f32 / FADE_MS as f32;
                    Some((232.0 * rem).clamp(1.0, 232.0) as u8)
                } else {
                    None
                }
            });

            if let Some(alpha) = fade_action {
                if alpha == 0 {
                    let _ = ShowWindow(hwnd, SW_HIDE);
                } else {
                    let _ = SetLayeredWindowAttributes(
                        hwnd,
                        rgb_to_colorref(0, 0, 0),
                        alpha,
                        LWA_ALPHA,
                    );
                }
            }

            thread::sleep(Duration::from_millis(16));
        }
    }
}
