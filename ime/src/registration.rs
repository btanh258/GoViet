use super::*;
use windows::Win32::System::{LibraryLoader::*, Registry::*};
const KEY: PCWSTR = w!("Software\\Classes\\CLSID\\{5B306678-4E62-4DD9-B1F3-3E80A3EF8C6C}");
const VI: u16 = 0x042A;
const NAME: &str = "Gõ Việt Telex";
const CATEGORIES: [GUID; 3] = [
    GUID_TFCAT_TIP_KEYBOARD,
    GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT,
    GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT,
];

unsafe fn register_class(path: &[u16]) -> Result<()> {
    let mut key = HKEY::default();
    RegCreateKeyExW(
        HKEY_LOCAL_MACHINE,
        KEY,
        None,
        None,
        REG_OPTION_NON_VOLATILE,
        KEY_WRITE,
        None,
        &mut key,
        None,
    )
    .ok()?;
    let write = |sub: PCWSTR, name: PCWSTR, value: &[u16]| {
        RegSetKeyValueW(
            key,
            sub,
            name,
            REG_SZ.0,
            Some(value.as_ptr().cast()),
            std::mem::size_of_val(value) as u32,
        )
        .ok()
    };
    let result = write(
        PCWSTR::null(),
        PCWSTR::null(),
        &format!("{NAME}\0").encode_utf16().collect::<Vec<_>>(),
    )
    .and_then(|_| write(w!("InprocServer32"), PCWSTR::null(), path))
    .and_then(|_| {
        write(
            w!("InprocServer32"),
            w!("ThreadingModel"),
            &"Apartment\0".encode_utf16().collect::<Vec<_>>(),
        )
    });
    let _ = RegCloseKey(key);
    result
}
unsafe fn registration(add: bool) -> Result<()> {
    let profiles: ITfInputProcessorProfileMgr =
        CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)?;
    let cats: ITfCategoryMgr = CoCreateInstance(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER)?;
    if add {
        let mut dll = HMODULE::default();
        GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            PCWSTR(DllRegisterServer as *const () as *const u16),
            &mut dll,
        )?;
        let mut file = [0; 260];
        let n = GetModuleFileNameW(Some(dll), &mut file) as usize;
        if n == 0 || n >= file.len() {
            return Err(E_FAIL.into());
        }
        register_class(&file[..=n])?;
        for cat in CATEGORIES {
            cats.RegisterCategory(&CLSID, &cat, &CLSID)?;
        }
        profiles.RegisterProfile(
            &CLSID,
            VI,
            &PROFILE,
            &NAME.encode_utf16().collect::<Vec<_>>(),
            &file[..n],
            0,
            HKL::default(),
            0,
            false,
            0,
        )?;
    } else {
        let mut info = TF_INPUTPROCESSORPROFILE::default();
        if profiles
            .GetProfile(
                TF_PROFILETYPE_INPUTPROCESSOR,
                VI,
                &CLSID,
                &PROFILE,
                HKL::default(),
                &mut info,
            )
            .is_ok()
            && info.clsid == CLSID
        {
            profiles.UnregisterProfile(&CLSID, VI, &PROFILE, 0)?;
        }
        for cat in CATEGORIES {
            let _ = cats.UnregisterCategory(&CLSID, &cat, &CLSID);
        }
        let status = RegDeleteTreeW(HKEY_LOCAL_MACHINE, KEY);
        if status != ERROR_FILE_NOT_FOUND {
            status.ok()?;
        }
    }
    Ok(())
}
unsafe fn run(add: bool) -> HRESULT {
    let init = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    if init.is_err() && init != RPC_E_CHANGED_MODE {
        return init;
    }
    let result = registration(add);
    if add && result.is_err() {
        let _ = registration(false);
    }
    if init.is_ok() {
        CoUninitialize();
    }
    result.into()
}
#[no_mangle]
unsafe extern "system" fn DllRegisterServer() -> HRESULT {
    run(true)
}
#[no_mangle]
unsafe extern "system" fn DllUnregisterServer() -> HRESULT {
    run(false)
}
