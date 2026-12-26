//! Versioned, one-shot session transfer. Only the verified new process gets
//! the inherited pipe. Never put a draft in a file, registry or command line.
use super::*;
use std::{
    io::{self, Read, Write},
    path::Path,
    process::{Command, Stdio},
    sync::mpsc,
    time::Duration,
};

pub const ARG: &str = "--resume-update";
const MAGIC: u32 = u32::from_le_bytes(*b"GV01");
const MAX: usize = 1_000_000;
const TIMEOUT: Duration = Duration::from_secs(5);

unsafe fn draft(edit: HWND) -> Result<Vec<u16>, ()> {
    let len = GetWindowTextLengthW(edit) as usize;
    if len > MAX {
        return Err(());
    }
    let mut text = vec![0; len + 1];
    if GetWindowTextW(edit, text.as_mut_ptr(), text.len() as i32) as usize != len {
        return Err(());
    }
    Ok(text)
}
pub(super) unsafe fn snapshot(h: HWND) -> Result<Vec<u8>, ()> {
    prepare_editor(h);
    let edit = GetDlgItem(h, EDIT);
    let text = draft(edit)?;
    let (start, end) = selection(edit);
    let mut rect = RECT::default();
    if GetWindowRect(h, &mut rect) == 0 {
        return Err(());
    }
    let state = if IsWindowVisible(h) == 0 {
        0
    } else if IsIconic(h) != 0 {
        1
    } else if GetForegroundWindow() == h {
        3
    } else {
        2
    };
    let header = [
        MAGIC,
        (text.len() - 1) as u32,
        start as u32,
        end as u32,
        panels::PAGE.get() as u32,
        panels::SELECTED.get() as u32,
        state,
        rect.left as u32,
        rect.top as u32,
        portable::enabled() as u32,
    ];
    Ok(header
        .into_iter()
        .flat_map(u32::to_le_bytes)
        .chain(text[..text.len() - 1].iter().flat_map(|c| c.to_le_bytes()))
        .collect())
}

unsafe fn restore(h: HWND, input: &mut impl Read) -> io::Result<(u32, bool)> {
    let invalid = || io::Error::from(io::ErrorKind::InvalidData);
    let mut header = [0; 10];
    for v in &mut header {
        let mut bytes = [0; 4];
        input.read_exact(&mut bytes)?;
        *v = u32::from_le_bytes(bytes);
    }
    let [magic, len, start, end, page, topic, state, x, y, portable] = header;
    if magic != MAGIC
        || len as usize > MAX
        || start > end
        || end > len
        || state > 3
        || portable > 1
        || !TABS.contains(&(page as i32))
    {
        return Err(invalid());
    }
    let mut raw = vec![0; len as usize * 2];
    input.read_exact(&mut raw)?;
    let text: Vec<_> = raw
        .as_chunks::<2>()
        .0
        .iter()
        .copied()
        .map(u16::from_le_bytes)
        .chain([0])
        .collect();
    let edit = GetDlgItem(h, EDIT);
    if SetWindowTextW(edit, text.as_ptr()) == 0 || draft(edit).map_err(|_| invalid())? != text {
        return Err(invalid());
    }
    if (panels::TOPIC..=panels::TOPIC_END).contains(&(topic as i32)) {
        panels::SELECTED.set(topic as i32);
    }
    panels::open(h, page as i32);
    SendMessageW(edit, EM_SETSEL, start as usize, end as isize);
    SendMessageW(edit, EM_SCROLLCARET, 0, 0);
    if selection(edit) != (start as usize, end as usize) {
        return Err(invalid());
    }
    if state != 1 {
        SetWindowPos(
            h,
            null_mut(),
            x as i32,
            y as i32,
            0,
            0,
            SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOZORDER,
        );
    }
    Ok((state, portable != 0))
}

pub unsafe fn receive(h: HWND, legacy_ime: bool) -> io::Result<bool> {
    receive_session(
        h,
        &mut io::stdin().lock(),
        &mut io::stdout().lock(),
        legacy_ime,
    )
}
pub(super) unsafe fn receive_from(
    h: HWND,
    input: &mut impl Read,
    output: &mut impl Write,
) -> io::Result<bool> {
    receive_session(h, input, output, false)
}
unsafe fn receive_session(
    h: HWND,
    input: &mut impl Read,
    output: &mut impl Write,
    legacy_ime: bool,
) -> io::Result<bool> {
    let (state, portable) = restore(h, input)?;
    // An installed 1.x IME always sent Portable=false. Require the replacement
    // engine to start before acknowledging the update so failure can roll back.
    let portable = portable || legacy_ime;
    output.write_all(b"READY")?;
    output.flush()?;
    let mut go = [0; 2];
    input.read_exact(&mut go)?;
    // Pre-1.6.5 updaters sent GO even after the user declined UAC for
    // one launch. New senders explicitly identify the original session.
    let return_admin = match &go {
        b"GO" => startup::admin_requested(),
        b"GS" => false,
        b"GA" => true,
        _ => return Err(io::ErrorKind::InvalidData.into()),
    };
    if portable && !portable::start(h) {
        return Err(io::ErrorKind::Interrupted.into());
    }
    // The incoming session is authoritative, even when Windows sign-in
    // starts only the tray. Do not change the independently stored Run entry.
    if portable && settings::local::read(settings::local::PORTABLE) != 1 {
        startup::remember_portable(true);
    }
    startup::load();
    refresh(h);
    panels::tips(h);
    output.write_all(b"OK")?;
    output.flush()?;
    match state {
        0 => (),
        1 => {
            ShowWindow(h, SW_SHOWMINNOACTIVE);
        }
        3 => show(h),
        _ => {
            ShowWindow(h, SW_SHOWNOACTIVATE);
        }
    }
    Ok(return_admin)
}

pub unsafe fn launch(h: HWND, exe: &Path, return_admin: bool) -> Result<(), ()> {
    let data = snapshot(h)?;
    let mut child = Command::new(exe)
        .arg(ARG)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| ())?;
    let mut input = child.stdin.take().unwrap();
    let mut output = child.stdout.take().unwrap();
    let (tx, rx) = mpsc::channel();
    let had_portable = portable::enabled();
    // Keep the old window alive and its input service running until the new
    // window has reconstructed and verified the complete draft.
    let ready = std::thread::Builder::new().spawn(move || {
        let mut response = [0; 5];
        if input.write_all(&data).is_ok()
            && output.read_exact(&mut response).is_ok()
            && &response == b"READY"
            && tx.send(Some(input)).is_ok()
            && output.read_exact(&mut response[..2]).is_ok()
            && &response[..2] == b"OK"
        {
            let _ = tx.send(None);
        }
    });
    if ready.is_ok() {
        if let Ok(Some(mut pipe)) = rx.recv_timeout(TIMEOUT) {
            if updater::can_switch() {
                if GetForegroundWindow() == h {
                    AllowSetForegroundWindow(child.id());
                }
                portable::stop();
                if pipe
                    .write_all(if return_admin { b"GA" } else { b"GS" })
                    .is_ok()
                    && matches!(rx.recv_timeout(TIMEOUT), Ok(None))
                {
                    return Ok(());
                }
            }
        }
    }
    // Only the newly spawned, uncommitted child can be terminated here.
    let _ = child.kill();
    let _ = child.wait();
    if had_portable && !portable::enabled() {
        portable::start(h);
    }
    Err(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn admin_restore_only_after_acknowledged_update() {
        unsafe {
            let h = create();
            for preference in [false, true] {
                assert!(settings::local::save(
                    settings::local::ADMIN,
                    preference as u64
                ));
                for (marker, expected) in [(b"GO", preference), (b"GS", false), (b"GA", true)] {
                    let mut input = snapshot(h).unwrap();
                    input.extend_from_slice(marker);
                    let mut ack = vec![];
                    assert_eq!(
                        receive_from(h, &mut input.as_slice(), &mut ack).unwrap(),
                        expected
                    );
                    assert_eq!(ack, b"READYOK");
                    assert_eq!(startup::admin_requested(), preference);
                }
                let mut bad = snapshot(h).unwrap();
                bad.extend_from_slice(b"??");
                let mut ack = vec![];
                assert!(receive_from(h, &mut bad.as_slice(), &mut ack).is_err());
                assert_eq!(ack, b"READY");
            }
            DestroyWindow(h);
        }
    }
    #[test]
    fn installed_handoff_requires_working_input() {
        unsafe {
            let h = create();
            let mut payload = snapshot(h).unwrap();
            payload.extend_from_slice(b"GS");
            let mut ack = Vec::new();
            assert!(!receive_session(h, &mut &payload[..], &mut ack, true).unwrap());
            assert_eq!(ack, b"READYOK");
            assert!(portable::enabled());
            portable::stop();
            DestroyWindow(h);
        }
    }
    #[test]
    fn portable_update_and_sign_in_are_independent() {
        use startup::Mode;
        unsafe {
            let h = create();
            for mode in [Mode::Off, Mode::Portable, Mode::Tray] {
                assert!(startup::save(mode));
                for active in [true, false] {
                    if active {
                        assert!(portable::start(h));
                    }
                    let mut payload = snapshot(h).unwrap();
                    portable::stop();
                    assert!(!portable::enabled());
                    payload.extend_from_slice(b"GO");
                    let mut ack = vec![];
                    receive_from(h, &mut &payload[..], &mut ack).unwrap();
                    assert_eq!(ack, b"READYOK");
                    assert_eq!(portable::enabled(), active);
                    assert_eq!(startup::load(), mode);
                    portable::stop();
                    if active {
                        startup::resume(h, "");
                        assert!(portable::enabled());
                        portable::stop();
                    }
                    assert!(startup::remember_portable(false));
                    startup::resume(h, "");
                    assert!(!portable::enabled());
                    assert_eq!(startup::load(), mode);
                }
            }
            DestroyWindow(h);
        }
    }
    #[test]
    fn session() {
        unsafe {
            let h = create();
            let edit = GetDlgItem(h, EDIT);
            let text = wide("Ánh sao đêm cho con sáng ✨\r\nGõ Việt 🪴");
            SetWindowTextW(edit, text.as_ptr());
            SendMessageW(edit, EM_SETSEL, 4, 12);
            panels::open(h, OPTIONS);
            let data = snapshot(h).unwrap();
            SetWindowTextW(edit, w!(""));
            panels::open(h, HOME);
            assert!(restore(h, &mut &data[..data.len() - 1]).is_err());
            assert_eq!(restore(h, &mut &data[..]).unwrap(), (0, false));
            assert_eq!(draft(edit).unwrap(), text);
            assert_eq!(selection(edit), (4, 12));
            assert_eq!(panels::PAGE.get(), OPTIONS);
            let mut bad = data;
            bad[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
            assert!(restore(h, &mut &bad[..]).is_err());
            DestroyWindow(h);
        }
    }
}
