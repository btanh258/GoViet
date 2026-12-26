//! One source for the reader and the matching control's hover help.
use super::*;
use assist::{ABBR, CAPS, ESC, PERSONAL};
use assist::{ACCENTS, FIRST, LAST, PREDICT, SPELL};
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
    Topic{title:"Sửa từ đã gõ",targets:&[],
    summary:"Đặt con trỏ trong hoặc ngay cuối từ. Có thể nhấn liên tiếp nhiều phím để sửa cả chữ lẫn dấu.",
    detail:"Nếu vừa bấm Space, hãy xóa khoảng trắng trước. Dùng phím Telex hoặc VNI theo bảng của kiểu gõ đang chọn. Phím dấu thanh có thể thay dấu cũ.\n\nKhi có vùng chọn, chữ mới thay vùng chọn. Trong ứng dụng khác, tính năng này cần quyền đọc phần chữ quanh con trỏ.",
    example:"Telex    day + d + a → đây     Ảnh + s → Ánh\nVNI       day + 9 + 6 → đây     Ảnh + 1 → Ánh"},
    Topic{title:"Xóa từng lớp dấu",targets:&[],
    summary:"Ở cuối từ, xóa dấu thanh trước, rồi đến dấu trên nguyên âm, gạch ngang của đ và cuối cùng mới xóa chữ.",
    detail:"Dùng {2}. Nếu c, ch, p hoặc t không hợp với dấu huyền, hỏi hoặc ngã, ký tự cuối được xóa trước. Ví dụ, gõc → gõ, naòp → nào. Cặp ươ trở về uo sau một lần xóa.\n\nNgay sau khi nhận gợi ý hoặc được tự sửa bằng Space, lần nhấn đầu tiên sẽ hoàn tác. Để xóa hẳn từ, chọn cả từ rồi nhấn {2}.",
    example:"đấy → đây → đay → day → da\nẢnh → Anh → An     Việt → Viêt → Viet"},
    Topic{title:"Sửa chính tả",targets:&[SPELL],
    summary:"Sửa một số lỗi đảo phím và cụm từ thường viết sai khi bạn nhấn Space. Nhấn {2} ngay để hoàn tác.",
    detail:"Bộ gõ xét từ vừa nhập và từ trước đó. Trong ô thử, một số dấu câu và Enter cũng kết thúc từ. Sau Enter, dùng {7} để hoàn tác trong ô thử.\n\nNếu muốn giữ cách viết riêng, hãy hoàn tác rồi bấm Space lần nữa. Tắt mục này khi cần gõ nguyên văn nhiều tên riêng.",
    example:"khogn → không\nsử lý → xử lý     giành dụm → dành dụm"},
    Topic{title:"Tự thêm dấu",targets:&[ACCENTS],
    summary:"Thêm dấu cho từ không dấu khi kết thúc từ bằng Space, dựa trên cách viết thường gặp và ngữ cảnh.",
    detail:"“toi” đứng riêng không bị thêm dấu. Khi có ngữ cảnh, “toi nay” thành “tối nay”, “cu toi” thành “củ tỏi”. Khi có nhiều cách hiểu, kết quả có thể sai hoặc giữ nguyên. Kiểm tra lại tên riêng và từ viết tắt.\n\nNhấn ngay {2} để lấy lại nội dung gốc. Bấm Space lần nữa để giữ nguyên. Tắt mục này nếu bạn muốn tự đặt dấu.",
    example:"Toi dang lam viec → Tôi đang làm việc\nXin chao → Xin chào"},
    Topic{title:"Gợi ý theo ngữ cảnh",targets:&[PREDICT,FIRST,FIRST+1,LAST],
    summary:"Gợi ý tối đa ba từ theo phần đang gõ và hai từ đứng trước. Bấm vào từ hoặc nhấn {0} để chọn từ đầu.",
    detail:"Trong ứng dụng khác, {0} mở menu nếu Windows cung cấp vị trí con trỏ. Chọn bằng chuột hoặc phím {15}, {16}, {17}. Esc đóng menu. Khi ứng dụng hạn chế hiển thị, bộ gõ có thể chèn ngay gợi ý đầu.\n\nGợi ý có thêm khoảng trắng. Nhấn ngay {2} để quay về nội dung cũ.",
    example:"Gõ “Hôm nay trời ” rồi chọn “đẹp”, “mưa” hoặc “nắng”."},
    Topic{title:"Gõ tiếng Anh",targets:&[EN],
    summary:"Giữ nguyên chuỗi phím trong ô thử. Nhấn {8} để chuyển qua lại giữa tiếng Việt và tiếng Anh.",
    detail:"Ở chế độ Việt, bộ gõ giữ nguyên nhiều từ tiếng Anh có cấu trúc khác âm tiết tiếng Việt. Nếu từ trùng với Telex, nhấn {1} trước khi cách để khôi phục phím gốc.\n\nBiểu tượng V là tiếng Việt, E là tiếng Anh. Dùng {8} để chuyển chế độ. Portable dùng ENG (US). Nếu đã cài bộ gõ, chọn Gõ Việt Telex bằng Win + Space.",
    example:"backspace → backspace\nGõ aas rồi nhấn {1} để nhận lại aas."},
    Topic{title:"Soạn và sao chép",targets:&[CLEAR,COPY],
    summary:"Nút Sao chép lấy toàn bộ nội dung ô thử. Dùng {4} nếu chỉ muốn sao chép phần đang chọn.",
    detail:"Chọn tất cả bằng {3}, cắt bằng {5}, dán bằng {6} và hoàn tác bằng {7}. Dùng {9} để sao chép tất cả mà không đổi vùng chọn.\n\nXóa hết ({10}) làm trống ô thử. Dữ liệu sao chép đi vào clipboard theo thiết lập Windows. Hãy lưu bản nháp trước khi thoát.",
    example:"Gõ xong, bấm Sao chép. Mở ứng dụng đích rồi dùng lệnh Dán của ứng dụng đó."},
    Topic{title:"Portable",targets:&[PORTABLE],
    summary:"Chọn ENG (US) bằng Win + Space rồi bật Portable để gõ không cần cài hoặc cấp quyền quản trị.",
    detail:"Dùng Telex hoặc VNI, gõ tắt và tự sửa trong ô nhập tương thích. Gõ Việt xử lý phím khi chạy, kể cả ở khay. Không thêm IME. Thoát ứng dụng để dừng.\n\nChỉ sửa phần vừa gõ. Chưa có menu gợi ý, sửa từ cũ khi nhấp chuột hay hỗ trợ cửa sổ quản trị. Bỏ qua ô nhận diện là mật khẩu. Một số ứng dụng có thể chặn nhập liệu.",
    example:"Chọn Tiếng Việt, bật Portable, mở ô nhập khác và thử gõ. Dùng {8} để đổi V/E."},
    Topic{title:"Gõ trên Windows",targets:&[INSTALL],
    summary:"Cài bộ gõ khi cần sửa từ tại con trỏ hoặc gọi gợi ý ở ứng dụng hỗ trợ TSF. Cần quyền quản trị.",
    detail:"Tắt Portable, chọn Cài vào Windows rồi dùng Win + Space chọn Gõ Việt Telex. Tên bàn phím này dùng chung cho cả Telex và VNI. Chọn kiểu gõ trong Gõ thử.\n\nBản cài vẫn chạy khi thoát cửa sổ. Để gỡ, chuyển sang ENG, đóng ứng dụng đang dùng bộ gõ và bấm Gỡ bộ gõ.",
    example:"Nhấn {0} để gọi gợi ý. Đặt con trỏ sau Ảnh, nhấn s (Telex) hoặc 1 (VNI) để sửa thành Ánh."},
    Topic{title:"Đổi phím tắt",targets:&[KEYS],
    summary:"Mở Phím tắt, bấm vào thao tác rồi nhấn tổ hợp mới. Gõ Việt lưu ngay cho tài khoản Windows này.",
    detail:"Chọn F1 đến F12 hoặc giữ Ctrl hay Alt cùng chữ, số hoặc phím chức năng. Có thể thêm Shift. Nếu bị trùng, đổi phím đang chiếm trước. Ba phím chọn trong menu dùng một chữ hoặc số.\n\nĐổi chế độ, gọi gợi ý, khôi phục, xóa dấu và chọn mục dùng được trong bộ gõ Windows. Win + Space thuộc Windows.",
    example:"Phím mặc định có thể khôi phục bằng nút Đặt lại tất cả. Bấm Hủy để dừng ghi phím."},
    Topic{title:"Viết hoa",targets:&[CAPS],
    summary:"Viết hoa chữ đầu khi bắt đầu văn bản, xuống dòng hoặc gõ tiếp sau dấu câu.",
    detail:"Viết hoa sau dấu chấm kết câu, chấm hỏi, chấm than và đầu lời dẫn trong ngoặc kép sau dấu hai chấm. Dấu phẩy, chấm phẩy và hai chấm thông thường không kết thúc câu.\n\nNếu gõ địa chỉ, mã hoặc muốn giữ chữ thường, tắt Tự viết hoa đầu câu trong Gõ thử.",
    example:"xin chào! bạn khỏe không? → Xin chào! Bạn khỏe không?"},
    Topic{title:"Gõ tắt",targets:&[ABBR,options::TABLE],
    summary:"Gõ mã rồi nhấn Space hoặc dấu câu, kể cả ngoặc, gạch và ký hiệu. Dấu vừa gõ vẫn được giữ.",
    detail:"Nhập mã bên trái, nội dung bên phải. Bảng tự lưu khi đủ hai cột. Xóa bỏ cả hàng. Mã gồm 1–16 chữ cái a đến z, không phân biệt hoa thường. Nội dung dài tối đa 60 ký tự. Cột phải hỗ trợ Telex và VNI ở chế độ V.\n\nGõ tắt được ưu tiên trước sửa chính tả. Nhấn ngay {2} để khôi phục mã. Tránh lưu thông tin nhạy cảm vào bảng.",
    example:"Nhập hoặc Xuất dùng TXT UTF-8, mỗi dòng một cặp như ct=công ty. Sao lưu tất cả cũng kèm Go-tat.txt."},
    Topic{title:"Khôi phục chữ gốc",targets:&[ESC],
    summary:"Bôi đen một từ rồi nhấn {1} để chuyển thành chuỗi phím gốc. Nhấn ngay {2} để lấy lại từ cũ.",
    detail:"Khi đang gõ, {1} lấy lại phím gốc. Với từ đã chọn, bộ gõ dựng lại một cách gõ theo kiểu đang chọn. Thứ tự phím có thể khác lúc nhập. Chỉ chọn một từ, tối đa 32 chữ.\n\nTrong Telex, phím w ở đầu từ cho ư, nhấn thêm w cho w. Nhấn {2} để về ư.",
    example:"Chọn éc → {1} → esc (Telex) hoặc e1c (VNI). Nhấn {2} để về éc."},
    Topic{title:"Cá nhân hóa",targets:&[PERSONAL,options::FORGET],
    summary:"Ưu tiên những từ bạn đã chọn trong ba gợi ý. Tính năng mặc định tắt và chỉ học khi bạn bật.",
    detail:"Mỗi lần chọn, bộ gõ tăng bộ đếm của từ trong từ điển có sẵn. Số lần chọn giúp xếp lại ba kết quả. Không học từ ngoài từ điển, không lưu cả câu hay lịch sử phím.\n\nTắt để ngừng học và bỏ qua bộ đếm. Xóa dữ liệu đã học để đặt lại. ZIP sao lưu có chứa bộ đếm, kể cả khi đã tắt học.",
    example:"Thử chọn “mưa” sau “Hôm nay trời ” rồi gõ lại cùng cụm để xem thứ tự mới."},
    Topic{title:"Sao lưu và cập nhật",targets:&[options::BACKUP,options::RESTORE,options::UPDATE,options::WIPE,options::REMOVE],
    summary:"Sao lưu ứng dụng và dữ liệu vào ZIP để chuyển máy. Tệp không mã hóa và không có bản nháp.",
    detail:"Trên máy mới, giải nén ZIP, mở GoViet.exe và chọn Khôi phục từ ZIP gốc. Cài đặt khởi động theo từng máy.\n\nCập nhật kiểm tra GitHub khi bạn yêu cầu. Xác nhận để tải và kiểm tra SHA-256 cùng phiên bản. Bộ gõ Windows đã cài cần được gỡ và cài lại riêng.",
    example:"Muốn xóa dữ liệu tài khoản, bấm Xóa thiết lập. ZIP đã tạo vẫn còn."},
    Topic{title:"Khởi động và giao diện",targets:&[options::LANGUAGE,options::LOGIN,options::TRAY_LOGIN],
    summary:"Đổi giao diện Việt hoặc Anh trong Cài đặt. Kiểu gõ và chế độ V/E không thay đổi.",
    detail:"Portable cùng Windows mở ở khay và bật gõ tiếng Việt khi đăng nhập. Chọn ENG (US) trong Windows. Không tự bật nếu bạn chưa chọn.\n\nSau khi cài bộ gõ, ứng dụng mặc định chỉ mở ở khay để xem V/E và chỉnh thiết lập. Tắt mục này vẫn gõ được khi chọn Gõ Việt Telex. Chỉ chọn một chế độ khởi động.",
    example:"Bỏ chọn cả hai để không mở ứng dụng lúc đăng nhập. Nếu di chuyển EXE, hãy bật lại từ vị trí mới."},
    Topic{title:"Khay và riêng tư",targets:&[],
    summary:"Thu cửa sổ vào khay và giữ bản nháp trong bộ nhớ. Bấm biểu tượng V hoặc E để mở lại.",
    detail:"Bấm X hoặc {14} để thu vào khay. Nếu thiếu biểu tượng khay, cửa sổ thu xuống thanh tác vụ. Thoát hẳn từ khay hoặc nhấn Alt + Space và chọn Thoát Gõ Việt. Bản nháp chưa lưu sẽ mất.\n\nMô hình dự đoán chạy trên máy. Gõ Việt lưu tùy chọn, phím tắt, bảng gõ tắt và bộ đếm nếu có. Không ghi lịch sử gõ hay gửi nội dung lên mạng.",
    example:"Nếu không thấy biểu tượng V, kiểm tra nhóm biểu tượng ẩn trên thanh tác vụ."},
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
    Topic{title:"Edit earlier words",targets:&[],
    summary:"Place the caret inside a word or just after it. Use successive keys to change letters and tones.",
    detail:"If you just pressed Space, delete the space first. Use the Telex or VNI keys shown in Type. A new tone replaces the previous one.\n\nTyping over a selection replaces it. Editing earlier words in other apps requires the installed input method and access to nearby text.",
    example:"Telex    day + d + a → đây     Ảnh + s → Ánh\nVNI       day + 9 + 6 → đây     Ảnh + 1 → Ánh"},
    Topic{title:"Remove accents",targets:&[],
    summary:"At the end of a word, remove the tone first, then the vowel mark, the stroke of đ and finally letters.",
    detail:"Press {2}. A stray c, ch, p or t after an incompatible tone is removed first. For example, gõc → gõ and naòp → nào. One press changes ươ to uo.\n\nImmediately after a suggestion or correction, the first press undoes the change. To delete the whole word, select it and press {2}.",
    example:"đấy → đây → đay → day → da\nẢnh → Anh → An     Việt → Viêt → Viet"},
    Topic{title:"Spell check",targets:&[SPELL],
    summary:"Correct common mistakes and transposed letters on Space. Press {2} immediately to undo.",
    detail:"Gõ Việt checks the current and previous words. In the editor, Enter and some punctuation also complete a word. After Enter, use {7} to undo.\n\nTo keep the original spelling, undo the change and press Space again. Disable this option for names or codes.",
    example:"khogn → không\nsử lý → xử lý     giành dụm → dành dụm"},
    Topic{title:"Add accents",targets:&[ACCENTS],
    summary:"Press Space to add accents based on common spellings and nearby words.",
    detail:"The word “toi” stays unchanged on its own. With context, “toi nay” becomes “tối nay” and “cu toi” becomes “củ tỏi”. Check ambiguous words and names.\n\nPress {2} to undo and Space again to keep the original. Turn this off to add all accents manually.",
    example:"Toi dang lam viec → Tôi đang làm việc\nXin chao → Xin chào"},
    Topic{title:"Contextual suggestions",targets:&[PREDICT,FIRST,FIRST+1,LAST],
    summary:"See up to three choices based on this word and the previous two. Click one or press {0} for the first.",
    detail:"With the installed input method, {0} opens a menu when the host supplies a caret position. Click or press {15}, {16} or {17}. Esc closes the menu. Some apps accept the first option directly.\n\nA space follows the suggestion. Press {2} immediately to undo.",
    example:"Type “Hôm nay trời ” and choose “đẹp”, “mưa” or “nắng”."},
    Topic{title:"English input",targets:&[EN],
    summary:"Enter keys as typed. Press {8} to switch between Vietnamese and English input.",
    detail:"Vietnamese mode preserves many English words. Press {1} before Space to recover the original keystrokes.\n\nV means Vietnamese and E means English. For Portable use ENG (US). For the installed input method select Gõ Việt Telex with Win + Space.",
    example:"Changing the app language in Settings does not change the input mode."},
    Topic{title:"Edit and copy",targets:&[CLEAR,COPY],
    summary:"Work in the editor and copy your draft to another app. Switching tabs keeps the draft.",
    detail:"Select all with {3}, cut with {5}, paste with {6} and undo with {7}. Use {9} to copy everything without changing the selection.\n\nClear ({10}) empties the editor. Windows manages clipboard history. Save your draft before exiting.",
    example:"Click Copy, then paste into the destination app."},
    Topic{title:"Portable",targets:&[PORTABLE],
    summary:"Press Win + Space to select ENG (US), then start Portable. No installation or administrator access needed.",
    detail:"Use Telex, VNI, text expansion and corrections while Gõ Việt runs in the tray. Exiting stops Portable.\n\nOnly newly typed text can be edited. No suggestion menu or mouse editing of earlier words. Elevated windows are unsupported. Recognized password fields are skipped. Some apps may block input.",
    example:"Select Vietnamese, start Portable and try typing in another app. Use {8} to switch modes."},
    Topic{title:"Windows input",targets:&[INSTALL],
    summary:"Install the input method to edit earlier words and request suggestions in compatible apps. Requires administrator approval.",
    detail:"Stop Portable, click Install on Windows and use Win + Space to select Gõ Việt Telex. Both Telex and VNI use the same Windows entry. Select your method in Type.\n\nThe input method works after the app exits. To remove it, switch to ENG, close apps using it and click Uninstall IME.",
    example:"Press {0} for suggestions. Place the caret after Ảnh and press s (Telex) or 1 (VNI) to get Ánh."},
    Topic{title:"Change shortcuts",targets:&[KEYS],
    summary:"Open Shortcuts, click an action and press a new key combination. Changes are saved immediately.",
    detail:"Use F1–F12 or Ctrl or Alt with a letter, digit or function key. Shift can be added. Reassign conflicting actions first. Menu choices use one letter or digit.\n\nMode switching, suggestions, restoration, accent removal and menu choices also work with the installed input method. Windows manages Win + Space.",
    example:"Reset all restores defaults. Cancel keeps the previous binding."},
    Topic{title:"Capitalization",targets:&[CAPS],
    summary:"Capitalize the first letter of a sentence or line.",
    detail:"Capitalize after a full stop followed by a space, a question mark or an exclamation point, and at the start of quoted speech after a colon. Commas, semicolons and ordinary colons do not end a sentence.\n\nTurn off auto-capitalization in Type when entering addresses or code.",
    example:"xin chào! bạn khỏe không? → Xin chào! Bạn khỏe không?"},
    Topic{title:"Text expansion",targets:&[ABBR,options::TABLE],
    summary:"Type a shortcut followed by Space or punctuation, including brackets, dashes and symbols. The separator stays.",
    detail:"Enter a shortcut on the left and the replacement on the right. Complete rows save automatically. Use 1–16 letters a–z and up to 60 replacement characters. Vietnamese mode supports Telex and VNI.\n\nExpansions take priority over corrections. Press {2} to undo. Keep sensitive information out of this table.",
    example:"Import or export a UTF-8 TXT file with one entry per line, such as ct=công ty. Backups include Go-tat.txt."},
    Topic{title:"Restore keystrokes",targets:&[ESC],
    summary:"Select a word and press {1} to recover keystrokes. Press {2} right away to undo.",
    detail:"While typing, {1} restores your exact input. For selected text, Gõ Việt reconstructs one spelling in the current input method. Key order may differ. Select a single word of up to 32 letters.\n\nIn Telex, w initially gives ư. A second w gives w. Press {2} to return to ư.",
    example:"Select éc → {1} → esc (Telex) or e1c (VNI). Press {2} to return to éc."},
    Topic{title:"Personalization",targets:&[PERSONAL,options::FORGET],
    summary:"Rank suggestions you select more often higher. Learning is off by default.",
    detail:"Selecting a dictionary word increases its local count. Gõ Việt never learns unknown words or saves typed sentences.\n\nDisable learning to stop using the counts. Clear learned data resets them. Backups include stored counts even when learning is off.",
    example:"Choose “mưa” after “Hôm nay trời ”, then type the phrase again to see the ranking."},
    Topic{title:"Backup and updates",targets:&[options::BACKUP,options::RESTORE,options::UPDATE,options::WIPE,options::REMOVE],
    summary:"Back up the app and preferences to an unencrypted ZIP. Drafts are excluded.",
    detail:"On another PC, extract the ZIP, open GoViet.exe, click Restore and select the original ZIP. Startup is set separately on each PC.\n\nUpdate checks GitHub Releases on request. Confirm before downloading. Gõ Việt verifies the version and SHA-256 digest. The installed Windows input method needs a separate reinstall.",
    example:"Keep backups private. Use Reset settings to clear local preferences. Saved ZIP files remain."},
    Topic{title:"Startup and language",targets:&[options::LANGUAGE,options::LOGIN,options::TRAY_LOGIN],
    summary:"Switch the interface between English and Vietnamese in Settings. Your input method and V/E mode stay the same.",
    detail:"Portable startup opens the tray app and enables Vietnamese input at sign-in. Select ENG (US) in Windows. This is opt-in.\n\nInstalling the Windows input method enables tray-only startup by default for quick access to preferences. Turn it off to save memory. Windows can still load the input method.",
    example:"Turn off both options to skip startup. If you move the app, enable startup again from the new location."},
    Topic{title:"Tray and privacy",targets:&[],
    summary:"Minimize to the tray to keep your draft in memory. Click the V or E icon to reopen the app.",
    detail:"X or {14} hides the app in the tray or minimizes it to the taskbar if no tray icon is available. Choose Exit Gõ Việt in the tray menu or via Alt + Space to quit. Unsaved drafts will be lost.\n\nTyping is processed locally. Preferences, shortcuts, expansions and optional counts are stored per account. Update checks contact GitHub without sending typed text.",
    example:"If the icon is missing, look in the hidden icons menu on your taskbar."},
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
        OPTIONS=>ui("Quản lý gõ tắt, khôi phục từ, học gợi ý, sao lưu, cập nhật và gỡ nhanh.","Manage text expansions, startup, language, backups, updates and removal."),
        options::IMPORT=>ui("Mở TXT UTF-8, mỗi dòng một mã=nội dung. Xác nhận để thay và lưu cả bảng.","Open a UTF-8 TXT file with one shortcut=replacement per line. Confirm to replace the table."),
        options::EXPORT=>ui("Xuất tất cả các hàng đang sửa thành Go-tat.txt UTF-8, bao gồm các hàng chưa lưu.","Export all complete rows to Go-tat.txt in UTF-8."),
        options::PREV=>ui("Trang trước của bảng gõ tắt.","Previous page of text expansions."),
        options::NEXT=>ui("Trang tiếp theo của bảng gõ tắt.","Next page of text expansions."),
        options::ADD=>ui("Chuyển tới hàng trống đầu tiên. Gõ đủ hai cột để tự lưu.","Jump to the first empty row. Fill in both fields to save."),
        options::DROP..=options::END=>ui("Xóa hàng này và tự lưu bảng.","Delete this row and save the table."),
        options::TABLE..=options::LAST if options::is_value(id)=>ui("Nội dung thay cho mã bên trái, tối đa 60 ký tự. Chế độ V hỗ trợ Telex và VNI.","Replacement for the shortcut on the left, up to 60 characters. Telex and VNI work in Vietnamese mode."),
        options::TABLE..=options::LAST=>ui("Nhập 1–16 chữ cái a đến z, ví dụ ko. Đặt nội dung ở cột bên phải.","Enter 1–16 letters a–z, such as ko. Enter the replacement on the right."),
        options::FORGET=>ui("Xóa bộ đếm gợi ý trên máy. Tắt Học từ gợi ý đã chọn nếu muốn ngừng học.","Clear local suggestion counts. Disable learning to stop collecting them."),
        options::WIPE=>ui("Xóa cấu hình, phím tắt, bảng gõ tắt và dữ liệu đã học. Giữ bản nháp và bộ gõ đã cài.","Reset preferences, startup, shortcuts, expansions and learned data. Keep the draft and installed input method."),
        options::RESTORE=>ui("Chọn ZIP được tạo bởi Gõ Việt. Chỉ đọc cấu hình sau khi bạn xác nhận, không chạy chương trình trong ZIP.","Choose a ZIP created by Gõ Việt. Only the confirmed preferences are read. Programs inside the archive never run."),
        options::UPDATE=>ui("Kiểm tra bản mới trên GitHub. Xác nhận trước khi tải và thay tệp chạy. Giữ lại bản cũ để quay lại.","Check GitHub for a newer release. Confirm before downloading and replacing the app. The previous version is kept."),
        options::LANGUAGE=>ui("Đổi ngôn ngữ giao diện sang English. Không thay đổi chế độ gõ Việt/Anh.","Switch the interface to Vietnamese without changing the input mode."),
        options::LOGIN=>ui("Đăng nhập là mở ở khay và bật gõ tiếng Việt trên ENG (US). Thay thế chế độ chỉ mở ở khay.","Start in the tray with Vietnamese input enabled on ENG (US). Replaces tray-only startup."),
        options::TRAY_LOGIN=>ui("Chỉ mở ứng dụng ở khay khi đăng nhập. Không tự bật Portable. Mặc định bật sau khi cài bộ gõ Windows.","Open the tray app at sign-in without enabling Portable. Enabled by default after installing the Windows input method."),
        options::REMOVE=>ui("Gỡ bộ gõ Windows với xác nhận quản trị. Giữ thiết lập, bản chạy và tệp sao lưu.","Uninstall the Windows input method with administrator approval. Keep settings, the app and backups."),
        INSTALL=>ui("Cài hoặc gỡ bộ gõ TSF bằng quyền quản trị. Hỗ trợ sửa từ cũ và gọi gợi ý trong ứng dụng tương thích, kể cả khi thoát Gõ Việt.","Install or remove the Windows input method as administrator. Edit earlier words and request suggestions in compatible apps even when Gõ Việt is closed."),
        PORTABLE if !portable::enabled()=>ui("Gõ với ENG (US) khi Gõ Việt đang chạy. Không cần cài hoặc cấp quyền quản trị. Chỉ sửa phần vừa gõ, chưa có menu gợi ý. Xem Hướng dẫn → Portable.","Use ENG (US) while Gõ Việt is running. No installation required. Only newly typed text can be revised. See Guide → Portable."),
        EDIT|VI if vni()=>topics()[1].summary,
        PORTABLE if portable::enabled()=>ui("Dừng gõ trong ứng dụng khác. Thoát Gõ Việt cũng dừng Portable.","Stop typing in other apps. Exiting Gõ Việt also stops Portable."),
        HOME => ui("Quay lại ô gõ thử. Bản nháp vẫn được giữ khi đọc hướng dẫn hoặc đổi phím.","Return to the editor. Your draft is kept while you read the guide or change shortcuts."),
        GUIDE => ui("Xem cách gõ Telex, VNI, sửa từ cũ, dùng gợi ý và cài bộ gõ trên Windows.","Explore Telex, VNI, editing, suggestions, Portable and the Windows input method."),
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
