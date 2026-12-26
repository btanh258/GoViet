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
    summary:"Gõ tiếng Việt bằng bàn phím chữ cái. Bạn có thể gõ dấu ngay sau nguyên âm hoặc cuối từ.",
    detail:"aa → â     aw → ă     dd → đ     ee → ê\noo → ô     ow → ơ     uw → ư     uuw → ưu\n\ns sắc, f huyền, r hỏi, x ngã, j nặng.\nNhấn z để bỏ dấu thanh và giữ nguyên dấu mũ, dấu râu. Phím Shift dùng để viết hoa.\n\nGõ lặp phím dấu để lấy lại chữ cái, như ánh + s → anhs. Nhấn {2} ngay sau đó để khôi phục dấu.",
    example:"Tieengs Vieetj → Tiếng Việt\nthế + e → thée → {2} → thế"},
    Topic{title:"Gõ VNI",targets:&[VNI],
    summary:"Chọn VNI trong Gõ thử. Dùng hàng số trên để đặt dấu. Bàn phím số bên phải luôn nhập số.",
    detail:"1 sắc, 2 huyền, 3 hỏi, 4 ngã, 5 nặng.\n6 tạo â, ê, ô. 7 tạo ơ, ư. 8 tạo ă. 9 tạo đ. 0 bỏ dấu thanh. Có thể đặt dấu cuối từ.\n\nA1 → Á. Nhấn {1} để trả lại A1. Dãy số riêng giữ nguyên. Gõ lặp số để lấy ký tự số. Nhấn ngay {2} để khôi phục dấu. Các chữ w, s, f, r, x, j và z luôn là chữ trong VNI.",
    example:"Tieng61 Viet65 → Tiếng Việt\na11 → a1 → {2} → á\na66 → a6 → {2} → â"},
    Topic{title:"Sửa từ đã gõ",targets:&[REVISE],
    summary:"Đặt con trỏ trong hoặc ngay cuối từ. Có thể nhấn liên tiếp nhiều phím để sửa cả chữ lẫn dấu.",
    detail:"Nhấp vào từ, rồi gõ phím đổi dấu. Nếu vừa gõ xong, có thể xóa khoảng trắng trước khi sửa.\n\nỞ ứng dụng khác, Gõ Việt chỉ đọc một đoạn ngắn quanh con trỏ lúc sửa. Nếu ô nhập không cho đọc hoặc con trỏ đã di chuyển, hãy chọn từ và gõ lại.",
    example:"Telex    day + d + a → đây     Ảnh + s → Ánh\nVNI       day + 9 + 6 → đây     Ảnh + 1 → Ánh"},
    Topic{title:"Xóa từng lớp dấu",targets:&[],
    summary:"Ở cuối từ, xóa dấu thanh trước, rồi đến dấu trên nguyên âm, gạch ngang của đ và cuối cùng mới xóa chữ.",
    detail:"Dùng {2}. Nếu c, ch, p hoặc t không hợp với dấu huyền, hỏi hoặc ngã, ký tự cuối được xóa trước. Ví dụ, gõc → gõ, naòp → nào. Cặp ươ trở về uo sau một lần xóa.\n\nNgay sau khi được tự sửa bằng Space, lần nhấn đầu tiên sẽ hoàn tác. Để xóa hẳn từ, chọn cả từ rồi nhấn {2}.",
    example:"đấy → đây → đay → day → da\nẢnh → Anh → An     Việt → Viêt → Viet"},
    Topic{title:"Sửa chính tả",targets:&[SPELL],
    summary:"Sửa một số lỗi đảo phím và cụm từ thường viết sai khi bạn nhấn Space. Nhấn {2} ngay để hoàn tác.",
    detail:"Bộ gõ xét từ vừa nhập và từ trước đó. Trong ô thử, một số dấu câu và Enter cũng kết thúc từ. Sau Enter, dùng {7} để hoàn tác trong ô thử.\n\nNếu muốn giữ cách viết riêng, hãy hoàn tác rồi bấm Space lần nữa. Tắt mục này khi cần gõ nguyên văn nhiều tên riêng.",
    example:"khogn → không\nsử lý → xử lý     giành dụm → dành dụm"},
    Topic{title:"Tự thêm dấu",targets:&[ACCENTS],
    summary:"Ưu tiên gõ tắt. Tự thêm dấu chỉ xét chữ chưa có dấu khi bấm Space, Enter hoặc dấu câu thông dụng.",
    detail:"Giữ nguyên từ đã đúng như “hay” trong “tiếng Anh hay sao”. Từ nhiều nghĩa chờ thêm ngữ cảnh. Gõ “toi di” được “tôi đi”, “toi nay” được “tối nay”, “cu toi” được “củ tỏi”.\n\nNhấn ngay {2} sau Space hoặc dấu câu để hoàn tác. Bấm Space lần nữa để giữ nguyên. Sửa chính tả có công tắc riêng.",
    example:"Toi dang lam viec → Tôi đang làm việc\nXin chao → Xin chào"},
    Topic{title:"Gõ tiếng Anh",targets:&[EN],
    summary:"Giữ nguyên chuỗi phím trong ô thử. Nhấn {8} để chuyển qua lại giữa tiếng Việt và tiếng Anh.",
    detail:"Chế độ Việt giữ nguyên nhiều từ tiếng Anh. Nhấn {1} trước khi cách để lấy lại các phím gốc. Biểu tượng V là tiếng Việt, E là tiếng Anh. Dùng {8} để chuyển chế độ.",
    example:"windows hoặc windowws → windows, release → release\nGõ aas rồi nhấn {1} để nhận lại aas."},
    Topic{title:"Soạn và sao chép",targets:&[CLEAR,COPY],
    summary:"Nút Sao chép lấy toàn bộ nội dung ô thử. Dùng {4} nếu chỉ muốn sao chép phần đang chọn.",
    detail:"Chọn tất cả bằng {3}, cắt bằng {5}, dán bằng {6} và hoàn tác bằng {7}. Dùng {9} để sao chép tất cả mà không đổi vùng chọn.\n\nXóa hết ({10}) làm trống ô thử. Dữ liệu sao chép đi vào clipboard theo thiết lập Windows. Hãy lưu bản nháp trước khi thoát.",
    example:"Gõ xong, bấm Sao chép. Mở ứng dụng đích rồi dùng lệnh Dán của ứng dụng đó."},
    Topic{title:"Bật bộ gõ",targets:&[PORTABLE,options::ADMIN],
    summary:"Gõ Việt chạy từ một tệp EXE và dùng ENG (US) trong phiên làm việc.",
    detail:"Bật Bộ gõ ở trang Gõ thử. Giữ Gõ Việt trong khay để gõ ở ứng dụng khác. Nếu phím dấu hiện thành chữ, dùng Win + Space để chọn ENG (US). Thoát hẳn để dừng gõ.\n\nĐể gõ trong cửa sổ quản trị, bật Quyền quản trị ở Cài đặt → Hệ thống rồi xác nhận với Windows.",
    example:"Chọn Telex, mở Notepad rồi gõ Tieengs Vieetj → Tiếng Việt."},
    Topic{title:"Đổi tên tệp",targets:&[],
    summary:"Chọn tệp trên Desktop hoặc trong File Explorer. Nhấn F2, nhập tên mới rồi nhấn Enter để lưu.",
    detail:"Khi từ vừa gõ có dấu, nhấn {1} để lấy lại chuỗi phím gốc. Nhấn Esc lần nữa để hủy đổi tên.\n\nNếu chưa gõ gì hoặc từ đã ở dạng gốc, Esc hủy ngay. Nhấn {2} để xóa từng lớp dấu.",
    example:"Gõ Vieetj hoặc Vie65t để có Việt.\nNhấn {1} để lấy lại Vieetj hoặc Vie65t."},
    Topic{title:"Đổi phím tắt",targets:&[KEYS],
    summary:"Mở Phím tắt, bấm vào thao tác rồi nhấn tổ hợp mới. Gõ Việt lưu ngay cho tài khoản Windows này.",
    detail:"Chọn F1–F12 hoặc Ctrl hay Alt kèm chữ, số hoặc phím chức năng.\n\nRiêng Đổi Việt / Anh nhận Alt + Shift khi thả cả hai phím. Nếu có thêm phím khác, Gõ Việt không đổi chế độ. Giữ ứng dụng ở khay. Kiểm tra xung đột với Windows.",
    example:"Phím mặc định có thể khôi phục bằng nút Đặt lại tất cả. Bấm Hủy để dừng ghi phím."},
    Topic{title:"Viết hoa",targets:&[CAPS],
    summary:"Viết hoa chữ đầu khi bắt đầu văn bản, xuống dòng hoặc gõ tiếp sau dấu câu.",
    detail:"Viết hoa sau dấu chấm kết câu, chấm hỏi, chấm than và đầu lời dẫn trong ngoặc kép sau dấu hai chấm. Dấu phẩy, chấm phẩy và hai chấm thông thường không kết thúc câu.\n\nKhi di chuyển con trỏ, Gõ Việt giữ chữ thường nếu chưa xác định được đầu câu.",
    example:"xin chào! bạn khỏe không? → Xin chào! Bạn khỏe không?"},
    Topic{title:"Gõ tắt",targets:&[ABBR,assist::JOINED,options::TABLE],
    summary:"Nhấn Space, dấu câu hoặc Enter sau mã. Enter đổi mã trước khi gửi hoặc xuống dòng, không thêm dấu cách.",
    detail:"Cả hai cột hỗ trợ Telex và VNI. Mã gồm 1–16 chữ cái, có thể có dấu. Nội dung dài tối đa 60 ký tự. Bấm một hàng để sửa, chọn Áp dụng để lưu.\n\nMã dc khác đc. Ưu tiên chữ đang hiện, sau đó mới xét phím gốc. Gõ tắt đi trước sửa chính tả. Nhấn ngay {2} để khôi phục mã.",
    example:"Bật Gõ liền có dấu để viết nmà, đâynè, hàiiiiii. Với Telex, thử bese → bế, besee → béee, mofo → mồ, mofoo → mòoo."},
    Topic{title:"Khôi phục chữ gốc",targets:&[ESC],
    summary:"Bôi đen một từ rồi nhấn {1} để chuyển thành chuỗi phím gốc. Nhấn ngay {2} để lấy lại từ cũ.",
    detail:"Khi đang gõ, {1} lấy lại phím gốc. Với từ đã chọn, bộ gõ dựng lại một cách gõ theo kiểu đang chọn. Thứ tự phím có thể khác lúc nhập. Chỉ chọn một từ, tối đa 32 chữ.\n\nTrong Telex, phím w ở đầu từ cho ư, nhấn thêm w cho w. Nhấn {2} để về ư.",
    example:"Chọn éc → {1} → esc (Telex) hoặc e1c (VNI). Nhấn {2} để về éc."},
    Topic{title:"Sao lưu và cập nhật",targets:&[options::BACKUP,options::AUTO_BACKUP,options::RESTORE,options::UPDATE,options::AUTO,options::WIPE,options::GITHUB],
    summary:"Tệp .gvbackup nén thiết lập, phím tắt và bảng gõ tắt. Không mã hóa. Không kèm ứng dụng hay bản nháp.",
    detail:"Mở Gõ Việt trên máy mới và chọn Khôi phục. Xác nhận riêng để áp dụng quyền quản trị, khởi động, trạng thái bộ gõ và tự cập nhật nếu tương thích.\n\nSao lưu tự động mặc định tắt. Bật để chọn một tệp ghi đè khi đổi thiết lập và trước cập nhật. Nếu ghi lỗi, ứng dụng vẫn cập nhật và báo cho bạn.",
    example:"Chọn Sao lưu tất cả để lưu dữ liệu vào một tệp .gvbackup."},
    Topic{title:"Khởi động và giao diện",targets:&[options::THEME,options::LANGUAGE,options::LOGIN],
    summary:"Trong Cài đặt, nút quả địa cầu cho phép chọn ngôn ngữ. Mục Giao diện có Sáng, Tối và Theo hệ thống. Bấm mặt trời hoặc mặt trăng để đổi nhanh.",
    detail:"Bật Khởi động cùng Windows để tự mở trong khay và gõ tiếng Việt khi đăng nhập. Nếu bật quyền quản trị, Windows sẽ hỏi mỗi lần mở. Chọn giao diện sáng, tối hoặc theo hệ thống trong Cài đặt.",
    example:"Mở EXE sau khi di chuyển để tự sửa đường dẫn khởi động nếu tệp cũ đã mất. Tác vụ đã tắt vẫn tắt."},
    Topic{title:"Khay và riêng tư",targets:&[],
    summary:"Bấm biểu tượng ở khay để đổi V/E. Bấm đúp để mở Gõ Việt. Bấm phải để xem menu.",
    detail:"Bấm X hoặc {14} để thu vào khay. Nếu thiếu biểu tượng khay, cửa sổ thu xuống thanh tác vụ. Thoát hẳn từ khay hoặc nhấn Alt + Space và chọn Thoát Gõ Việt. Bản nháp chưa lưu sẽ mất.\n\nGõ Việt lưu tùy chọn, phím tắt và bảng gõ tắt. Không ghi lịch sử gõ hay gửi nội dung lên mạng.",
    example:"Nhấp phải biểu tượng V/E → Gõ liền có dấu. Dấu tích cho biết tính năng đang bật."},
];

const TOPICS_EN:&[Topic]=&[
    Topic{title:"Telex",targets:&[EDIT,VI,TELEX],
    summary:"Use letter combinations to type Vietnamese. Add a tone after the vowel or at the end of the word.",
    detail:"aa → â     aw → ă     dd → đ     ee → ê\noo → ô     ow → ơ     uw → ư     uuw → ưu\n\ns sắc, f huyền, r hỏi, x ngã, j nặng. Press z to clear the tone. Use Shift for capitals.\n\nRepeat a tone key to enter it literally. Press {2} immediately to restore the accent.",
    example:"Tieengs Vieetj → Tiếng Việt\nthế + e → thée → {2} → thế"},
    Topic{title:"VNI",targets:&[VNI],
    summary:"Select VNI in Type. Use the top row for accents. The numeric keypad always types digits.",
    detail:"1 sắc, 2 huyền, 3 hỏi, 4 ngã, 5 nặng.\n6 makes â, ê, ô. 7 makes ơ, ư. 8 makes ă. 9 makes đ. 0 clears the tone.\n\nA1 becomes Á. Use {1} to restore A1. Repeat a digit to type it literally. Press {2} immediately to restore the accent. Letters and standalone numbers stay unchanged.",
    example:"Tieng61 Viet65 → Tiếng Việt\na11 → a1 → {2} → á\na66 → a6 → {2} → â"},
    Topic{title:"Edit earlier words",targets:&[REVISE],
    summary:"Place the caret inside a word or just after it. Use successive keys to change letters and tones.",
    detail:"Click a word and type a tone key. After a space, delete the space first.\n\nIn other apps, Gõ Việt reads a short range around the caret only for a revision. If the field cannot supply it or the caret moved, select the word and retype it.",
    example:"Telex    day + d + a → đây     Ảnh + s → Ánh\nVNI       day + 9 + 6 → đây     Ảnh + 1 → Ánh"},
    Topic{title:"Remove accents",targets:&[],
    summary:"At the end of a word, remove the tone first, then the vowel mark, the stroke of đ and finally letters.",
    detail:"Press {2}. A stray c, ch, p or t after an incompatible tone is removed first. For example, gõc → gõ and naòp → nào. One press changes ươ to uo.\n\nImmediately after a correction, the first press undoes the change. To delete the whole word, select it and press {2}.",
    example:"đấy → đây → đay → day → da\nẢnh → Anh → An     Việt → Viêt → Viet"},
    Topic{title:"Spell check",targets:&[SPELL],
    summary:"Correct common mistakes and transposed letters on Space. Press {2} immediately to undo.",
    detail:"Gõ Việt checks the current and previous words. In the editor, Enter and some punctuation also complete a word. After Enter, use {7} to undo.\n\nTo keep the original spelling, undo the change and press Space again. Disable this option for names or codes.",
    example:"khogn → không\nsử lý → xử lý     giành dụm → dành dụm"},
    Topic{title:"Add accents",targets:&[ACCENTS],
    summary:"Expansions take priority. Space, Enter or common punctuation can add accents to unmarked words.",
    detail:"Keeps valid words like “hay” in “tiếng Anh hay sao”. Ambiguous words wait for context. Try “toi di” → “tôi đi”, “toi nay” → “tối nay” and “cu toi” → “củ tỏi”.\n\nPress {2} after Space or punctuation to undo. Press Space again to keep your spelling. Spell check is separate.",
    example:"Toi dang lam viec → Tôi đang làm việc\nXin chao → Xin chào"},
    Topic{title:"English input",targets:&[EN],
    summary:"Enter keys as typed. Press {8} to switch between Vietnamese and English input.",
    detail:"Vietnamese mode preserves many English words. Press {1} before Space to recover the original keys. V means Vietnamese and E means English. Press {8} to switch.",
    example:"With Joined words on, try windows or windowws → windows, release → release."},
    Topic{title:"Edit and copy",targets:&[CLEAR,COPY],
    summary:"Work in the editor and copy your draft to another app. Switching tabs keeps the draft.",
    detail:"Select all with {3}, cut with {5}, paste with {6} and undo with {7}. Use {9} to copy everything without changing the selection.\n\nClear ({10}) empties the editor. Windows manages clipboard history. Save your draft before exiting.",
    example:"Click Copy, then paste into the destination app."},
    Topic{title:"Enable typing",targets:&[PORTABLE,options::ADMIN],
    summary:"Gõ Việt runs from one EXE and uses ENG (US) for this session.",
    detail:"Enable Typing on the Type page and keep the app in the tray. If tone keys appear as letters, press Win + Space to select ENG (US). Exit to stop typing.\n\nTo type in elevated windows, enable Administrator in Settings → System and approve the Windows prompt.",
    example:"Choose Telex, open Notepad and type Tieengs Vieetj → Tiếng Việt."},
    Topic{title:"Rename a file",targets:&[],
    summary:"Select a file on the desktop or in File Explorer. Press F2, type a new name and press Enter to save.",
    detail:"Press {1} to recover the original keys of a converted word. Press Esc again to cancel the rename.\n\nIf you have not typed anything or the word is already in its original form, Esc cancels immediately. Press {2} to remove one accent layer.",
    example:"Type Vieetj or Vie65t to get Việt.\nPress {1} to restore Vieetj or Vie65t."},
    Topic{title:"Change shortcuts",targets:&[KEYS],
    summary:"Open Shortcuts, click an action and press a new key combination. Changes are saved immediately.",
    detail:"Use F1–F12 or Ctrl or Alt with a letter, digit or function key.\n\nSwitch VI / EN also accepts Alt + Shift. Release both without another key to switch. Keep Gõ Việt in the tray. Check Windows for shortcut conflicts.",
    example:"Reset all restores defaults. Cancel keeps the previous binding."},
    Topic{title:"Capitalization",targets:&[CAPS],
    summary:"Capitalize the first letter of a sentence or line.",
    detail:"Capitalize after a full stop followed by a space, a question mark or an exclamation point, and at the start of quoted speech after a colon. Commas, semicolons and ordinary colons do not end a sentence.\n\nAfter moving the caret, Gõ Việt keeps lowercase if the sentence boundary is unknown.",
    example:"xin chào! bạn khỏe không? → Xin chào! Bạn khỏe không?"},
    Topic{title:"Text expansion",targets:&[ABBR,assist::JOINED,options::TABLE],
    summary:"Press Space, punctuation or Enter after a code. Enter expands it before sending or adding a line break, without a space.",
    detail:"Use Telex or VNI in both columns. Enter 1–16 letters including Vietnamese accents and up to 60 replacement characters. Click a row to edit and select Apply to save.\n\ndc and đc are distinct. Visible text takes priority over raw keys. Expansions precede corrections. Press {2} to undo.",
    example:"Enable Joined words for nmà, đâynè and hàiiiiii. In Telex, try bese → bế, besee → béee, mofo → mồ and mofoo → mòoo."},
    Topic{title:"Restore keystrokes",targets:&[ESC],
    summary:"Select a word and press {1} to recover keystrokes. Press {2} right away to undo.",
    detail:"While typing, {1} restores your exact input. For selected text, Gõ Việt reconstructs one spelling in the current input method. Key order may differ. Select a single word of up to 32 letters.\n\nIn Telex, w initially gives ư. A second w gives w. Press {2} to return to ư.",
    example:"Select éc → {1} → esc (Telex) or e1c (VNI). Press {2} to return to éc."},
    Topic{title:"Backup and updates",targets:&[options::BACKUP,options::AUTO_BACKUP,options::RESTORE,options::UPDATE,options::AUTO,options::WIPE,options::GITHUB],
    summary:"A .gvbackup file compresses preferences, shortcuts and expansions. It is unencrypted and excludes the app and draft.",
    detail:"Open Gõ Việt on the new PC and select Restore. Confirm separately to restore compatible administrator, startup, typing and automatic update preferences.\n\nAutomatic backup is off by default. Enable it to replace one file after changes and before updates. Failed backups trigger a warning and updates continue.",
    example:"Choose Back up all to save your data to a single .gvbackup file."},
    Topic{title:"Startup and appearance",targets:&[options::THEME,options::LANGUAGE,options::LOGIN],
    summary:"In Settings, use the globe to change languages. Appearance offers Light, Dark and System. Use the sun or moon for a quick switch.",
    detail:"Enable Start at sign-in to start typing Vietnamese from the tray. If Administrator is enabled, Windows asks for permission at launch. Choose light, dark or system appearance in Settings.",
    example:"Open the moved EXE to repair its startup path if the old file is gone. Disabled tasks stay disabled."},
    Topic{title:"Tray and privacy",targets:&[],
    summary:"Click the tray icon to switch V/E. Double-click to open Gõ Việt. Right-click for the menu.",
    detail:"X or {14} hides the app in the tray or minimizes it to the taskbar if no tray icon is available. Choose Exit Gõ Việt in the tray menu or via Alt + Space to quit. Unsaved drafts will be lost.\n\nTyping is processed locally. Preferences, shortcuts and expansions are stored per account. Update checks contact GitHub without sending typed text.",
    example:"Right-click the V/E icon and select Joined words. A check mark means it is enabled."},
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
        panels::APPEARANCE=>ui("Chọn ngôn ngữ và màu ứng dụng.","Choose display language and colors."),
        panels::SYSTEM=>ui("Khởi động cùng Windows và quyền quản trị.","Manage startup and administrator access."),
        panels::DATA=>ui("Xem phiên bản và dự án GitHub, sao lưu, khôi phục, cập nhật và đặt lại.","View the version and GitHub project, manage backups, restore, update or reset."),
        options::GITHUB=>ui("Mở github.com/btanh258/GoViet để xem mã nguồn và bản phát hành. Từ điển bổ sung từ Wiktionary tiếng Việt qua banhmi-collab, CC BY-SA 4.0.","Open github.com/btanh258/GoViet for source and releases. Supplement adapted from Vietnamese Wiktionary via banhmi-collab, CC BY-SA 4.0."),
        panels::HELP_SEARCH|panels::HELP_BAR=>ui("Tìm trong tiêu đề, mô tả và ví dụ. Có thể bỏ dấu khi tìm.","Search titles, descriptions and examples with or without accents."),
        panels::TRY=>ui("Quay lại ô gõ thử, giữ nguyên bản nháp.","Return to the editor with your draft intact."),
        options::LIGHT..=options::SYSTEM_THEME=>ui("Chọn sáng, tối hoặc tự đổi màu theo Windows.","Choose light, dark or follow Windows automatically."),
        options::SORT_CODE|options::SORT_VALUE=>ui("Sắp xếp theo cột. Bấm lần nữa để đảo thứ tự. Tệp xuất giữ thứ tự gốc.","Sort by this column. Click again to reverse. Export retains the original order."),
        options::THEME=>ui("Chọn Sáng, Tối hoặc Theo hệ thống. Theo hệ thống tự đổi màu khi bạn đổi chế độ màu ứng dụng trong Windows.","Choose Light, Dark or System. System follows the Windows app color mode automatically."),
        assist::JOINED=>ui("Gõ nmà, đâynè, hàiiiiii. Telex tra thêm từ tiếng Anh như windows, release. test → tét ở cả hai chế độ. Nhấn {1} để lấy lại test.","Type joined words and stretch vowels. Telex also detects English words such as windows and release. Both modes keep test → tét. Press {1} for test."),
        OPTIONS=>ui("Chọn ngôn ngữ và giao diện, gõ liền có dấu, quản lý gõ tắt, sao lưu và cập nhật.","Choose language and theme, enable joined words and manage expansions, backups and updates."),
        options::IMPORT=>ui("Bấm Duyệt để chọn TXT UTF-8, mỗi dòng một mã=nội dung. Xác nhận để thay và lưu cả bảng.","Click Browse to choose a UTF-8 TXT file with one shortcut=replacement per line. Confirm to replace the table."),
        options::EXPORT=>ui("Xuất TXT UTF-8. Lần đầu mở thư mục chứa GoViet.exe, sau đó nhớ cả thư mục và tên tệp xuất thành công gần nhất. Nhập cũng mở thư mục này.","Export UTF-8 TXT. Starts in the GoViet.exe folder and remembers the last successful export folder and file name. Import opens the same folder."),
        options::BACKUP=>ui("Lưu một tệp .gvbackup nén, không mã hóa. Chứa thiết lập, phím tắt, gõ tắt. Không gồm chương trình hay bản nháp.","Save one compressed, unencrypted .gvbackup with preferences, shortcuts and expansions. Excludes the app and draft."),
        options::AUTO_BACKUP=>ui("Ghi đè một tệp .gvbackup sau thay đổi và trước cập nhật. Nếu lỗi, tự thử lại khi ổ kết nối lại. Tắt rồi bật để đổi đường dẫn.","Replace one .gvbackup after changes and before updates. Retry failed backups on drive reconnection. Turn off and on to change location."),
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
        REVISE => ui("Cách nhấp vào từ cũ để sửa dấu trong ô nhập hỗ trợ.","How to click an earlier word and change its accents in supported fields."),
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
