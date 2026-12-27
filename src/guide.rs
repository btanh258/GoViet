//! One source for the reader and the matching control's hover help.
use super::*;
use assist::{ABBR, CAPS, ESC};
use assist::{ACCENTS, SPELL};
use shortcuts as key;

pub struct Topic {
    pub title: &'static str,
    pub targets: &'static [i32],
    pub summary: &'static str,
    pub detail: &'static str,
    pub example: &'static str,
}
pub const TOPICS:&[Topic]=&[
    Topic{title:"Gõ Telex",targets:&[EDIT,VI,TELEX],
    summary:"Dùng chữ cái để đặt dấu ngay sau nguyên âm hoặc ở cuối từ.",
    detail:"aa → â     aw → ă     dd → đ     ee → ê\noo → ô     ow → ơ     uw → ư     uuw → ưu\n\ns sắc, f huyền, r hỏi, x ngã, j nặng.\nNhấn z để bỏ dấu thanh.\n\nGõ lặp phím dấu để lấy chữ cái. Nhấn ngay {2} để khôi phục dấu.",
    example:"Tieengs Vieetj → Tiếng Việt\nthế + e → thée → {2} → thế"},
    Topic{title:"Gõ VNI",targets:&[VNI],
    summary:"Chọn VNI trong Gõ thử. Dùng hàng số phía trên bàn phím để đặt dấu.",
    detail:"1 sắc, 2 huyền, 3 hỏi, 4 ngã, 5 nặng.\n6 tạo â, ê, ô. 7 tạo ơ, ư. 8 tạo ă. 9 tạo đ.\n0 bỏ dấu thanh.\n\nGõ lặp để lấy lại số. Nhấn ngay {2} để khôi phục dấu. Bàn phím số bên phải luôn nhập số.",
    example:"Tieng61 Viet65 → Tiếng Việt\na11 → a1 → {2} → á"},
    Topic{title:"Sửa từ đã gõ",targets:&[],
    summary:"Nhấp vào giữa hoặc cuối từ rồi gõ phím đổi chữ hoặc dấu.",
    detail:"Bạn có thể sửa liên tiếp nhiều lần. Nếu vừa gõ xong, hãy xóa khoảng trắng sau từ trước khi sửa.\n\nKhi sửa, Gõ Việt đọc một đoạn ngắn quanh con trỏ và xử lý trên máy. Nếu ô nhập không hỗ trợ, hãy chọn từ rồi gõ lại.",
    example:"Telex    day + d + a → đây     Ảnh + s → Ánh\nVNI       day + 9 + 6 → đây     Ảnh + 1 → Ánh"},
    Topic{title:"Xóa và khôi phục",targets:&[ESC],
    summary:"Nhấn {2} ở cuối từ để xóa từng lớp dấu, rồi mới xóa chữ.",
    detail:"Muốn xóa cả từ, chọn từ rồi nhấn {2}.\n\nĐể khôi phục chữ gốc, nhấn {1} khi đang gõ. Với từ cũ, bật Khôi phục từ đã chọn, chọn một từ rồi nhấn {1}. Cách gõ dựng lại có thể khác lúc nhập. Nhấn ngay {2} để lấy lại từ cũ.",
    example:"đấy → đây → đay → day → da\nChọn éc → {1} → esc (Telex) hoặc e1c (VNI)"},
    Topic{title:"Hỗ trợ gõ",targets:&[SPELL,ACCENTS,CAPS,assist::JOINED],
    summary:"Trong Cài đặt → Nhập liệu, bật riêng từng tính năng bạn cần.",
    detail:"Bật Sửa chính tả để đổi khogn → không. Tự thêm dấu dựa vào các từ xung quanh. Nhấn {2} ngay sau Space để hoàn tác.\n\nTự viết hoa đầu câu áp dụng cả khi xuống dòng. Bật Gõ liền có dấu để viết đâynè hoặc kéo dài âm như hàiiiiii.",
    example:"toi di → tôi đi     toi nay → tối nay\ncu toi → củ tỏi"},
    Topic{title:"Gõ tắt",targets:&[ABBR,options::TABLE],
    summary:"Mở Gõ tắt, bật tính năng rồi chọn + Thêm. Nhập mã và nội dung, bấm Áp dụng.",
    detail:"Mã gồm 1–16 chữ cái, có thể có dấu. Nội dung dài tối đa 60 ký tự. Bấm vào một dòng để sửa.\n\nNhấn Space, dấu câu hoặc Enter sau mã. Enter thay mã trước khi gửi và không thêm khoảng trắng. Nhấn {2} ngay sau Space để lấy lại mã.",
    example:"Lưu dc=được và đc=địa chỉ.\nGõ dc rồi nhấn Space → được"},
    Topic{title:"Phím tắt",targets:&[KEYS,COPY,CLEAR],
    summary:"Mở Phím tắt, chọn thao tác rồi nhấn tổ hợp mới. Gõ Việt lưu ngay.",
    detail:"Dùng F1–F12 hoặc Ctrl hay Alt kèm chữ, số hay phím chức năng. Riêng Đổi Việt / Anh có thể dùng Alt + Shift. Thả cả hai phím để đổi.\n\nTrong Gõ thử, dùng {4} để sao chép vùng chọn, {9} để sao chép tất cả và {7} để hoàn tác.",
    example:"Bấm Hủy để dừng ghi phím. Chọn Đặt lại tất cả để về phím mặc định."},
    Topic{title:"Bật bộ gõ",targets:&[PORTABLE,EN,options::ADMIN,options::LOGIN,options::LANGUAGE,options::THEME],
    summary:"Trong Gõ thử, chọn Bật bộ gõ. Dùng {8} để đổi giữa gõ tiếng Việt (V) và gõ tiếng Anh (E).",
    detail:"Bấm X để thu vào khay. Nhấp V/E để đổi chế độ, nhấp đúp để mở, bấm phải để thoát. Nếu không gõ được dấu, nhấn Win + Space chọn ENG (US).\n\nCài đặt → Hệ thống có Khởi động cùng Windows và Quyền quản trị. Đổi ngôn ngữ, chủ đề và màu trong Giao diện.",
    example:"Mở Notepad và chọn Telex. Gõ Tieengs Vieetj → Tiếng Việt."},
    Topic{title:"Đổi tên tệp",targets:&[],
    summary:"Chọn tệp trên Desktop hoặc trong File Explorer. Nhấn F2, gõ tên mới rồi nhấn Enter để lưu.",
    detail:"Khi từ vừa gõ có dấu, nhấn {1} để lấy lại phím gốc. Nhấn Esc lần nữa để hủy đổi tên.\n\nNếu chưa nhập gì hoặc chữ đã ở dạng gốc, Esc hủy ngay. Giữ nguyên phần đuôi tệp khi sửa tên.",
    example:"Vieetj hoặc Vie65t → Việt\n{1} → Vieetj hoặc Vie65t → Esc để hủy"},
    Topic{title:"Sao lưu và cập nhật",targets:&[options::BACKUP,options::AUTO_BACKUP,options::RESTORE,options::UPDATE,options::AUTO,options::WIPE,options::GITHUB],
    summary:"Mở Cài đặt → Dữ liệu và phiên bản. Cả hai cách sao lưu đều dùng GoViet.gvbackup.",
    detail:"Tệp chứa thiết lập, phím tắt và bảng gõ tắt. Tệp không mã hóa, hãy chọn thư mục riêng tư.\n\nSao lưu tự động ghi lại tệp khi đổi thiết lập và trước khi cập nhật. Bấm Cập nhật để lấy bản mới từ GitHub. Bản nháp vẫn được giữ.",
    example:"Trên máy mới, mở Gõ Việt → Khôi phục rồi chọn GoViet.gvbackup hoặc bản .gvbackup cũ."},
];

const TOPICS_EN:&[Topic; TOPICS.len()]=&[
    Topic{title:"Telex",targets:&[EDIT,VI,TELEX],
    summary:"Use letters to add a tone after the vowel or at the end of the word.",
    detail:"aa → â     aw → ă     dd → đ     ee → ê\noo → ô     ow → ơ     uw → ư     uuw → ưu\n\ns sắc, f huyền, r hỏi, x ngã, j nặng.\nPress z to remove the tone.\n\nRepeat an accent key to type the letter. Press {2} right away to restore the accent.",
    example:"Tieengs Vieetj → Tiếng Việt\nthế + e → thée → {2} → thế"},
    Topic{title:"VNI",targets:&[VNI],
    summary:"Select VNI in Type. Use the top row of digits for accents.",
    detail:"1 sắc, 2 huyền, 3 hỏi, 4 ngã, 5 nặng.\n6 creates â, ê, ô. 7 creates ơ, ư. 8 creates ă. 9 creates đ. 0 clears the tone.\n\nRepeat a key to type the digit. Press {2} immediately to restore the accent. The numeric keypad always types digits.",
    example:"Tieng61 Viet65 → Tiếng Việt\na11 → a1 → {2} → á"},
    Topic{title:"Edit earlier words",targets:&[],
    summary:"Click inside a word or at its end, then type a key to change a letter or tone.",
    detail:"You can make several changes in succession. If you just typed the word, remove the space after it before editing.\n\nGõ Việt processes a short section near the cursor locally. In unsupported fields, select the word and retype it.",
    example:"Telex    day + d + a → đây     Ảnh + s → Ánh\nVNI       day + 9 + 6 → đây     Ảnh + 1 → Ánh"},
    Topic{title:"Erase and restore",targets:&[ESC],
    summary:"Press {2} at the end of a word to remove accents one layer at a time before deleting letters.",
    detail:"Select a whole word and press {2} to delete it.\n\nPress {1} while typing to recover the original keys. For earlier text, enable Restore selected word, select one word and press {1}. The reconstructed keys may differ. Press {2} immediately to undo.",
    example:"đấy → đây → đay → day → da\nSelect éc → {1} → esc (Telex) or e1c (VNI)"},
    Topic{title:"Typing options",targets:&[SPELL,ACCENTS,CAPS,assist::JOINED],
    summary:"Open Settings → Typing to turn individual features on or off.",
    detail:"Spell check fixes errors such as khogn → không. Add accents uses nearby words for context. Press {2} immediately after Space to undo.\n\nAuto-capitalize sentences also works on new lines. Use Joined words to type đâynè or stretch vowels as in hàiiiiii.",
    example:"toi di → tôi đi     toi nay → tối nay\ncu toi → củ tỏi"},
    Topic{title:"Expansions",targets:&[ABBR,options::TABLE],
    summary:"Open Expansions, enable text expansion and select + Add. Enter a shortcut and replacement, then click Apply.",
    detail:"Use 1–16 letters, including accented letters, and up to 60 replacement characters. Click a row to edit it.\n\nType a shortcut followed by Space, punctuation or Enter. Enter expands before sending without adding a space. Press {2} right after Space to undo.",
    example:"Save dc=được and đc=địa chỉ.\nType dc and press Space → được"},
    Topic{title:"Shortcuts",targets:&[KEYS,COPY,CLEAR],
    summary:"Open Shortcuts, select an action and press a new key combination. Changes are saved immediately.",
    detail:"Use F1–F12 or Ctrl or Alt with a letter, digit or function key. To switch input modes, you can also assign Alt + Shift. Release both keys to switch.\n\nIn Type, press {4} to copy a selection, {9} to copy all or {7} to undo.",
    example:"Click Cancel to stop recording. Use Reset all to restore the defaults."},
    Topic{title:"Enable typing",targets:&[PORTABLE,EN,options::ADMIN,options::LOGIN,options::LANGUAGE,options::THEME],
    summary:"Enable typing in Type. Press {8} to switch between Vietnamese (V) and English (E).",
    detail:"Click X to hide in the tray. Click V/E to switch, double-click to reopen or right-click to exit. If accents fail, use Win + Space to select ENG (US).\n\nSettings → System controls startup and administrator access. Change language, theme and colors under Appearance.",
    example:"Select Telex and open Notepad. Type Tieengs Vieetj → Tiếng Việt."},
    Topic{title:"Rename files",targets:&[],
    summary:"Select a file on the desktop or in File Explorer. Press F2, type the new name and press Enter to save.",
    detail:"If you just added accents, press {1} to recover the original keys. Press Esc again to cancel renaming.\n\nIf the text is already literal or you have not typed anything, Esc cancels immediately. Keep the file extension intact.",
    example:"Vieetj or Vie65t → Việt\n{1} → Vieetj or Vie65t → Esc to cancel"},
    Topic{title:"Backup and updates",targets:&[options::BACKUP,options::AUTO_BACKUP,options::RESTORE,options::UPDATE,options::AUTO,options::WIPE,options::GITHUB],
    summary:"Open Settings → Data and updates. Both backup modes use GoViet.gvbackup.",
    detail:"The file contains preferences, shortcuts and expansions. Keep it in a private folder because it is unencrypted.\n\nAutomatic backup replaces the file after changes and before updates. Click Update to get the latest release from GitHub. Your draft is kept.",
    example:"On a new PC, open Gõ Việt and select Restore. Choose GoViet.gvbackup or an older .gvbackup file."},
];

pub fn topics() -> &'static [Topic] {
    if english_ui() {
        TOPICS_EN
    } else {
        TOPICS
    }
}
pub fn expand(s: &str) -> String {
    let mut text = s.to_owned();
    let keys = panels::BINDINGS.get();
    for (i, k) in keys.into_iter().enumerate() {
        if !text.contains('{') {
            break;
        }
        text = text.replace(&format!("{{{i}}}"), &key::name(k));
    }
    text
}
pub fn hint(id: i32) -> String {
    let tip = match id {
        EXPANSIONS|panels::TO_TABLE=>ui("Tìm, sắp xếp, thêm hoặc sửa mã gõ tắt. Nhập và xuất tệp TXT.","Search, sort, add or edit text expansions. Import and export TXT files."),
        QUICK_THEME=>ui("Đổi nhanh sáng hoặc tối. Chọn Theo hệ thống trong Cài đặt → Giao diện.","Switch light or dark mode. Choose System in Settings → Appearance."),
        panels::INPUT_HELP|panels::INPUT=>ui("Bật hoặc tắt sửa lỗi, thêm dấu và các hỗ trợ gõ.","Choose spelling, accents and typing assistance."),
        panels::APPEARANCE=>ui("Chọn ngôn ngữ, chủ đề và màu ứng dụng.","Choose language, theme and colors."),
        panels::SYSTEM|OPEN_SYSTEM=>ui("Khởi động cùng Windows và quyền quản trị.","Manage startup and administrator access."),
        panels::DATA=>ui("Xem phiên bản và dự án GitHub, sao lưu, khôi phục, cập nhật và đặt lại.","View the version and GitHub project, manage backups, restore, update or reset."),
        options::GITHUB=>ui("Mở github.com/btanh258/GoViet để xem mã nguồn và bản phát hành. Từ điển bổ sung từ Wiktionary tiếng Việt qua banhmi-collab, CC BY-SA 4.0.","Open github.com/btanh258/GoViet for source and releases. Supplement adapted from Vietnamese Wiktionary via banhmi-collab, CC BY-SA 4.0."),
        panels::HELP_SEARCH=>ui("Tìm trong tiêu đề, mô tả và ví dụ. Có thể bỏ dấu khi tìm.","Search titles, descriptions and examples with or without accents."),
        panels::TRY=>ui("Quay lại ô gõ thử, giữ nguyên bản nháp.","Return to the editor with your draft intact."),
        options::LIGHT..=options::SYSTEM_THEME=>ui("Chọn sáng, tối hoặc tự đổi màu theo Windows.","Choose light, dark or follow Windows automatically."),
        options::SORT_CODE|options::SORT_VALUE=>ui("Sắp xếp theo cột. Bấm lần nữa để đảo thứ tự. Tệp xuất giữ thứ tự gốc.","Sort by this column. Click again to reverse. Export retains the original order."),
        options::STYLE=>ui("Chọn một chủ đề cố định hoặc Theo mùa để tự đổi mỗi hai tháng.","Pick a fixed theme or choose Seasonal to switch every two months."),
        options::THEME=>ui("Chọn Sáng, Tối hoặc Theo hệ thống. Theo hệ thống tự đổi màu khi bạn đổi chế độ màu ứng dụng trong Windows.","Choose Light, Dark or System. System follows the Windows app color mode automatically."),
        SPELL=>ui("Sửa lỗi chính tả khi bấm Space. Nhấn {2} ngay để hoàn tác.","Correct spelling on Space. Press {2} immediately to undo."),
        ACCENTS=>ui("Thêm dấu theo ngữ cảnh khi kết thúc từ. Ưu tiên gõ tắt.","Add accents based on context at word boundaries. Expansions take priority."),
        CAPS=>ui("Viết hoa chữ đầu câu và đầu dòng.","Capitalize the first letter of a sentence or line."),
        ESC=>ui("Chọn một từ rồi nhấn {1} để lấy phím gốc. Nhấn {2} ngay để hoàn tác.","Select a word and press {1} to recover keystrokes. Press {2} immediately to undo."),
        COPY=>ui("Sao chép toàn bộ bản nháp. Dùng {4} để chỉ sao chép phần đã chọn.","Copy the whole draft. Use {4} to copy only the selected text."),
        EN=>ui("Gõ tiếng Anh và giữ nguyên phím đã nhập.","Type English without converting keystrokes."),
        assist::JOINED=>ui("Gõ đâynè, hàiiiiii. Với Telex, gõ theem theme rồi Space để có thêm theme. test đứng riêng thành tét, unit test giữ nguyên.","Type joined words and stretch vowels. With Telex, type theem theme and press Space for thêm theme. A standalone test becomes tét, while unit test stays unchanged."),
        OPTIONS=>ui("Chọn ngôn ngữ và giao diện, gõ liền có dấu, quản lý gõ tắt, sao lưu và cập nhật.","Choose language and theme, enable joined words and manage expansions, backups and updates."),
        options::IMPORT=>ui("Bấm Duyệt để chọn TXT UTF-8, mỗi dòng một mã=nội dung. Xác nhận để thay và lưu cả bảng.","Click Browse to choose a UTF-8 TXT file with one shortcut=replacement per line. Confirm to replace the table."),
        options::EXPORT=>ui("Xuất TXT UTF-8. Lần đầu mở thư mục chứa GoViet.exe, sau đó nhớ cả thư mục và tên tệp xuất thành công gần nhất. Nhập cũng mở thư mục này.","Export UTF-8 TXT. Starts in the GoViet.exe folder and remembers the last successful export folder and file name. Import opens the same folder."),
        options::BACKUP=>ui("Lưu GoViet.gvbackup nén, không mã hóa. Chứa thiết lập, phím tắt, gõ tắt. Không gồm chương trình hay bản nháp.","Save a compressed, unencrypted GoViet.gvbackup with preferences, shortcuts and expansions. Excludes the app and draft."),
        options::AUTO_BACKUP=>ui("Ghi đè GoViet.gvbackup sau thay đổi và trước cập nhật. Nếu lỗi, tự thử lại khi ổ kết nối lại. Tắt rồi bật để đổi đường dẫn.","Replace GoViet.gvbackup after changes and before updates. Retry failed backups on drive reconnection. Turn off and on to change location."),
        options::SEARCH=>ui("Tìm mã hoặc nội dung có dấu hay không dấu. Ở chế độ V, bạn có thể gõ Telex hoặc VNI. Xuất vẫn lưu toàn bộ bảng.","Search with or without accents. Use Telex or VNI in Vietnamese mode. Export includes the full table."),
        EDIT_BAR=>ui("Cuộn để xem các dòng khác trong bản nháp.","Scroll to see other lines of your draft."),
        options::SCROLL=>ui("Lăn chuột, kéo thanh cuộn hoặc bấm vào rãnh để xem thêm mã.","Use the wheel, drag the thumb or click the track to see more shortcuts."),
        options::CLEAR_SEARCH=>ui("Xóa từ tìm kiếm để xem toàn bộ bảng.","Clear the search to show all shortcuts."),
        options::ADD=>ui("Nhập mã và nội dung rồi chọn Áp dụng để thêm vào bảng.","Enter the shortcut and replacement, then select Apply."),
        options::DROP..=options::END=>ui("Kiểm tra mã và nội dung rồi chọn Xóa mã. Chọn Hủy để giữ lại.","Review this shortcut and its replacement, then choose Delete or Cancel."),
        options::TABLE..=options::LAST if options::is_value(id)=>ui("Nội dung thay cho mã bên trái, tối đa 60 ký tự. Chế độ V hỗ trợ Telex và VNI.","Replacement for the shortcut on the left, up to 60 characters. Telex and VNI work in Vietnamese mode."),
        options::TABLE..=options::LAST=>ui("Nhập 1–16 chữ cái. Để có đc, gõ ddc (Telex) hoặc d9c (VNI). Chuyển sang E để nhập nguyên phím. Không phân biệt hoa thường.","Enter 1–16 letters. Type ddc (Telex) or d9c (VNI) for đc. Switch to E to enter literal keys. Matching ignores case."),
        options::WIPE=>ui("Xóa cấu hình, phím tắt và bảng gõ tắt. Giữ bản nháp.","Reset preferences, startup, shortcuts and expansions. Keep the draft."),
        options::RESTORE=>ui("Chọn tệp .gvbackup. Xác nhận riêng để áp dụng ngay thiết lập hệ thống. Đổi quyền sẽ mở lại Gõ Việt và giữ bản nháp.","Select a .gvbackup file. Confirm separately to apply system settings now. Changing privileges restarts Gõ Việt with your draft."),
        options::ADMIN=>ui("Gõ trong cửa sổ quản trị. Từ chối UAC khi mở vẫn chạy quyền thường.","Type in elevated apps. Declining UAC at launch keeps standard access."),
        options::AUTO=>ui("Kiểm tra GitHub mỗi 24 giờ, kể cả khi chạy quyền quản trị. Tự tải và chuyển bản sau 10 giây không dùng chuột và bàn phím. Tắt để chỉ cập nhật thủ công.","Check GitHub every 24 hours, including in Administrator mode. Download and switch after 10 seconds without mouse or keyboard input. Turn off for manual updates only."),
        options::UPDATE=>ui("Kiểm tra GitHub và thay tệp EXE. Giữ bản nháp và thiết lập.","Check GitHub and replace the EXE. Keep your draft and preferences."),
        options::LANGUAGE=>ui("Chọn Tiếng Việt hoặc English cho giao diện. Chế độ gõ V/E vẫn giữ nguyên.","Choose Tiếng Việt or English for the interface. Your V/E typing mode stays the same."),
        options::LOGIN=>ui("Tự chạy ở khay và bật gõ tiếng Việt trên ENG (US) khi đăng nhập.","Start Vietnamese input in the tray on ENG (US) at sign-in."),
        PORTABLE if !portable::enabled()=>ui("Bật gõ ở ứng dụng khác và chuyển sang ENG (US) trong phiên này.","Enable typing in other apps and switch this session to ENG (US)."),
        EDIT|VI if vni()=>topics()[1].summary,
        PORTABLE if portable::enabled()=>ui("Tạm dừng gõ ở ứng dụng khác.","Pause typing in other apps."),
        HOME => ui("Quay lại ô gõ thử. Bản nháp vẫn được giữ khi đọc hướng dẫn hoặc đổi phím.","Return to the editor. Your draft is kept while you read the guide or change shortcuts."),
        GUIDE => ui("Cách dùng Telex, VNI và sửa từ cũ bằng chuột.","Learn Telex, VNI and how to edit earlier words."),
        CLEAR => ui("Xóa toàn bộ bản nháp trong ô thử. Dùng {7} để hoàn tác ngay.","Clear the editor. Press {7} right away to undo."),
        panels::RESET => ui("Đưa tất cả phím tắt về mặc định, giữ nguyên các tùy chọn gõ.","Reset all shortcuts without changing typing preferences."),
        panels::CANCEL => ui("Dừng ghi phím và giữ tổ hợp cũ.","Stop recording and keep the previous shortcut."),
        panels::BIND..=panels::END => return panels::binding_hint((id - panels::BIND) as usize),
        panels::TOPIC..=panels::TOPIC_END => topics()[(id - panels::TOPIC) as usize].summary,
        _ => topics()
            .iter()
            .find(|t| t.targets.contains(&id))
            .map_or("", |t| t.summary),
    };
    let action = match id {
        HOME => Some(key::HOME),
        GUIDE => Some(key::GUIDE),
        KEYS => Some(key::KEYS),
        COPY => Some(key::COPY_ALL),
        CLEAR => Some(key::CLEAR),
        VI | EN => Some(key::MODE),
        _ => None,
    };
    if let Some(i) = action {
        format!(
            "{} ({})\r\n{}",
            action_label(i),
            key::name(panels::BINDINGS.get()[i]),
            expand(tip)
        )
    } else {
        expand(tip)
    }
}
