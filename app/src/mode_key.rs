//! A modifier-only shortcut has no non-modifier key for RegisterHotKey.
//! Many TSF clients never forward both modifier releases. While our matching
//! IME and tray are running, let the tray observe this one chord instead.
use super::*;
use windows_sys::Win32::UI::Input::*;

const OWNER: *const u16 = w!("GoViet.AltShift");
thread_local! {
    static TAP:shortcuts::AltShift=shortcuts::AltShift::default();
    static ACTIVE:Cell<bool>=const{Cell::new(false)};
}

unsafe fn register(h: HWND, enable: bool) -> bool {
    let device = RAWINPUTDEVICE {
        usUsagePage: 1,
        usUsage: 6,
        dwFlags: if enable {
            RIDEV_INPUTSINK
        } else {
            RIDEV_REMOVE
        },
        hwndTarget: if enable { h } else { null_mut() },
    };
    RegisterRawInputDevices(&device, 1, size_of::<RAWINPUTDEVICE>() as u32) != 0
}

pub unsafe fn sync(h: HWND) {
    if h.is_null() {
        return;
    }
    let need = INSTALLED.get()
        && panels::BINDINGS.get()[shortcuts::MODE] == shortcuts::ALT_SHIFT
        && setup::keyboard::current();
    if need == ACTIVE.get() {
        return;
    }
    if !need {
        stop(h);
    } else if register(h, true) {
        if SetPropW(h, OWNER, h) != 0 {
            ACTIVE.set(true);
        } else {
            register(h, false);
        }
    }
}

pub unsafe fn stop(h: HWND) {
    if ACTIVE.replace(false) {
        RemovePropW(h, OWNER);
        register(h, false);
        TAP.with(shortcuts::AltShift::reset);
    }
}

fn event(key: &RAWKEYBOARD, external: bool) -> bool {
    TAP.with(|tap| {
        if !external {
            tap.reset();
            return false;
        }
        let vk = match key.VKey {
            VK_SHIFT if key.MakeCode == 0x36 => VK_RSHIFT,
            VK_MENU if key.Flags & RI_KEY_E0 as u16 != 0 => VK_RMENU,
            x => x,
        };
        // A third key only cancels the tap. Never translate or store text.
        tap.event(vk as usize, key.Flags & RI_KEY_BREAK as u16 == 0)
    })
}
pub unsafe fn input(h: HWND, data: LPARAM, background: bool) {
    if !ACTIVE.get() {
        return;
    }
    let mut raw = RAWINPUT::default();
    let mut n = size_of::<RAWINPUT>() as u32;
    let got = GetRawInputData(
        data as HRAWINPUT,
        RID_INPUT,
        (&mut raw as *mut RAWINPUT).cast(),
        &mut n,
        size_of::<RAWINPUTHEADER>() as u32,
    );
    if got == u32::MAX
        || got < (size_of::<RAWINPUTHEADER>() + size_of::<RAWKEYBOARD>()) as u32
        || raw.header.dwType != RIM_TYPEKEYBOARD
    {
        return;
    }
    if event(&raw.data.keyboard, background)
        && ![VK_CONTROL, VK_LWIN, VK_RWIN]
            .iter()
            .any(|&v| GetAsyncKeyState(v as i32) < 0)
    {
        toggle(h);
    }
}
unsafe fn toggle(h: HWND) {
    if ACTIVE.get() && panels::RECORD.get().is_none() {
        let current = settings::read();
        assist::FLAGS.set(current);
        command(
            h,
            if current & telex::smart::ENGLISH == 0 {
                EN
            } else {
                VI
            },
        );
    }
}

#[test]
fn installed_tray_owns_the_shortcut_only_while_assigned() {
    unsafe {
        TRAY_ONLY.set(true);
        setup::MOCK_INSTALLED.set(true);
        let h = create();
        assert!(!h.is_null());
        assert!(GetPropW(h, OWNER).is_null());
        let mut keys = shortcuts::DEFAULT;
        keys[shortcuts::MODE] = shortcuts::ALT_SHIFT;
        panels::BINDINGS.set(keys);
        sync(h);
        assert_eq!(GetPropW(h, OWNER), h);
        let before = settings::read();
        toggle(h);
        assert_eq!(settings::read(), before ^ telex::smart::ENGLISH);
        assert!(!VIET.get());
        assert!(GetDlgItem(h, EDIT).is_null());
        toggle(h);
        assert_eq!(settings::read(), before);
        panels::BINDINGS.set(shortcuts::DEFAULT);
        sync(h);
        assert!(GetPropW(h, OWNER).is_null());
        toggle(h);
        assert_eq!(settings::read(), before);
        DestroyWindow(h);
    }
}

#[test]
fn only_one_external_release_without_a_third_key() {
    let send = |key, flags, external| {
        event(
            &RAWKEYBOARD {
                VKey: key,
                Flags: flags,
                ..Default::default()
            },
            external,
        )
    };
    for (external, extra) in [(true, false), (true, true), (false, false)] {
        assert!(!send(VK_MENU, 2, external));
        assert!(!send(VK_SHIFT, 0, external));
        if extra {
            assert!(!send(65, 0, external));
        }
        assert!(!send(VK_MENU, 3, external));
        assert_eq!(send(VK_SHIFT, 1, external), external && !extra);
        assert!(!send(VK_SHIFT, 1, external));
    }
}
