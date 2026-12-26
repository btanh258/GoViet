# Gõ Việt

Bộ gõ tiếng Việt gọn nhẹ cho Windows 11 x64, viết bằng Rust. Hỗ trợ Telex và VNI, gõ trực tiếp trong ứng dụng khác, sửa dấu từng lớp và gợi ý từ trên máy.

[**Tải bản mới nhất**](https://github.com/btanh258/GoViet/releases/latest) · [Hướng dẫn tiếng Việt](dist/Huong-dan.txt) · [English guide](dist/Guide-English.txt)

<p>
  <img src="docs/preview.png" width="48%" alt="Gõ Việt với Telex và gợi ý theo ngữ cảnh">
  <img src="docs/settings-en.png" width="48%" alt="Gõ Việt settings in English with the dark theme">
</p>

## Bắt đầu

1. Tải gói ZIP trong mục Releases. Giải nén vào một thư mục cố định mà bạn có quyền ghi, rồi mở `GoViet.exe`.
2. Chọn **Tiếng Việt** và **Telex** hoặc **VNI**. Thử `Tieengs Vieetj` hoặc `Tieng61 Viet65` để được **Tiếng Việt**.
3. Để gõ trong ứng dụng khác, chọn một trong hai cách dưới đây. Dùng **Alt + Z** để chuyển giữa V và E. Trong **Cài đặt → Giao diện**, bấm nút quả địa cầu để chọn **Tiếng Việt** hoặc **English** cho giao diện. Chế độ nhập V/E vẫn giữ nguyên.

### Thao tác trong 1.7.2

Nhấp chuột phải vào biểu tượng khay và chọn **Gõ liền có dấu**, hoặc bật **Cài đặt → Nhập liệu → Gõ liền có dấu** để giữ dấu khi kéo dài nguyên âm. Thử `haifiiiii` với Telex hoặc `hai2iiiii` với VNI để được **hàiiiiii**. Trong Telex, gõ thêm a, e hoặc o một lần sau dấu thanh để tạo dấu mũ. Gõ thêm lần nữa để kéo dài nguyên âm. Thử bese → bế, besee → béee, mofo → mồ, mofoo → mòoo. Cách gõ bees → bế và moof → mồ vẫn dùng được. Gõ Việt nhận diện nhiều từ tiếng Anh như windows, release và keyboard ngay trên máy. Nếu từ chưa được nhận diện, nhấn Esc trước khi cách để lấy lại phím gốc.

Trong **Cài đặt → Dữ liệu và phiên bản**, bấm **Mở GitHub** để xem mã nguồn và các bản phát hành. Bấm chuột phải vào biểu tượng ở khay để mở menu hoặc thoát ứng dụng.

Mở Hỗ trợ gõ hoặc Cài đặt → Nhập liệu để chỉnh sửa chính tả, thêm dấu, dự đoán, viết hoa và gõ liền. Cá nhân hóa quản lý việc học từ các gợi ý đã chọn. Hệ thống quản lý khởi động, quyền quản trị và gỡ bộ gõ. Dữ liệu và phiên bản chứa sao lưu, khôi phục và cập nhật. Bấm mặt trời hoặc mặt trăng để đổi nhanh màu giao diện.

Phím mặc định đổi Việt / Anh là Alt + Z. Muốn dùng Alt + Shift, mở Phím tắt → Đổi Việt / Anh, nhấn rồi thả cả hai phím. Nếu nhấn thêm một phím khác, Gõ Việt không đổi chế độ. Nếu Windows cũng dùng tổ hợp này để đổi bàn phím, hãy chọn tổ hợp khác trong Gõ Việt.

Trong PowerPoint, bật Portable với ENG (US), chọn V và bấm vào trong khung tiêu đề để hiện con trỏ nhập chữ. Thử Anhs sao ddeem với Telex hoặc Anh1 sao d9e6m với VNI để được Ánh sao đêm. Khi chỉ chọn viền khung, Gõ Việt không sửa chữ.

| | Portable | Cài vào Windows |
|---|---|---|
| Bắt đầu | Bấm **Portable** rồi chọn ENG (US) bằng Win + Space | Cài bộ gõ và chọn Gõ Việt bằng Win + Space |
| Quyền quản trị | Không cần | Cần để cài và gỡ |
| Gõ khi đã thoát ứng dụng | Không | Có |
| Sửa từ cũ bằng chuột, gọi menu gợi ý | Chỉ trong ô thử | Có trong ứng dụng tương thích TSF |
| Khởi động cùng Windows | Tự mở ở khay và bật V nếu bạn chọn | Mặc định chỉ mở ở khay sau khi cài. Có thể tắt |

Nếu đã cài mà **Win + Space** thiếu Gõ Việt, chọn **Gõ thử → Bật lại → Bật và chọn**. Gõ Việt kiểm tra các tệp đã cài, thử chọn bàn phím cho phiên hiện tại và đối chiếu với danh sách bàn phím Windows. Bước này chạy với quyền thường của người đăng nhập và giữ nguyên bàn phím mặc định.

Nếu phần mềm diệt virus cảnh báo, hãy dừng chạy ứng dụng, giữ tệp cách ly và yêu cầu nhà cung cấp kiểm tra. Không tắt bảo vệ hoặc thêm ngoại lệ. Mã SHA-256 trong mỗi bản phát hành dùng để đối chiếu tệp.

Trong Cài đặt → Giao diện, chọn **Sáng**, **Tối** hoặc **Theo hệ thống**. Theo hệ thống tự đổi màu theo chế độ ứng dụng của Windows. Sáng là mặc định. Gõ Việt ghi nhớ hai lựa chọn và đưa chúng vào bản sao lưu.

Bật **Gõ liền có dấu** để viết nmà, đâynè hay Ápdụngchocảcâudàinhưvậyluônnha. Thử nmaf, ddaaynef với Telex hoặc nma2, d9a6yne2 với VNI. Không cần tạo mã gõ tắt. Bộ gõ giữ nguyên các chữ liền nhau. Nếu muốn giữ cách xử lý từ như trước, hãy để mục này tắt.

Khi máy vừa thức dậy hoặc luồng xử lý phím bị trễ lâu, Portable thử kết nối lại, kiểm tra ô nhập và giữ chế độ V/E. Hãy gõ tiếp từ mới. Phần đang gõ dở có thể mất dấu. Ứng dụng không phát lại phím cũ và không thể tự phục hồi nếu tiến trình đã thoát.

Từ bản 1.6.12, các bản mới dùng chung một phiên Gõ Việt trong mỗi phiên đăng nhập Windows. Khi mở lại, ứng dụng tìm cửa sổ đang chạy, kể cả một số bản cũ. Tệp EXE cũ không có cơ chế này nên hãy dùng cùng một đường dẫn để mở và cập nhật. Khi đổi quyền hoặc cập nhật, hai tiến trình có thể cùng tồn tại trong lúc chuyển bản nháp và bàn giao bộ gõ.

Nếu đã gỡ bộ gõ Windows nhưng còn DLL, vào **Cài đặt → Hệ thống → Cách gỡ → Dọn tệp** để tiếp tục dùng Portable. Nếu muốn cài lại, chọn **Cài vào Windows**. Gõ Việt chỉ dọn tệp có mã SHA-256 khớp với bản phát hành đã biết và khi cả hai đăng ký COM đã được gỡ. Với DLL đang dùng, Gõ Việt thử đổi tên thành .dll.pending-delete trước khi hẹn Windows xóa. Khi có thông báo chờ xóa, hãy khởi động lại máy rồi kiểm tra trong **Cài đặt → Hệ thống → Cách gỡ**. Nếu Windows chặn đổi tên, thử **Dọn tệp** sau khi khởi động lại.

**ENG (US) vẫn gõ được tiếng Việt trong Portable.** Windows nhận bàn phím US, còn Gõ Việt xử lý Telex hoặc VNI. Chỉ dùng một bộ gõ tại một thời điểm. Cửa sổ quyền cao hơn và một số ô nhập tùy chỉnh có thể không tương thích. Portable dùng hook bàn phím và chuột cùng Windows UI Automation để nhận biết ô nhập, chỉ sửa phần vừa gõ và bỏ qua ô được nhận diện là mật khẩu. Tắt Portable khi nhập thông tin nhạy cảm.

Cài bộ gõ Windows sẽ tắt Portable, bỏ khởi động Portable và ẩn các nút Portable. Giữ lại `GoViet.exe` để dùng biểu tượng khay, cài đặt và cập nhật. Khi gỡ bộ gõ, các nút hiện lại với Portable đang tắt.

Khi chưa cài bộ gõ, Gõ Việt nhớ lần bật hoặc tắt Portable gần nhất khi bạn mở bằng tay. Khi tự cập nhật, ứng dụng tiếp tục trạng thái đang chạy và giữ nguyên lựa chọn khởi động cùng Windows. Tắt Portable trong phiên hiện tại vẫn giữ tùy chọn Portable cùng Windows cho lần đăng nhập sau. Di chuyển EXE sang thư mục khác thì cần chọn lại khởi động từ vị trí mới.

Để gõ trong cửa sổ quản trị tương thích, chọn Cài đặt → Hệ thống → Quyền quản trị → Áp dụng ngay. Nếu Windows hỏi quyền, chọn Có để chuyển phiên ngay. Hủy UAC lúc bật sẽ giữ phiên cũ. Bỏ chọn để tự mở lại với quyền thường. Gõ Việt chuyển bản nháp và trạng thái Portable trực tiếp trong bộ nhớ, không chuyển lịch sử hoàn tác. Cần dùng cùng tài khoản Windows. Hoàn tất các hàng gõ tắt chưa lưu trước khi đổi quyền.

Quyền quản trị mặc định tắt. Khi đã bật, Windows tiếp tục hỏi UAC vào những lần mở sau, kể cả khi đăng nhập. Bạn có thể chọn Không để chạy quyền thường. Tùy chọn này và trạng thái Portable được lưu riêng theo tài khoản, không đưa vào ZIP sao lưu. Không hỗ trợ màn hình bảo mật UAC.

Với Windows Search, chọn ENG (US) và kiểm tra biểu tượng V. Ô tìm kiếm có thể nhận phím trước khi Windows báo xong vị trí nhập. Portable kiểm tra lại ở nền khi mất tín hiệu. Phím đã nhập trước lúc nhận diện được ô sẽ giữ nguyên để tránh sửa nhầm.

Sau khi đổi vị trí con trỏ, Portable chỉ tự viết hoa nếu có thể xác định đầu văn bản, đầu dòng hoặc nhận biết dấu kết câu. Khi thiếu ngữ cảnh, Gõ Việt giữ nguyên chữ bạn gõ.

Nhấn **X** hoặc **Ctrl + M** để thu xuống khay và giữ bản nháp. Bấm biểu tượng ở khay để đổi V/E, bấm đúp để mở cửa sổ hoặc bấm phải để xem menu. Khi khay không khả dụng, ứng dụng thu xuống thanh tác vụ. Để thoát hẳn, dùng menu khay hoặc **Alt + Space → Thoát Gõ Việt**.

## Gõ tắt tiếng Việt

Trong **Gõ tắt**, bấm **+ Thêm** hoặc bấm vào một hàng để sửa rồi chọn **Áp dụng**. Bấm tiêu đề cột để sắp xếp, bấm lại để đảo thứ tự. Tìm theo mã hoặc nội dung, có dấu hoặc không dấu. Cuộn chuột hoặc kéo thanh cuộn để xem thêm. Bấm biểu tượng thùng rác rồi kiểm tra mã và nội dung trước khi xác nhận. Chọn Hủy hoặc nhấn Esc để giữ lại. Xuất TXT vẫn lấy toàn bộ bảng.

Với mã dc=được, gõ dc rồi nhấn Enter sẽ đổi thành được trước khi gửi hoặc xuống dòng, không thêm dấu cách. Shift + Enter giữ chức năng của ứng dụng. Ctrl + Enter và Alt + Enter được chuyển thẳng cho ứng dụng. Khả năng nhận phím phụ thuộc vào ô nhập.

Mã gõ tắt nhận chữ tiếng Việt. Gõ ddc (Telex) hoặc d9c (VNI) ở cột mã để có đc. Đặt nội dung là được. Khi gõ Đc rồi nhấn Space, Gõ Việt sẽ nhập Được. Nhấn Backspace ngay để trở lại Đc.

dc và đc là hai mã khác nhau. Đc và đc là cùng một mã vì bảng không phân biệt hoa thường. Nếu có cả đc và ddc, Gõ Việt ưu tiên chữ đang hiện là đc. Khi không có đc, mã phím ddc vẫn hoạt động. Để nhập nguyên mã phím trong bảng, chuyển sang E hoặc dán mã.

Khi nhập, xuất TXT hoặc sao lưu, khôi phục ZIP, bấm **Duyệt** để chọn tệp bằng Windows. Kiểm tra thư mục và tên tệp rồi bấm **Mở tệp** hoặc **Lưu tệp**. Bấm đúp dòng `..` để về thư mục cha.

## Vị trí dữ liệu

- Tệp chạy ở nơi bạn giải nén. Bản cài thêm `GoViet32.dll` và `GoViet64.dll` vào `Program Files\GoViet` rồi đăng ký COM/TSF. Gỡ bằng đúng bản đã cài sau khi chuyển về ENG và đóng các ứng dụng đang dùng bộ gõ.
- Tùy chọn, phím tắt, bảng gõ tắt và bộ đếm gợi ý nằm trong `HKCU\Software\GoViet`. Học từ gợi ý mặc định tắt. Chỉ đếm các từ được chọn trong từ điển, không lưu lịch sử gõ. Bản nháp ở trong RAM.
- Tùy chọn khởi động ghi đường dẫn ứng dụng vào giá trị `GoViet.Input` tại `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`. Nếu di chuyển EXE, hãy chọn lại từ vị trí mới. Cài đặt chỉ hiện **Portable cùng Windows** khi chưa cài bộ gõ, hoặc **Mở ở khay khi đăng nhập** khi đã cài. Bỏ chọn để tắt.
- Bảng gõ tắt tự lưu. Nhập hoặc xuất TXT UTF-8 theo [tệp mẫu](dist/Go-tat-mau.txt). **Sao lưu tất cả** tạo ZIP chứa ứng dụng, thiết lập, bảng gõ tắt và bộ đếm đã lưu. ZIP không mã hóa. Không đăng bản sao lưu cá nhân lên GitHub.

Khi lưu ZIP hoặc xuất TXT lần đầu, hộp lưu mở thư mục chứa `GoViet.exe`. Mỗi loại tệp ghi nhớ riêng thư mục lưu thành công gần nhất. Nếu thư mục đó không còn truy cập được, ứng dụng quay lại thư mục chứa EXE. Nhập TXT và khôi phục ZIP mở lại thư mục tương ứng. Xuất TXT nhớ cả tên tệp đã lưu. `LastBackupFolder`, `LastExportFolder` và `LastExportName` chỉ lưu trong `HKCU\Software\GoViet` và được xóa khi chọn **Xóa thiết lập**.

## Cập nhật

Từ 1.6.0, Cài đặt → Dữ liệu và phiên bản → Tự động cập nhật mặc định bật. Từ 1.6.5, Gõ Việt kiểm tra bản ổn định trên GitHub mỗi 24 giờ, kể cả ở khay hoặc khi chạy quyền quản trị. Tắt tùy chọn này để chỉ kiểm tra bằng nút Cập nhật. Lựa chọn và thời điểm kiểm tra được lưu riêng theo tài khoản trên máy, không chuyển qua bản sao lưu.

Khi chạy quyền quản trị, bấm Cập nhật như bình thường. Sau khi tải, Gõ Việt tự chuyển sang quyền thường để xác minh lại và thay tệp trong thư mục bạn có quyền ghi. Cần có Explorer đang chạy cùng tài khoản. Sau khi bản mới khởi động, Windows hỏi UAC để trở lại quyền quản trị. Chọn Không để tiếp tục với quyền thường. Lựa chọn quản trị cho lần mở sau vẫn được giữ.

Gõ Việt tải GoViet.exe, kiểm tra kích thước, phiên bản và SHA-256 do GitHub công bố. Khi bạn xác nhận cập nhật, ứng dụng thay EXE ngay sau khi tải và xác minh xong. Nếu bản mới đã tải sẵn, bấm Cập nhật ngay để chuyển bản. Chỉ cập nhật nền mới đợi 10 giây không dùng chuột và bàn phím. Hãy đóng hộp thoại và hoàn tất các hàng gõ tắt còn dở. Bản nháp và vùng chọn trong Gõ thử được chuyển trực tiếp giữa hai tiến trình trên máy. Lịch sử hoàn tác và từ đang gõ dở trong ứng dụng khác không được chuyển. Gõ Việt giữ trạng thái Portable và cửa sổ hoặc khay. Không gửi văn bản hay thiết lập lên GitHub.

Thư mục phải cho phép ghi và đổi tên. Gõ Việt xóa bản cũ sau khi chuyển thành công. Nếu bản mới không mở được, ứng dụng thử khôi phục EXE cũ. Dùng nút Cập nhật để kiểm tra thủ công nếu cập nhật nền không thành công. Tệp chưa ký số. Khi nâng từ 1.5.3, hãy lưu bản nháp, thoát từ khay và mở lại một lần.

Nếu đã cài bộ gõ Windows, phần đó cần cập nhật riêng. Chuyển sang ENG, đóng ứng dụng đang dùng bộ gõ, dùng EXE mới để gỡ bản chính thức 1.5.1–1.7.1 rồi cài lại.

## English

Right-click the tray icon or open **Settings → Typing**, then enable **Joined words** to keep tones when stretching vowels. Try `haifiiiii` (Telex) or `hai2iiiii` (VNI) for **hàiiiiii**. In Telex, type a, e or o once after a tone for a circumflex, then repeat it to stretch the vowel instead. Try bese → bế, besee → béee, mofo → mồ and mofoo → mòoo. The spellings bees and moof still work. Common English words such as windows, release and keyboard are recognized locally. Press Esc before Space to recover the original keys if needed.

Gõ Việt remembers your last manual Portable choice when reopened. Updates preserve the current session independently of sign-in settings. Stopping Portable during a session does not disable Start Portable at sign-in.

For compatible elevated windows, choose Settings → System → Administrator → Apply now. Approve the Windows prompt to switch immediately. Cancelling while enabling keeps the existing session. Uncheck to restart with standard privileges. Drafts and Portable mode transfer directly in memory between instances of the same account. Undo history does not transfer. Complete unfinished text expansions first.

This option is off by default. When enabled, Windows asks again at subsequent launches, including sign-in. Choose No at startup to run with standard privileges. The Portable and elevation preferences are local to the Windows account and excluded from backups. The secure UAC desktop is unsupported.

In Windows Search, use ENG (US) and check the V icon. Some fields accept keystrokes before Windows reports keyboard focus. Portable rechecks in the background. Keys typed before the field is identified are left unchanged.

Download the ZIP from [Releases](https://github.com/btanh258/GoViet/releases/latest), extract it to a permanent folder and open `GoViet.exe`. In **Cài đặt**, select **English** from the globe menu. The next button offers **Light**, **Dark** and **System**. For portable Vietnamese input, use the Windows ENG (US) keyboard, select Vietnamese in Gõ Việt, and click **Start Portable**. Press **Alt + Z** to switch input modes. The optional installed input method supports editing earlier words in compatible apps. Read the [English guide](dist/Guide-English.txt) for details.

## Cấu trúc

- `telex` xử lý từng phím, dấu, chữ hoa, dấu lặp, Backspace và Esc. Mỗi lần chỉ giữ một từ với tối đa 32 ký tự.
- `ime` là thư viện COM của Windows Text Services Framework. Hỗ trợ ứng dụng x86 và x64. Xử lý trong vùng soạn thảo do ứng dụng cung cấp, bỏ qua trường được báo là mật khẩu, PIN hoặc riêng tư.
- `app` dùng Win32, khay hệ thống và trình cài đặt. Cả hai DLL được nhúng vào tệp chạy. Trình cài đặt đặt chúng vào thư mục GoViet trong Program Files, đăng ký COM và hồ sơ bàn phím tiếng Việt qua TSF. Bước kích hoạt cho tài khoản hiện tại dùng InstallLayoutOrTip. Không tự đặt bộ gõ mặc định.

## Dữ liệu ngôn ngữ

Mô hình thống kê trong `telex/src/lex.bin` và `context.bin` dùng 3.356 mục từ, 15.134 cụm hai từ và 6.850 cụm ba từ. Xếp hạng dựa trên tần suất và tối đa hai từ trước đó. Các quy tắc trong `smart.rs` xử lý lỗi thường gặp, đảo phím và một số trường hợp nhập nhằng. Mô hình nền không huấn luyện lại từ nội dung người dùng. Không bảo đảm khôi phục đúng mọi câu thiếu dấu.

Dữ liệu tổng hợp từ [Tatoeba](https://tatoeba.org/en/downloads) theo [CC BY 2.0 FR](https://creativecommons.org/licenses/by/2.0/fr/) và mẫu hội thoại riêng trong `tools/conversation.txt`. [Danh sách tác giả và nguồn](dist/Nguon-du-lieu.txt) cần được gửi kèm bản chạy. Đã có sẵn các tệp mô hình để biên dịch offline.

Để tạo lại mô hình, giải nén tệp TSV có thông tin tác giả ghi trong tệp nguồn, chuẩn hóa Unicode NFC và lưu ở `target/vie.tsv`. Từ thư mục dự án, chạy `rustc --edition=2021 -O tools/train.rs -o target/train.exe` và `target/train.exe target/vie.tsv`. Bản xuất tuần 26/12/2026 có SHA-256 `FE7BAA395AAC3C5930E5D8AFA7F05790E6E647AF3EDC2ACC84E75EC3B49E6563` trước khi giải nén. Dữ liệu xuất tuần khác có thể cho kết quả khác.

## Biên dịch trên Windows x64

Cần Rust stable MSVC, Visual Studio Build Tools có C++ Build Tools, Windows SDK và trình liên kết MSVC. Dùng thư mục target mặc định. Biên dịch hai DLL trước. Khi build EXE, Cargo nén riêng từng DLL và lưu mã SHA-256 để kiểm tra lúc cài đặt. Portable dùng trực tiếp bộ gõ và từ điển, không giải nén DLL.

```powershell
rustup target add i686-pc-windows-msvc x86_64-pc-windows-msvc
cargo build --locked -p goviet_ime --release --target i686-pc-windows-msvc --target x86_64-pc-windows-msvc
cargo test --locked --workspace -- --test-threads=1
cargo test --locked -p telex -p goviet_ime --target i686-pc-windows-msvc
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo build --locked --release -p goviet
cargo run --locked --release -p telex --example bench
```

Tệp chạy ở `target/release/goviet.exe`. Khi cần thay bộ gõ Windows đã cài, xem hướng dẫn cập nhật ở trên. Không cần cài Rust trên máy chỉ dùng bộ gõ.

## Phạm vi kiểm tra

Các bộ kiểm thử bao gồm đặt và sửa dấu Telex, gõ xen tiếng Anh, di chuyển con trỏ, xóa qua khoảng trắng, chọn tất cả và gõ đè trong ô thử, tạo đối tượng COM, kiến trúc và hàm xuất của hai DLL. Kiểm thử TSF trên x86 và x64 dùng tài liệu tạm, gọi bộ xử lý phím trực tiếp và không đăng ký bộ gõ vào Windows. Kiểm thử đọc trực tiếp chú thích từ Windows và kiểm tra đổi phím, phát hiện xung đột, giữ bản nháp khi chuyển trang. Ảnh giao diện thử được ghi ở target/preview.bmp, target/help.bmp và target/keys.bmp.

## Bổ sung tính năng

Khai báo mô tả ngắn, hướng dẫn, ví dụ và mã nút trong `app/src/guide.rs`. Dùng mô tả ngắn cho chú thích và thêm điều khiển vào `panels::ids` để được kiểm tra. Cập nhật nội dung phím bằng chỉ số từ `shortcuts.rs`. Mỗi thay đổi cấu trúc phím phải giữ được thiết lập cũ hoặc có bước chuyển đổi cấu hình. Kiểm tra ba trang sau khi biên dịch và cập nhật hướng dẫn bản phát hành.

Logo được dựng bằng Rust. Chạy `cargo run --locked --manifest-path tools/icon/Cargo.toml --target-dir target/icon-build` ở thư mục dự án nếu cần dựng lại. Thư viện PNG chỉ nằm trong công cụ tạo tài nguyên.

Phạm vi đọc ngữ cảnh tối đa là 64 đơn vị UTF-16 trước và 32 sau con trỏ. Đầu vào là chữ tiếng Việt dạng dựng sẵn. Ứng dụng cần hỗ trợ đọc và sửa vùng văn bản qua TSF để đổi dấu từ cũ. Nếu có vùng chọn, bộ gõ giữ hành vi gõ đè thông thường.

Cần kiểm tra thủ công sau khi cài bằng quyền quản trị trên Windows 11. Chuyển bằng Win + Space, thử chữ hoa, gõ nhanh, cách từ, đổi cửa sổ, di chuyển con trỏ, dán văn bản, phím tắt, Backspace, Esc, chọn ENG và gỡ bộ gõ. Thử riêng trên Notepad, Word, trình duyệt và ứng dụng chat. Chưa xác nhận tính tương thích từng ứng dụng hoặc luồng cài và gỡ trên máy thật.

## Hiệu năng

Đo bằng bản release. Bài đo lõi chỉ tính thời gian tạo từ và cập nhật chữ trong Rust. Độ trễ thực tế còn phụ thuộc TSF, ứng dụng nhận phím và việc vẽ chữ. Khi thu vào khay, ứng dụng chờ thông điệp Windows. Nếu bật Portable, luồng xử lý phím kiểm tra độ trễ mỗi giây để phát hiện lúc cần khôi phục.

## Tài liệu nền tảng

- [Yêu cầu với bộ gõ Windows](https://learn.microsoft.com/en-us/windows/apps/develop/input/input-method-editor-requirements)
- [Đăng ký hồ sơ TSF](https://learn.microsoft.com/en-us/windows/win32/api/msctf/nf-msctf-itfinputprocessorprofilemgr-registerprofile)
- [Bật bàn phím cho người dùng](https://learn.microsoft.com/en-us/windows/win32/tsf/installlayoutortip)
