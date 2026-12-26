//! Explorer extensions and thumbnail caches can outlive IFileDialog.
//! Run only the system browser in a temporary copy of this same executable.
//! Paths travel through inherited pipes, never command lines or temporary files.
use super::*;
use std::{
    ffi::OsString,
    io::{self, Read, Write},
    os::windows::{
        ffi::{OsStrExt, OsStringExt},
        io::AsRawHandle,
    },
    process::{Command, Stdio},
    sync::atomic::{AtomicU32, Ordering},
};

pub(crate) const ARG: &str = "--browse";
static PID: AtomicU32 = AtomicU32::new(0);
pub(crate) fn owns(pid: u32) -> bool {
    pid != 0 && PID.load(Ordering::Relaxed) == pid
}

fn invalid() -> io::Error {
    io::ErrorKind::InvalidData.into()
}

fn units(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().collect()
}
fn path(units: &[u16]) -> io::Result<PathBuf> {
    if units.is_empty() || units.len() > 32767 || units.contains(&0) {
        return Err(invalid());
    }
    Ok(OsString::from_wide(units).into())
}

pub(crate) unsafe fn serve() -> io::Result<()> {
    use windows_sys::Win32::System::Pipes::GetNamedPipeServerProcessId;
    let input = io::stdin();
    let mut parent = 0;
    if GetNamedPipeServerProcessId(input.as_raw_handle(), &mut parent) == 0 || parent == 0 {
        return Err(invalid());
    }
    let mut data = Vec::new();
    input.lock().take(512 * 1024).read_to_end(&mut data)?;
    let (owner, backup, save, en, folder, name): (usize, bool, bool, bool, Vec<u16>, String) =
        serde_json::from_slice(&data)?;
    let h = owner as HWND;
    let mut pid = 0;
    let mut class = [0u16; 32];
    let len = GetClassNameW(h, class.as_mut_ptr(), class.len() as i32);
    if GetWindowThreadProcessId(h, &mut pid) == 0
        || pid != parent
        || !class[..len as usize]
            .iter()
            .copied()
            .eq("GoViet.Popup".encode_utf16())
    {
        return Err(invalid());
    }
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_SYSTEM_AWARE);
    assist::FLAGS.set(if en { telex::smart::UI_EN } else { 0 });
    let picker = Picker {
        dir: path(&folder)?,
        ext: if backup { "gvbackup" } else { "txt" },
        default: match (save, backup) {
            (false, _) => "",
            (true, true) => transfer::BACKUP_NAME,
            (true, false) => "Go-tat.txt",
        },
        entries: Vec::new(),
        chosen: None,
    };
    let result = picker
        .show_native(h, &picker.dir, &name)
        .map_err(io::Error::other)?;
    let mut output = io::stdout().lock();
    serde_json::to_writer(&mut output, &result.as_deref().map(units))?;
    output.flush()
}

pub(super) unsafe fn choose(
    picker: &Picker<'_>,
    h: HWND,
    folder: &Path,
    name: &str,
) -> io::Result<Option<PathBuf>> {
    let request = serde_json::to_vec(&(
        h as usize,
        picker.ext == "gvbackup",
        !picker.default.is_empty(),
        english_ui(),
        units(folder),
        name,
    ))?;
    let focus = GetFocus();
    let mut child = Command::new(std::env::current_exe()?)
        .arg(ARG)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    PID.store(child.id(), Ordering::Relaxed);
    // Both ends may exceed a pipe buffer for a long Unicode path. Drain the
    // reply concurrently with the owner's modal message loop.
    let job = std::thread::Builder::new().spawn(move || -> io::Result<_> {
        let sent = child.stdin.take().ok_or_else(invalid)?.write_all(&request);
        let reply = child.wait_with_output()?;
        sent?;
        if !reply.status.success() {
            return Err(invalid());
        }
        let chosen: Option<Vec<u16>> = serde_json::from_slice(&reply.stdout)?;
        chosen.as_deref().map(path).transpose()
    });
    let result = match job {
        Err(e) => Err(e),
        Ok(job) => {
            EnableWindow(h, 0);
            let mut msg = MSG::default();
            let mut quit = None;
            while MsgWaitForMultipleObjectsEx(
                1,
                &job.as_raw_handle(),
                u32::MAX,
                QS_ALLINPUT,
                MWMO_INPUTAVAILABLE,
            ) == WAIT_OBJECT_0 + 1
            {
                while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                    if msg.message == WM_QUIT {
                        quit = Some(msg.wParam as i32);
                    } else {
                        TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                }
            }
            let result = job.join().unwrap_or_else(|_| Err(invalid()));
            if IsWindow(h) != 0 {
                EnableWindow(h, 1);
                SetActiveWindow(h);
                if IsChild(h, focus) != 0 {
                    SetFocus(focus);
                }
            }
            if let Some(code) = quit {
                PostQuitMessage(code);
                Ok(None)
            } else {
                result
            }
        }
    };
    PID.store(0, Ordering::Relaxed);
    result
}

#[test]
fn unicode_paths_and_cancellation() {
    let p = Path::new(r"C:\Gõ Việt\Thử 🌤\GoViet.gvbackup");
    for item in [None, Some(p)] {
        let buf = serde_json::to_vec(&item.map(units)).unwrap();
        let result: Option<Vec<u16>> = serde_json::from_slice(&buf).unwrap();
        assert_eq!(
            result.as_deref().map(path).transpose().unwrap().as_deref(),
            item
        );
    }
    assert!(path(&[]).is_err());
    assert!(path(&[1, 0, 2]).is_err());
}
