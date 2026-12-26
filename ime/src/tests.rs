use super::*;
use std::rc::Rc;
// Simulate a host edit, such as positioning the caret with a mouse or
// letting the application handle Backspace outside a composition.
#[implement(ITfEditSession)]
struct HostEdit {
    ctx: ITfContext,
    text: Option<&'static str>,
    pos: i32,
    erase: i32,
}
impl ITfEditSession_Impl for HostEdit_Impl {
    fn DoEditSession(&self, ec: u32) -> Result<()> {
        unsafe {
            if let Some(text) = self.text {
                let all = self.ctx.GetStart(ec)?;
                all.ShiftEndToRange(ec, &self.ctx.GetEnd(ec)?, TF_ANCHOR_END)?;
                all.SetText(ec, 0, &text.encode_utf16().collect::<Vec<_>>())?;
            }
            let caret = self.ctx.GetStart(ec)?;
            let mut count = 0;
            caret.ShiftEnd(ec, self.pos, &mut count, std::ptr::null())?;
            assert_eq!(count, self.pos);
            caret.Collapse(ec, TF_ANCHOR_END)?;
            if self.erase < 0 {
                caret.ShiftStart(ec, self.erase, &mut count, std::ptr::null())?;
            }
            if self.erase > 0 {
                caret.ShiftStart(ec, -self.erase, &mut count, std::ptr::null())?;
                caret.SetText(ec, 0, &[])?;
                caret.Collapse(ec, TF_ANCHOR_START)?;
            }
            select_caret(&self.ctx, ec, caret)
        }
    }
}
#[implement(ITfEditSession)]
struct Read {
    ctx: ITfContext,
    out: Rc<RefCell<String>>,
    composing: Rc<Cell<bool>>,
}
impl ITfEditSession_Impl for Read_Impl {
    fn DoEditSession(&self, ec: u32) -> Result<()> {
        unsafe {
            let mut n = 0;
            self.ctx
                .cast::<ITfContextComposition>()?
                .EnumCompositions()?
                .Next(&mut [None], &mut n)?;
            self.composing.set(n != 0);
            let a = self.ctx.GetStart(ec)?;
            a.ShiftEndToRange(ec, &self.ctx.GetEnd(ec)?, TF_ANCHOR_END)?;
            let mut buf = [0; 200];
            let mut n = 0;
            a.GetText(ec, 0, &mut buf, &mut n)?;
            self.out
                .replace(String::from_utf16_lossy(&buf[..n as usize]));
            Ok(())
        }
    }
}
unsafe fn document(force_composition: bool) -> Result<()> {
    let mut object = std::ptr::null_mut();
    DllGetClassObject(&CLSID, &IClassFactory::IID, &mut object).ok()?;
    let factory = IClassFactory::from_raw(object);
    let instance: ITfTextInputProcessor = factory.CreateInstance(None)?;
    let _: ITfKeyEventSink = instance.cast()?;
    assert_eq!(DllCanUnloadNow(), S_FALSE);
    let tm: ITfThreadMgr = CoCreateInstance(&CLSID_TF_ThreadMgr, None, CLSCTX_INPROC_SERVER)?;
    let app = tm.Activate()?;
    let doc = tm.CreateDocumentMgr()?;
    let mut ctx = None;
    let mut cookie = 0;
    doc.CreateContext(app, 0, None, &mut ctx, &mut cookie)?;
    let ctx = ctx.unwrap();
    doc.Push(&ctx)?;
    let id = tm.cast::<ITfClientId>()?.GetClientId(&CLSID)?;
    // Exercise a real TSF document without registering a keyboard on the user's PC.
    let svc: ITfTextInputProcessorEx = Service {
        reject_direct: force_composition,
        id: Cell::new(id),
        ..Default::default()
    }
    .into();
    let tip = svc.cast::<ITfTextInputProcessor>()?;
    let sink = svc.cast::<ITfKeyEventSink>()?;
    SetKeyboardState(&[0; 256])?;
    for ch in b"TIEENGS VIEETJ DDUOWNGF ABC\x08 AAS\x1b ANHSS\x08 VIEETJJ\x08 " {
        let k = WPARAM(*ch as usize);
        let eat = sink.OnTestKeyDown(&ctx, k, LPARAM(0))?.as_bool();
        let handled = eat && sink.OnKeyDown(&ctx, k, LPARAM(0))?.as_bool();
        assert_eq!(handled, *ch != b' ', "key {ch}, eat {eat}");
    }
    let mut keys = [0; 256];
    keys[VK_CONTROL.0 as usize] = 128;
    SetKeyboardState(&keys)?;
    assert!(!sink.OnTestKeyDown(&ctx, WPARAM(65), LPARAM(0))?.as_bool());
    let out = Rc::new(RefCell::new(String::new()));
    let composing = Rc::new(Cell::new(false));
    let read: ITfEditSession = Read {
        composing: composing.clone(),
        ctx: ctx.clone(),
        out: out.clone(),
    }
    .into();
    ctx.RequestEditSession(id, &read, TF_ES_SYNC | TF_ES_READ)?
        .ok()?;
    assert_eq!(*out.borrow(), "tiếngviệtđườngabaasánhviệt");
    SetKeyboardState(&[0; 256])?;
    let host = |text, pos, erase| -> Result<()> {
        let edit: ITfEditSession = HostEdit {
            ctx: ctx.clone(),
            text,
            pos,
            erase,
        }
        .into();
        ctx.RequestEditSession(id, &edit, TF_ES_SYNC | TF_ES_READWRITE)?
            .ok()
    };
    let press = |ch: u8| -> Result<()> {
        let key = WPARAM(ch as usize);
        assert!(sink.OnTestKeyDown(&ctx, key, LPARAM(0))?.as_bool());
        assert!(sink.OnKeyDown(&ctx, key, LPARAM(0))?.as_bool());
        Ok(())
    };
    let expect = |s: &str| -> Result<()> {
        ctx.RequestEditSession(id, &read, TF_ES_SYNC | TF_ES_READ)?
            .ok()?;
        assert_eq!(*out.borrow(), s);
        Ok(())
    };
    host(Some(""), 0, 0)?;
    for &key in b"GACHJ" {
        press(key)?;
    }
    expect("gạch")?;
    assert_eq!(
        composing.get(),
        force_composition,
        "unexpected composition while typing"
    );
    sink.OnSetFocus(false)?;
    expect("gạch")?;
    assert!(!composing.get());
    sink.OnSetFocus(true)?;
    if !force_composition {
        host(Some(""), 0, 0)?;
        for &key in b"ANHS" {
            press(key)?;
        }
        expect("ánh")?;
        assert!(!composing.get());
        // An app can replace the word while keeping the same caret offset.
        host(Some("abc"), 3, 0)?;
        press(b'N')?;
        expect("abcn")?;
        sink.OnSetFocus(false)?;
        sink.OnSetFocus(true)?;
    }
    for pos in 0..=3 {
        host(Some("Ảnh sao đêm cho con."), pos, 0)?;
        press(b'S')?;
        expect("Ánh sao đêm cho con.")?;
        press(b'R')?;
        expect("Ảnh sao đêm cho con.")?;
    }
    host(Some("goc "), 4, 0)?;
    for pos in [4, 3] {
        assert!(!sink.OnKeyDown(&ctx, WPARAM(8), LPARAM(0))?.as_bool());
        host(None, pos, 1)?;
    }
    expect("go")?;
    press(b'X')?;
    expect("gõ")?;
    host(Some("Ảnh"), 3, 0)?;
    press(8)?;
    expect("Anh")?;
    for (word, key, expected) in [
        ("tôi đi ăn cơm đay ", b'A', "tôi đi ăn cơm đây"),
        ("day ", b'D', "đay"),
    ] {
        let pos = word.encode_utf16().count() as i32;
        host(Some(word), pos, 0)?;
        assert!(!sink.OnKeyDown(&ctx, WPARAM(8), LPARAM(0))?.as_bool());
        host(None, pos, 1)?;
        press(key)?;
        expect(expected)?;
    }
    press(b'A')?;
    expect("đây")?;
    press(8)?;
    expect("đay")?;
    press(8)?;
    expect("day")?;
    press(b'A')?;
    expect("dây")?;
    host(Some("đây"), 3, 0)?;
    press(8)?;
    expect("đay")?;
    press(8)?;
    expect("day")?;
    press(b'A')?;
    expect("dây")?;
    host(Some(""), 0, 0)?;
    for key in b"UUW" {
        press(*key)?
    }
    expect("ưu")?;
    sink.OnSetFocus(false)?;
    host(Some(""), 0, 0)?;
    for key in b"THEESE" {
        press(*key)?
    }
    expect("thée")?;
    press(8)?;
    expect("thế")?;
    press(8)?;
    expect("thê")?;
    sink.OnSetFocus(false)?;
    host(Some(""), 0, 0)?;
    for k in b"GOXC" {
        press(*k)?;
    }
    expect("gõc")?;
    press(8)?;
    expect("gõ")?;
    sink.OnSetFocus(false)?;
    for (text, sequence, expected) in [
        ("day ", "DA", "đây"),
        ("trỉ ", "EEN", "triển"),
        ("Vị ", "EET", "Việt"),
        ("hò ", "AN", "hoàn"),
        ("tí ", "EENG", "tiếng"),
        ("gõc ", "OS", "gốc"),
        ("nuoc ", "WS", "nước"),
        ("duong ", "DWF", "đường"),
    ] {
        let pos = text.encode_utf16().count() as i32;
        host(Some(text), pos, 0)?;
        assert!(!sink.OnKeyDown(&ctx, WPARAM(8), LPARAM(0))?.as_bool());
        host(None, pos, 1)?;
        for k in sequence.bytes() {
            press(k)?;
        }
        expect(expected)?;
    }
    host(Some("Xin "), 4, 0)?;
    for key in b"CHAO " {
        press(*key)?;
    }
    expect("Xin chào ")?;
    press(8)?;
    expect("Xin chao")?;
    host(Some(""), 0, 0)?;
    for key in b"KHOGN " {
        press(*key)?;
    }
    expect("không ")?;
    host(Some("Hôm nay trời "), 13, 0)?;
    SetKeyboardState(&keys)?;
    assert!(!sink.OnTestKeyDown(&ctx, WPARAM(32), LPARAM(0))?.as_bool());
    SetKeyboardState(&[0; 256])?;
    expect("Hôm nay trời ")?;
    host(Some(""), 0, 0)?;
    let mut bindings = shortcuts::DEFAULT;
    bindings[shortcuts::ERASE] = 116;
    bindings[shortcuts::RESTORE] = 117;
    assert!(shortcuts::save(&bindings));
    host(Some("Hôm nay trời "), 13, 0)?;
    SetKeyboardState(&keys)?;
    assert!(!sink.OnTestKeyDown(&ctx, WPARAM(32), LPARAM(0))?.as_bool());
    SetKeyboardState(&[0; 256])?;
    expect("Hôm nay trời ")?;
    host(Some(""), 0, 0)?;
    for key in b"THEESE" {
        press(*key)?
    }
    press(116)?;
    expect("thế")?;
    press(117)?;
    expect("thees")?;
    assert!(shortcuts::save(&shortcuts::DEFAULT));
    host(Some(""), 0, 0)?;
    for key in b"BACKSPACE" {
        press(*key)?;
    }
    expect("backspace")?;
    let original = settings::read();
    for mode in [0, smart::VNI, smart::JOINED, smart::VNI | smart::JOINED] {
        settings::write(mode | smart::ACCENTS | smart::SPELL);
        for vk in [32, 0xbe, 0xbc, 13] {
            sink.OnSetFocus(false)?;
            host(Some("toi "), 4, 0)?;
            press(b'D')?;
            press(b'I')?;
            let key = WPARAM(vk);
            assert!(sink.OnTestKeyDown(&ctx, key, LPARAM(0))?.as_bool());
            assert_eq!(sink.OnKeyDown(&ctx, key, LPARAM(0))?.as_bool(), vk != 13);
            expect(match vk {
                32 => "tôi đi ",
                0xbe => "tôi đi.",
                0xbc => "tôi đi,",
                _ => "tôi đi",
            })?;
            if vk != 13 {
                press(8)?;
                expect("toi di")?;
            }
        }
    }
    for flag in [smart::DEFAULTS, smart::DEFAULTS | smart::JOINED] {
        sink.OnSetFocus(false)?;
        settings::write(flag);
        let prefix = "không có từ điển tiếng Anh ";
        host(Some(prefix), prefix.encode_utf16().count() as i32, 0)?;
        for key in b"HAY" {
            press(*key)?;
        }
        expect("không có từ điển tiếng Anh hay")?;
        if sink.OnTestKeyDown(&ctx, WPARAM(32), LPARAM(0))?.as_bool() {
            let handled = sink.OnKeyDown(&ctx, WPARAM(32), LPARAM(0))?.as_bool();
            expect(if handled {
                "không có từ điển tiếng Anh hay "
            } else {
                "không có từ điển tiếng Anh hay"
            })?;
        }
    }
    for (mode, keys, expected) in [
        (0, &b"NMAF"[..], "nmà"),
        (0, b"DDAAYNEF", "đâynè"),
        (0, b"TEST", "tét"),
        (0, b"TESTING", "testing"),
        (0, b"WINDOWS", "windows"),
        (0, b"WINDOWWS", "windows"),
        (0, b"RELEASE", "release"),
        (smart::VNI, b"NMA2", "nmà"),
        (smart::VNI, b"D9A6YNE2", "đâynè"),
        (
            0,
            b"APSDUNGJCHOCARCAAUDAIFNHUWVAAYJLUOONNHADDAAYNEF",
            "ápdụngchocảcâudàinhưvậyluônnhađâynè",
        ),
        (
            smart::VNI,
            b"AP1DUNG5CHOCA3CA6UDAI2NHU7VA6Y5LUO6NNHAD9A6YNE2",
            "ápdụngchocảcâudàinhưvậyluônnhađâynè",
        ),
    ] {
        sink.OnSetFocus(false)?;
        host(Some(""), 0, 0)?;
        settings::write(smart::JOINED | mode);
        for k in keys {
            press(*k)?;
        }
        expect(expected)?;
    }
    for (mode, keys) in [(0, "EEN"), (smart::VNI, "E6N")] {
        for flag in [mode, mode | smart::JOINED] {
            settings::write(flag);
            sink.OnSetFocus(false)?;
            host(Some("phát trỉ "), 9, 0)?;
            assert!(!sink.OnKeyDown(&ctx, WPARAM(8), LPARAM(0))?.as_bool());
            host(None, 9, 1)?;
            for k in keys.bytes() {
                press(k)?;
            }
            expect("phát triển")?;
        }
    }
    settings::write(original);
    sink.OnSetFocus(false)?;
    host(Some("hai éc sau"), 6, -2)?;
    press(27)?;
    expect("hai esc sau")?;
    press(8)?;
    expect("hai éc sau")?;
    host(Some("naòp"), 4, 0)?;
    press(8)?;
    expect("nào")?;
    host(Some(""), 0, 0)?;
    for k in b"NAOFP" {
        press(*k)?;
    }
    expect("naòp")?;
    press(8)?;
    expect("nào")?;
    sink.OnSetFocus(false)?;
    host(Some(""), 0, 0)?;
    press(b'W')?;
    expect("ư")?;
    press(b'W')?;
    expect("w")?;
    settings::TEST_FLAGS.set(smart::DEFAULTS & !smart::CAPS);
    let saved = settings::macros();
    assert!(settings::save_macros("dc=được\nđc=được\nddc=phím"));
    for (mode, keys) in [
        (0, "DC"),
        (0, "DDC"),
        (smart::VNI, "DC"),
        (smart::VNI, "D9C"),
    ] {
        for shift in [false, true] {
            sink.OnSetFocus(false)?;
            host(Some("xin "), 4, 0)?;
            settings::TEST_FLAGS.set(smart::ABBR | mode);
            for k in keys.bytes() {
                press(k)?;
            }
            let mut state = [0; 256];
            if shift {
                state[VK_SHIFT.0 as usize] = 128;
            }
            SetKeyboardState(&state)?;
            let enter = WPARAM(13);
            assert!(sink.OnTestKeyDown(&ctx, enter, LPARAM(0))?.as_bool());
            assert!(!sink.OnKeyDown(&ctx, enter, LPARAM(0))?.as_bool());
            expect("xin được")?;
            assert!(!sink.OnTestKeyDown(&ctx, enter, LPARAM(0))?.as_bool());
            SetKeyboardState(&[0; 256])?;
        }
    }
    assert!(settings::save_macros(&saved));
    settings::TEST_FLAGS.set(smart::DEFAULTS & !smart::CAPS);
    let mut symbols = std::collections::BTreeSet::new();
    for shift in [false, true] {
        for vk in 0..=255 {
            let Some(c) = telex::typing::symbol(vk, shift) else {
                continue;
            };
            sink.OnSetFocus(false)?;
            host(Some(""), 0, 0)?;
            press(b'K')?;
            press(b'O')?;
            let mut state = [0; 256];
            if shift {
                state[16] = 128;
            }
            SetKeyboardState(&state)?;
            let result = press(vk as u8);
            SetKeyboardState(&[0; 256])?;
            result?;
            expect(&format!("không{c}"))?;
            symbols.insert(c);
        }
    }
    assert_eq!(symbols.len(), 32);
    settings::TEST_FLAGS.set((smart::DEFAULTS & !smart::CAPS) | smart::VNI);
    for (keys, out) in [
        ("TIENG61", "tiếng"),
        ("VIET65", "việt"),
        ("A11\u{8}", "á"),
        ("A66\u{8}", "â"),
        ("A1\u{1b}", "a1"),
        ("KO,", "không,"),
        ("WW", "ww"),
    ] {
        sink.OnSetFocus(false)?;
        host(Some(""), 0, 0)?;
        for c in keys.bytes() {
            press(if c == b',' { 188 } else { c })?
        }
        expect(out)?;
    }
    sink.OnSetFocus(false)?;
    host(Some("Ảnh sao đêm"), 2, 0)?;
    press(b'1')?;
    expect("Ánh sao đêm")?;
    host(Some("day"), 3, 0)?;
    press(b'9')?;
    press(b'6')?;
    expect("đây")?;
    assert!(!sink.OnTestKeyDown(&ctx, WPARAM(97), LPARAM(0))?.as_bool());
    sink.OnSetFocus(false)?;
    settings::TEST_FLAGS.set(smart::DEFAULTS);
    host(Some("xin! "), 5, 0)?;
    press(b'K')?;
    press(b'O')?;
    press(b' ')?;
    expect("xin! Không ")?;
    press(8)?;
    expect("xin! Ko")?;
    host(Some(""), 0, 0)?;
    press(b'N')?;
    expect("N")?;
    sink.OnSetFocus(false)?;
    let mut alt = [0; 256];
    alt[VK_MENU.0 as usize] = 128;
    SetKeyboardState(&alt)?;
    press(b'Z')?;
    SetKeyboardState(&[0; 256])?;
    assert!(!sink.OnTestKeyDown(&ctx, WPARAM(65), LPARAM(0))?.as_bool());
    SetKeyboardState(&alt)?;
    press(b'Z')?;
    SetKeyboardState(&[0; 256])?;
    assert!(sink.OnTestKeyDown(&ctx, WPARAM(65), LPARAM(0))?.as_bool());
    tip.Deactivate()?;
    doc.Pop(TF_POPF_ALL)?;
    tm.Deactivate()
}
static TSF_TEST: std::sync::Mutex<()> = std::sync::Mutex::new(());
#[test]
fn tsf() -> Result<()> {
    let _lock = TSF_TEST.lock().unwrap();
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let result = document(false);
        CoUninitialize();
        assert_eq!(DllCanUnloadNow(), S_OK);
        result
    }
}

#[test]
fn rejected_direct_writes_use_composition() -> Result<()> {
    let _lock = TSF_TEST.lock().unwrap();
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let result = document(true);
        CoUninitialize();
        result
    }
}
#[test]
fn desktop_skips_icon_views_but_not_rename_fields() {
    for (class, skip) in [
        ("Progman", true),
        ("WorkerW", true),
        ("SHELLDLL_DefView", true),
        ("SysListView32", true),
        ("Edit", false),
        ("RichEdit20W", false),
        ("Chrome_WidgetWin_1", false),
    ] {
        assert_eq!(
            shell_surface(&class.encode_utf16().collect::<Vec<_>>()),
            skip
        );
    }
}
